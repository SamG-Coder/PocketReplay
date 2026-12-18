"""End-to-end UI checks in a disposable Edge profile. No Windows games are launched."""
from pathlib import Path
from playwright.sync_api import sync_playwright
import argparse

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'output'
parser=argparse.ArgumentParser()
parser.add_argument('--browser',default='msedge')
parser.add_argument('--record',action='store_true')
parser.add_argument('--fixtures',type=Path,help='Use the local executable and cached catalogue for repeat runs')
args=parser.parse_args()
OUT.mkdir(exist_ok=True)

def shot(page,name):
    if args.record:page.screenshot(path=str(OUT/(name+'.png')))

def midpoint(page,selector):
    r=page.locator(selector).bounding_box()
    return (r['x']+r['width']/2,r['y']+r['height']/2)

def until(target,condition,arg=None,timeout_ms=16000):
    for _ in range(timeout_ms//100):
        if target.evaluate(condition,arg):return
        target.wait_for_timeout(100)
    raise AssertionError((condition,target.locator("body").inner_text()[-400:]))

def show(page,game):
    # The live archive can take longer than the local game unpack step.
    until(page,'id=>current?.g.id===id && !document.querySelector("#deck").hidden',arg=game,
          timeout_ms=16000 if args.fixtures else 60000)
    f=page.frames[-1]
    until(f,"player&&(gmGPU.counts.frames>=3||paused)")
    return f

def end(page):
    page.click('#close')
    until(page,'!current')

def main(pw):
    browser=pw.chromium.launch(channel=args.browser,headless=True,args=['--mute-audio'])
    context=browser.new_context(viewport={'width':1460,'height':950},has_touch=True)
    if args.fixtures:
        def fixture(route):
            url=route.request.url
            path=ROOT/'.work/games.json' if url.endswith('games.json') else args.fixtures if url.endswith('Falling_in_style_II.exe') else ROOT/'.work/corpus/641.bin'
            route.fulfill(path=path,headers={"Access-Control-Allow-Origin":"*"})
        context.route('https://**/*',fixture)
    page=context.new_page()
    page.set_default_timeout(60000)
    errors=[]
    page.on('pageerror',lambda e:errors.append(str(e)[:250]))
    page.on('dialog',lambda d:d.dismiss())
    page.goto((ROOT/'dist/index.html').as_uri())
    page.wait_for_selector('.art')
    assert page.evaluate('games.length')>100000
    assert page.evaluate('()=>{refill();return bag.length===games.length&&new Set(bag.map(g=>g.id)).size===games.length&&bag.some(g=>checks[g.id]==="blocked");}')
    if args.fixtures:
        page.fill('#search','https://yygarchive.org/#game=14296')
        page.locator('.tile:has([data-art="14296"]) .label').first.click()
        assert 'motorcycle' in page.locator('#desc').inner_text()
        assert not page.locator('#deck').is_visible()
        end(page)
        page.fill('#search','https://yygarchive.org/#game=50616')
        page.locator('.tile:has([data-art="50616"]) .label').first.click()
        assert 'No supported Game Maker project' in page.locator('#desc').inner_text()
        end(page)
        print('Playtest steps and unsupported archive details passed',flush=True)
    page.fill('#search','https://yygarchive.org/#game=129932')
    until(page,"document.querySelectorAll('.art').length===1")
    page.click('[data-art="129932"]')
    f=show(page,129932)
    assert f.evaluate("player.room()===4&&JSON.parse(player.rooms()).length===14")
    assert f.evaluate("JSON.parse(player.controls()).keys")==[37,38,39,40,65,68,80,83,87]
    assert page.evaluate("downloads.get(129932).pic.startsWith('data:image/')")
    with page.expect_download() as pending:page.get_by_text('Project .gmk',exact=True).click()
    expected=(OUT/'Falling_in_style_II.gmk').read_bytes()
    project=pending.value.path().read_bytes()
    assert project[:8]==expected[:8]
    print('Recovered browser project and cover',len(project),len(expected),flush=True)
    (ROOT/'.work').mkdir(exist_ok=True)
    (ROOT/'.work/browser.gmk').write_bytes(project)
    end(page)
    assert page.locator('[data-art="129932"] img').is_visible()
    page.fill('#search','641')
    page.click('[data-art="641"]')
    show(page,641)
    end(page)
    context.unroute_all()
    page.context.set_offline(True)
    page.reload()
    page.wait_for_selector('.art')
    shot(page,'Explorer')
    page.set_viewport_size(dict(width=390,height=844))
    shot(page,'Explorer-mobile')
    page.fill('#search','129932')
    until(page,"document.querySelectorAll('.art').length===1")
    page.locator('.label').first.click()
    page.get_by_text('Play in feed',exact=True).click()
    f=show(page,129932)
    page.wait_for_timeout(300)
    shot(page,'Handheld-menu')
    page.click('#saveGame')
    assert page.evaluate('hearts.has(129932)')
    f.click('#view')
    f.click('#fill')
    f.click('#done')
    box=f.locator('#game').bounding_box()
    assert box['width']>390
    page.touchscreen.tap(box['x']+box['width']*.25,box['y']+box['height']*224/480)
    f.wait_for_selector('#go')
    f.click('#go')
    until(f,"player.room()===0")
    f.click('#view')
    print('Level camera',f.evaluate('[canvas.width,canvas.height,player.can_expand()]'),flush=True)
    assert f.locator('#expand').is_visible()
    f.click('#expand')
    shot(page,'Room-controls')
    f.click('#done')
    f.wait_for_timeout(200)
    print('Expanded',f.evaluate('[canvas.width,canvas.height]'),flush=True)
    old=f.evaluate('player.position(7)[0]')
    page.locator('.key39').hover()
    page.mouse.down()
    page.wait_for_timeout(220)
    page.mouse.up()
    assert f.evaluate('player.position(7)[0]')>old
    page.wait_for_timeout(200)
    shot(page,'Handheld')
    f.click('#view')
    f.click('#custom')
    f.locator('#zoom').fill("160")
    f.click('#done')
    assert f.locator('canvas').bounding_box()['width']>455
    f.click('#view')
    f.click('#fit')
    f.select_option('#rooms','13')
    f.click('#enterRoom')
    until(f,'player.room()===13')
    if f.locator('#go').is_visible():f.click('#go')
    f.wait_for_timeout(100)
    cdp=page.context.new_cdp_session(page)
    def touch(kind,points):
        cdp.send('Input.dispatchTouchEvent',dict(type=kind,touchPoints=[
            dict(x=x,y=y,id=ident+1) for ident,(x,y) in enumerate(points)]))
    def positions():
        return f.evaluate('[player.position(7)[0],player.position(18)[0]]')
    before=positions()
    a=midpoint(page,'.key39')
    b=midpoint(page,'.key65')
    touch('touchStart',[a])
    touch('touchStart',[a,b])
    page.wait_for_timeout(190)
    after=positions()
    touch('touchEnd',[])
    print('Two simultaneous presses',before,after,flush=True)
    assert before[0]<after[0] and before[1]>after[1]
    f.click('#view')
    f.click('#enterRoom')
    f.wait_for_timeout(120)
    assert f.evaluate("player.room()===13")
    page.get_by_label('Edit keys',exact=True).click()
    page.locator('.options [title="KeyX"]').click()
    page.get_by_text('Done',exact=True).click()
    assert page.locator('.key88').is_visible()
    def swipe(x,y,dy):
        touch('touchStart',[(x,y)])
        for i in range(1,6):touch('touchMove',[(x,y+i*dy/5)])
        touch('touchEnd',[])
    print('Before swipe',page.evaluate("[navigator.onLine,bag.map(g=>g.id),current.frame.name]"), f.evaluate("[feed,paused,document.body.innerText.slice(0,70)]"),flush=True)
    if f.locator('#go').is_visible():f.click('#go')
    swipe(180,334,-142)
    page.wait_for_timeout(200)
    print('After swipe',page.evaluate("[current.g.id,sequence.map(g=>g.id)]"),flush=True)
    show(page,641)
    swipe(164,31,127)
    show(page,129932)
    assert page.locator('.key88').is_visible()
    print('Offline shuffle, back history, saved keys and favourites passed',flush=True)
    for w,h in [(320,568),(375,667),(430,932)]:
        page.set_viewport_size(dict(width=w,height=h))
        page.wait_for_timeout(180)
        assert page.evaluate("panel.scrollWidth<=panel.clientWidth+1")
        assert page.locator('.key39').bounding_box()['y']<h
    end(page)
    if args.fixtures:
        page.set_viewport_size(dict(width=1460,height=950))
        page.click('[data-tab="Downloaded"]')
        samples=page.evaluate('tested().slice(1,7).map(g=>g.id)')
        page.set_input_files('#cachePick',[ROOT/'.work/corpus'/f'{i}.bin' for i in samples])
        until(page,'!importing')
        assert page.evaluate('ids=>ids.every(id=>downloads.has(id))',samples)
        print('Verified local cache import',len(samples),flush=True)
        page.click('[data-tab="Explore"]')
        shot(page,'Explorer-cached')
    page.set_input_files('#pick',dict(name='test.exe',mimeType='application/octet-stream',buffer=b'bad'))
    page.wait_for_selector('#progress.error')
    end(page)
    page.goto((OUT/'Falling_in_style_II.html').as_uri())
    page.locator('#go').click()
    until(page,"player&&gmGPU.counts.frames>=5")
    assert page.evaluate('player.room()')==4
    assert not errors,errors
    print('Offline standalone passed with',page.evaluate('gmGPU.counts'))
    handheld=ROOT/'dist/Handheld.html'
    if handheld.exists():
        page=browser.new_page(viewport=dict(width=390,height=844),offline=True,has_touch=True)
        page.goto(handheld.as_uri())
        show(page,129932)
        assert page.locator('dialog.vertical').is_visible()
        print("Direct offline handheld passed")
    browser.close()

if __name__=='__main__':
    with sync_playwright() as pw:main(pw)
