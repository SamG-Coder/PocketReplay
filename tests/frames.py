"""Frame-paced gameplay checks. No game variables, rooms or resources are set.
Numbers advance the player's animation loop, +key/-key hold/release keys,
key:N holds N frames, x,y clicks and ~x,y moves in native canvas coordinates.
Checks use @room, =id.axis>n (x,y or number of instances n), or a caption
substring. Use interactive mode to find routes and gameplay.py to repeat them.
"""
import json, re, sys, traceback, time
from pathlib import Path
from play import Session, OUT, WORK, sync_playwright, games

DATA=Path(__file__).with_name("routes.json")
def routes():
    return json.loads(DATA.read_text(encoding="utf-8")) if DATA.exists() else {}

def advance(s,count):
    # Yield periodically so the browser can submit textures and process audio.
    while count>0:
        n=min(count,30)
        if not s.f.evaluate("""n=>{
            for(let j=0;j<n;j++) {
                if (paused || stopped) return false;
                tick(next);
            }
            return !paused && !stopped;
        }""",n):break
        count-=n

def perform(s,command):
    p,f=s.page,s.f
    keys={'R':'ArrowRight','L':'ArrowLeft','U':'ArrowUp','D':'ArrowDown',
          'E':'Enter','S':'Space','X':'Escape','C':'Control','H':'Shift'}
    for op in command.split():
        if op.startswith('?'):
            pattern=op[1:] or '.*'
            obj=f.evaluate('JSON.parse(player.instances())')
            print(' '.join(f'{k}:{v[0]}({v[1]})@{round(v[2])},{round(v[3])}' for k,v in obj.items() if re.search(pattern,k,re.I))[:570])
            continue
        if op.startswith('%'):
            i,_,q=op[1:].partition(',')
            print(f.evaluate('([i,q])=>player.observe(i,q)',[int(i),q])[:350])
            continue
        if op=='rooms':
            print(f.evaluate('JSON.parse(player.rooms()).map(r=>r.slice(0,2))')[:25])
            continue
        if op.startswith('@'):
            if s.state()['room']!=int(op[1:]):raise AssertionError(op)
        elif op.startswith('='):
            i,axis,cmp,n=re.fullmatch(r'=(\d+)\.([xyn])([<>=])(-?\d+\.?\d*)',op).groups()
            v=f.evaluate('id=>player.position(id)',int(i))
            a=len(v)//2 if axis=='n' else v['xy'.index(axis)] if len(v)>1 else None
            if a is None or not {'>':a>float(n),'<':a<float(n),'=':a==float(n)}[cmp]:
                raise AssertionError((op,a))
        elif op.startswith('#'):
            if op[1:].replace('_',' ') not in s.state()['caption']:raise AssertionError(op)
        elif op.startswith('var:'):
            i,q,b=op[4:].split(',',2)
            if b not in f.evaluate('([i,q])=>player.observe(i,q)',[int(i),q]):raise AssertionError(op)
        elif op.startswith('shot:'):
            name=op[5:]
            assert re.fullmatch('[a-zA-Z0-9_-]+',name)
            p.screenshot(path=str(OUT/(name+'.png')))
        elif op.isdigit():advance(s,int(op))
        elif op=='ok':
            f.evaluate("()=>{if(paused&&!stopped&&go.textContent==='Continue')go.click()}")
        elif op=='confirm':s.confirm_next=True
        elif op.startswith('prompt:'):s.prompt_next=op[7:]
        elif op.startswith('ms:'):p.wait_for_timeout(int(op[3:]))
        elif ',' in op:
            coords=op.lstrip('~').split(',')
            p.mouse.move(*s.point(*coords[:2]))
            if op[0]!='~':
                advance(s,3)
                button=coords[2] if len(coords)>2 else 'left'
                p.mouse.down(button=button)
                advance(s,3)
                p.mouse.up(button=button)
                advance(s,2)
        else:
            key,_,duration=op.lstrip('+-').partition(':')
            key=keys.get(key,key)
            def event(down):
                if key in ('left','right'):
                    (p.mouse.down if down else p.mouse.up)(button=key)
                else:(p.keyboard.down if down else p.keyboard.up)(key)
            if not op.startswith('-'):event(True)
            if op[0] not in '+-':advance(s,int(duration or 3))
            if not op.startswith('+'):event(False)
            if op[0] not in '+-':advance(s,2)
        s.seq.append(op)
    status=s.state()
    print(status['frame'],'room',status['room'],status['caption'][:80],status['notice'] or '',status['unsupported'][:90] if status['unsupported']!='{}' else '')
    return status

def replay(s):
    data=routes()[str(s.rank)]
    assert data['id']==s.game['id']
    result=perform(s,data['inputs'])
    assert not result['stopped'] and result['frame']>1,result
    s.page.screenshot(path=str(OUT/f'play-{s.rank}.png'))
    return data['verified']

def record(s,label):
    assert not s.state()['stopped'] and s.state()['frame']>1
    assert any(op.startswith(('=','#','var:','@')) for op in s.seq)
    table=routes()
    table[str(s.rank)]={'id':s.game['id'],'inputs':' '.join(s.seq),'verified':label}
    DATA.write_text(json.dumps(table,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
    s.page.screenshot(path=str(OUT/f'play-{s.rank}.png'))
    row=dict(rank=s.rank,id=s.game['id'],title=s.game['title'],verified=label,state=s.state())
    with (WORK/'gameplay.jsonl').open('a',encoding='utf8') as log:log.write(json.dumps(row)+'\n')
    print('Recorded',s.rank)

def interactive(browser):
    s=None
    for line in sys.stdin:
        label,_,line=line.strip().partition(' ')
        try:
            for command in line.split(' | '):
                if command=='exit':return
                if command.startswith('save '):
                    record(s,command[5:])
                    continue
                if command.startswith('load '):
                    if s:s.close()
                    s=None
                    _,rank,*rest=command.split()
                    s=Session(browser,int(rank),stepped=True)
                    command=' '.join(rest)
                perform(s,command)
                s.page.screenshot(path=str(OUT/'current.png'))
        except Exception as e:
            print('Problem',str(e)[:420])
        finally:
            print('READY',label,flush=True)
            (OUT/'ready').write_text(label)
if __name__=='__main__':
    with sync_playwright() as pw:
        b=pw.chromium.launch(channel='msedge',headless=True,args=['--mute-audio'])
        interactive(b)
        b.close()
