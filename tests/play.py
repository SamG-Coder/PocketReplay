"""Drive the actual WASM game with browser inputs. Commands use canvas pixels.
Example: python tests/play.py 1 wait:2000 shot:title
Use interactive mode by omitting commands. No native game is executed.
"""
import argparse, json, sys, time, re
from compat import WORK, CACHE, make_harness, sync_playwright
from pathlib import Path

OUT=WORK/'play'
OUT.mkdir(exist_ok=True)
games=sorted(json.loads((WORK/'games.json').read_bytes()),key=lambda g:-g['downloads'])
class Session:
    def __init__(self,browser,rank,stepped=False):
        self.game=games[rank-1]
        self.rank=rank
        self.ctx=browser.new_context(viewport={'width':960,'height':768},offline=True,device_scale_factor=0.48 if stepped else 0.65)
        p=self.page=self.ctx.new_page()
        if stepped:
            # Control only the player's animation loop. Browser input, GPU
            # rendering and game code all take the normal paths.
            p.add_init_script("""const rafForTest = requestAnimationFrame.bind(window);
                window.requestAnimationFrame=fn=>fn.name==='tick'?0:rafForTest(fn);""")
        p.set_default_timeout(30000)
        self.confirm_next=False
        self.prompt_next=None
        def dialog(d):
            # Each run has its own empty, disposable browser profile.
            accept=self.confirm_next and d.type=='confirm'
            self.confirm_next=False
            if d.type=='prompt' and self.prompt_next is not None:
                choice,self.prompt_next=self.prompt_next,None
                d.accept(choice)
                return
            print(d.type, d.message[:160], 'accepted' if accept else 'dismissed', flush=True)
            if accept:d.accept()
            else:d.dismiss()
        p.on('dialog',dialog)
        p.on('pageerror',lambda e:print('page error:',str(e)[:300],flush=True))
        p.on('console',lambda e:print(e.type,e.text[:280],flush=True) if e.type=='error' else None)
        harness=make_harness(f'interactive-{rank}')
        p.goto(harness.as_uri())
        p.evaluate("""() => {document.body.style.margin=0; document.querySelector('input').hidden=true;
            document.querySelector('iframe').style.cssText='display:block;width:100vw;height:100vh;border:0'}""")
        path=CACHE/f"{self.game['id']}.bin"
        p.set_input_files('#file',str(path))
        p.wait_for_function('window.ready||window.problem||window.done?.error')
        error=p.evaluate('window.problem||window.done?.error||null')
        if error:
            self.ctx.close()
            raise RuntimeError(error)
        self.f=p.frames[-1]
        print('Loaded',rank,self.game['title'],self.f.evaluate('[canvas.width,canvas.height,player.controls().slice(0,250)]'),flush=True)
        errors=self.f.evaluate("JSON.parse(player.script_errors())")
        if errors: print('Compile errors',len(errors),str(errors)[:620],flush=True)
        self.seq=[]
    def state(self):
        return self.f.evaluate("""()=>({frame:gmGPU.counts.frames,room:player.room(),caption:player.caption(),paused,stopped,
          notice:paused?$('notice').textContent.slice(0,240):null,unsupported:player.diagnostics().slice(0,220)})""")
    def point(self,x,y):
        b=self.f.locator('canvas').bounding_box()
        w,h=self.f.evaluate('[canvas.width,canvas.height]')
        return b['x']+float(x)*b['width']/w,b['y']+float(y)*b['height']/h
    def do(self,commands):
        p,f=self.page,self.f
        for command in commands:
            op,_,arg=command.partition(':')
            a=arg.split(',')
            if op=='shot':
                assert re.fullmatch('[a-zA-Z0-9_-]+',arg)
                p.screenshot(path=str(OUT/f'{arg}.png'))
            elif op=='confirm-next':self.confirm_next=True
            elif op=='wait':p.wait_for_timeout(int(arg))
            elif op=='move':p.mouse.move(*self.point(*a))
            elif op=='click':
                p.mouse.move(*self.point(*a[:2]))
                p.wait_for_timeout(130)
                p.mouse.click(*self.point(*a[:2]),button=a[2] if len(a)>2 else 'left',delay=110)
            elif op=='mouse':p.mouse.down(button=arg)
            elif op=='release':p.mouse.up(button=arg)
            elif op=='key':p.keyboard.press(a[0],delay=int(a[1]) if len(a)>1 else 110)
            elif op=='down':p.keyboard.down(arg)
            elif op=='up':p.keyboard.up(arg)
            elif op=='continue':
                if f.evaluate("paused&&!stopped&&go.textContent==='Continue'"):f.locator('#go').click()
            elif op=='rooms':print(f.evaluate("JSON.parse(player.rooms()).slice(0,30)"))
            elif op=='watch':print(f.evaluate('([id,keys])=>player.observe(id,keys)',[int(a[0]),','.join(a[1:])])[:540])
            elif op=='objects':
                obj=f.evaluate('JSON.parse(player.instances())')
                print(len(obj),'types, mouse look',f.evaluate('player.mouse_look()'))
                print(str({k:[round(n,2) for n in v] for k,v in obj.items() if re.search(arg,k,re.I)})[:950])
            elif op=='pos':print(f.evaluate("ids=>ids.map(id=>[id,...player.position(id).slice(0,8)])",list(map(int,a))))
            elif op=='state':print(self.state())
            else:raise ValueError(command)
            self.seq.append(command)
        print(json.dumps(self.state()),flush=True)
    def close(self):self.ctx.close()

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('rank',type=int)
    parser.add_argument('actions',nargs='*')
    args=parser.parse_args()
    with sync_playwright() as pw:
        browser=pw.chromium.launch(channel='msedge',headless=True,args=['--mute-audio'])
        s=Session(browser,args.rank)
        if args.actions:s.do(args.actions)
        else:
            s.do(['wait:1700','shot:screen'])
            for line in sys.stdin:
                line=line.strip()
                try:
                    if line=='quit':break
                    if line.startswith('load '):
                        s.close()
                        s=Session(browser,int(line.split()[1]))
                        s.do(['wait:1700','shot:screen'])
                    else:s.do(line.split()+['shot:screen'])
                except Exception as e:print(str(e)[:480],flush=True)
        browser.close()
if __name__=='__main__':main()
