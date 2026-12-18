"""Exercise the public website with a new profile and real archive downloads."""
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from functools import partial
from threading import Thread
from pathlib import Path
import argparse
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--url')
parser.add_argument('--record', action='store_true')
parser.add_argument('--browser', default='msedge')
args = parser.parse_args()


def until(target, expression):
    for _ in range(250):
        if target.evaluate(expression):
            return
        target.wait_for_timeout(100)
    raise AssertionError(expression)


def capture(page, name):
    if args.record:
        path = ROOT/'docs/screenshots'/f'{name}.png'
        path.parent.mkdir(parents=True, exist_ok=True)
        page.screenshot(path=path)


def capture_handheld(page, url):
    # Keep the README examples independent of the offline movement test.
    page.goto(url + '#feed=69862')
    page.wait_for_selector('#deck:not([hidden]),#progress.error')
    assert not page.locator('#progress.error').count(),page.locator('#progress').inner_text()
    f = page.frames[-1]
    until(f, 'player && gmGPU.counts.frames >= 40')
    page.keyboard.press('Enter')
    page.wait_for_timeout(1000)
    box = f.locator('#game').bounding_box()
    page.touchscreen.tap(box['x'] + box['width'] * 143/560, box['y'] + box['height'] * 133/400)
    page.wait_for_timeout(270)
    page.keyboard.press('Space')
    until(f, 'player.room() === 0 && !paused && !stopped')
    page.wait_for_timeout(2800)
    page.locator('.key37').click(delay=450)
    page.locator('.key38').tap()
    page.wait_for_timeout(230)
    capture(page,'handheld')
    f.click('#view')
    f.wait_for_selector('#viewMenu[open]')
    capture(page,'room-controls')


def test(url):
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel=args.browser, args=['--mute-audio'])
        ctx = browser.new_context(viewport={'width': 1440, 'height': 900}, has_touch=True)
        p = ctx.new_page()
        errors = []
        requests = []
        p.on('request', lambda r: requests.append(r.url))
        p.on('requestfailed', lambda r: print('Network', r.url[:120], r.failure))
        p.on('pageerror', lambda err: errors.append(str(err)[:250]))
        p.on('console',lambda m:print('Browser',m.text[:200]) if m.type=='error' else None)
        p.set_default_timeout(90000)
        p.goto(url)
        p.wait_for_selector('.art, #notice button')
        assert p.locator('.art').count(), p.locator('#notice').inner_text()
        assert not p.locator('#import').is_visible()
        author = p.evaluate("index.get(129932).dev.trim()")
        assert author.lower() not in p.locator('body').inner_text().lower()
        assert p.locator('#shelves h2').all_inner_texts()==['Play in your browser','Top rated']
        assert p.evaluate('Array.from(document.querySelectorAll(".tile")).every(el=>el.querySelector(".label small").textContent.includes(index.get(+el.querySelector(".art").dataset.art).dev.trim()))')
        totals = p.evaluate("""()=>{
          refill();
          const ids=new Set(bag.map(g=>g.id));
          return [games.length,bag.length,ids.size,games.every(g=>ids.has(g.id)),bag.some(g=>checks[g.id]==='blocked')];
        }""")
        print('Online catalogue and shuffle',totals,flush=True)
        assert totals[0]>100000 and totals[:3]==[totals[0]]*3 and all(totals[3:])
        p.wait_for_timeout(380)
        capture(p,'explore')
        p.fill('#search','https://yygarchive.org/#game=129932')
        until(p,"document.querySelectorAll('.art').length===1")
        assert author in p.locator('.tile .label').inner_text()
        p.click('[data-art="129932"]')
        p.wait_for_selector('#deck:not([hidden]),#progress.error')
        assert not p.locator('#progress.error').count(),p.locator('#progress').inner_text()
        f=p.frames[-1]
        until(f,'player && gmGPU.counts.frames>=3')
        assert f.evaluate('player.room()')==4
        assert p.evaluate("downloads.get(129932).pic.startsWith('data:image/')")
        assert p.locator('#resources').is_hidden()
        assert not p.locator('#actions [download]').count()
        assert '129932' in p.get_by_text('Report issue',exact=True).filter(visible=True).first.get_attribute('href')
        print('Downloaded and rendered',f.evaluate('gmGPU.counts'),flush=True)
        p.click('#close')
        until(p,'!current && !!navigator.serviceWorker.controller')
        p.set_viewport_size({'width':390,'height':844})
        ctx.set_offline(True)
        requests.clear()
        p.reload()
        p.wait_for_selector('.art')
        p.fill('#search','129932')
        until(p,'document.querySelectorAll(".art").length===1')
        p.locator('.label').first.click()
        p.get_by_text('Play in feed',exact=True).click()
        p.wait_for_selector('#deck:not([hidden])')
        assert p.evaluate('bag.length===0')
        assert '129932' in p.locator('#feedReport').get_attribute('href')
        assert author not in p.locator('#feedBar').inner_text()
        f=p.frames[-1]
        until(f,'player && gmGPU.counts.frames>=4')
        box=f.locator('#game').bounding_box()
        p.touchscreen.tap(box['x']+box['width']*.25,box['y']+box['height']*224/480)
        f.wait_for_selector('#go')
        f.click('#go')
        until(f,"player.room()===0")
        f.click('#view')
        f.click('#expand')
        f.click('#done')
        old=f.evaluate('player.position(7)[0]')
        p.locator('.key39').hover()
        p.mouse.down()
        p.wait_for_timeout(220)
        p.mouse.up()
        new=f.evaluate('player.position(7)[0]')
        assert new>old
        p.wait_for_timeout(430)
        assert not any('archive.org' in r for r in requests),requests
        print('Offline reload, cache, room and movement',old,new,flush=True)
        if args.record:
            ctx.set_offline(False)
            capture_handheld(p,url)
        assert not errors,errors
        browser.close()


if __name__=='__main__':
    if args.url:
        test(args.url)
    else:
        handler=partial(SimpleHTTPRequestHandler,directory=str(ROOT/'dist/site'))
        with ThreadingHTTPServer(('127.0.0.1',0),handler) as server:
            Thread(target=server.serve_forever,daemon=True).start()
            test(f'http://127.0.0.1:{server.server_port}/')
            server.shutdown()
