"""Check archive games sequentially. Input files are data only. No native execution."""
import argparse, json, sys, time, hashlib, zipfile, io, re, struct
from pathlib import Path
from urllib.request import urlopen
from playwright.sync_api import sync_playwright
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
import build
WORK=ROOT/'.work'
CACHE=WORK/'corpus'
LIMIT=128*1024*1024

def fetch(g):
    path=CACHE/(str(g['id'])+'.bin')
    if path.exists():return path
    if not g['path'].startswith('/download/yyg-sandbox-'):raise ValueError("Unknown archive path")
    from urllib.parse import quote,urlparse
    url='https://archive.org'+quote(g['path'],safe="/%:()~$!*,@'")
    with urlopen(url,timeout=45) as r:
        if not (urlparse(r.url).hostname or '').endswith('archive.org'):raise ValueError('redirect')
        data=r.read(LIMIT+1)
        if len(data)>LIMIT:raise ValueError("over 128 MiB")
        if data.lstrip().lower().startswith((b'<!doctype',b'<html')):raise ValueError('HTML response')
        path.write_bytes(data)
    return path

def identify(path):
    b=path.read_bytes()
    desc={'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
    if b[:2]==b'PK':
        try:
            with zipfile.ZipFile(io.BytesIO(b)) as z:
                files=sorted([i for i in z.infolist() if i.filename.lower().endswith(('.exe','.gmk','.gm81')) and i.file_size<LIMIT],key=lambda i:-i.file_size)
                if files:
                    desc['member']=files[0].filename
                    b=z.read(files[0])
        except Exception: pass
    desc['header']=[(i.start(),struct.unpack_from('<I',b,i.start()+4)[0]) for i in re.finditer(b'\x91\xd5\x12\x00',b[:4800000]) if i.start()+8<len(b) and struct.unpack_from('<I',b,i.start()+4)[0] in [500,510,520,530,600,610,620,700,701,800,810,811]][:5]
    return desc

def check(browser,path,template,harness,report,sample_ms=1250,continue_prompts=False):
    context=browser.new_context(viewport={'width':800,'height':648},offline=True)
    page=context.new_page()
    page.set_default_timeout(60000 if path.stat().st_size>64*1024*1024 else 17000)
    page.on('dialog',lambda d:d.dismiss())
    logs=[]
    page.on('pageerror',lambda e:logs.append(str(e)[:320]))
    page.on('console',lambda e:logs.append(e.text[:300]) if e.type in ('error','warning') else None)
    try:
        page.goto(harness.as_uri())
        page.set_input_files('#file',str(path))
        page.wait_for_function('window.done')
        result=page.evaluate('window.done')
        report.update(result)
        if 'error' in result:return
        report['stage']='converted'
        page.wait_for_function('window.ready || window.problem')
        if page.evaluate('window.problem'):
            report['error']=page.evaluate('window.problem')[:300]
            return
        report['sample_ms']=sample_ms
        if continue_prompts:
            report['dismissed']=0
            for elapsed in range(0,sample_ms,250):
                pressed=page.frames[-1].evaluate("""()=>{
                    if(!paused || stopped || go.hidden || go.textContent!=='Continue')return false;
                    go.click();
                    return true;
                }""")
                report['dismissed']+=int(pressed)
                page.wait_for_timeout(min(250,sample_ms-elapsed))
        else:
            page.wait_for_timeout(sample_ms)
        status=page.frames[-1].evaluate('''()=>({frames:gmGPU.counts.frames,room:player?.room(),calls:player?.diagnostics(),error:stopped?document.querySelector('#notice').textContent:null,notice:paused})''')
        report.update(status)
        errors=page.frames[-1].evaluate("JSON.parse(player.script_errors()).map(([id,detail])=>[id,detail.split('at position ').pop().slice(-120)])")
        if errors:report['script_errors']=errors
        if not report.get('error') and status['frames']>0:report['stage']='rendered'
    except Exception as e:
        report['error']=str(e)[:280]
    finally:
        if logs:report['logs']=logs[:4]
        context.close()

def make_harness(log):
    template=build.b64(build.player_template().encode())
    worker=build.b64((build.read(build.BIND/'recover.js')+'\n'+build.read(build.WEB/'worker.js').replace('@@WASM@@',build.packed('recover'))).encode())
    out=WORK/(Path(log).stem+'-compat.html')
    out.write_text('''<input type=file id=file><iframe allow="autoplay"></iframe><script>
    const src=Uint8Array.fromBase64('WORKER64'),tpl=new TextDecoder().decode(Uint8Array.fromBase64('TEMPLATE64'));
    file.onchange=async()=>{
      const w=new Worker(URL.createObjectURL(new Blob([src],{type:'text/javascript'})));
      w.onerror=e=>window.done={error:e.message};
      w.onmessage=({data:d})=>{
        w.terminate();
        if(d.error) {window.done=d; return;}
        window.done={version:d.report.version, rooms:d.report.rooms.length, thumbnail:d.pixels.length>0, extensions:d.report.extensions};
        document.querySelector('iframe').srcdoc=tpl.replace('@@NAME@@','Test').replace('@@PROJECT@@',d.project.toBase64());
      };
      w.postMessage(await file.files[0].arrayBuffer());
    };
    onmessage=e=>{if(e.data.ready)window.ready=true;if(e.data.problem)window.problem=e.data.problem};
    </script>'''.replace('WORKER64',worker).replace('TEMPLATE64',template),encoding='utf8')
    return out

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--limit',type=int,default=100)
    parser.add_argument('--first',type=int,default=1)
    parser.add_argument('--ids',nargs='+',type=int)
    parser.add_argument('--log',default='final.jsonl')
    parser.add_argument('--browser',default='msedge')
    parser.add_argument('--sample-ms',type=int,default=1250,help='Observation time after startup in milliseconds')
    parser.add_argument('--continue-prompts',action='store_true',help='Dismiss in-game Continue notices in a follow-up check')
    args=parser.parse_args()
    if args.sample_ms<1 or ((args.sample_ms!=1250 or args.continue_prompts) and args.log=='final.jsonl'):
        parser.error('Use a positive sample time and a separate --log for follow-up runs.')
    CACHE.mkdir(exist_ok=True,parents=True)
    catalogue=WORK/'games.json'
    if not catalogue.exists():catalogue.write_bytes(urlopen('https://yygarchive.org/games.json').read())
    games=sorted(json.loads(catalogue.read_bytes()),key=lambda g:-g['downloads'])
    records=list(enumerate(games,1))
    records=[(i,g) for i,g in records if g['id'] in args.ids] if args.ids else records[args.first-1:args.limit]
    harness=make_harness(args.log)
    with sync_playwright() as pw:
        browser=pw.chromium.launch(channel=args.browser,headless=True,args=['--mute-audio'])
        for rank,g in records:
            row=dict(rank=rank,id=g['id'],name=g['title'],stage='download')
            try:
                f=fetch(g)
                row['stage']='downloaded'
                row.update(identify(f))
                check(browser,f,None,harness,row,args.sample_ms,args.continue_prompts)
            except Exception as e:
                row['error']=str(e)[:240]
            with (WORK/args.log).open('a',encoding='utf8') as log:log.write(json.dumps(row)+'\n')
            print(rank,g['id'],row['stage'],str(row.get('error',''))[:100],flush=True)
        browser.close()
