"""Load the optional archive add-on in a temporary Edge profile."""
import tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright
from os import environ

base=Path(__file__).resolve().parents[1]
addon=base/'dist/extension'
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as temp, sync_playwright() as pw:
    browser=pw.chromium.launch_persistent_context(
        temp,channel=environ.get('BROWSER_CHANNEL','msedge'),headless=True,
        ignore_default_args=['--disable-extensions'],
        viewport=dict(width=1400,height=940),
        args=[f'--disable-extensions-except={addon}',f'--load-extension={addon}','--mute-audio'])
    page=browser.pages[0]
    page.set_default_timeout(35000)
    page.on('console',lambda m:print(m.text[:150],flush=True) if m.type=='error' else None)
    page.goto('https://yygarchive.org/#game=129932',wait_until='domcontentloaded')
    page.wait_for_selector('#modal-dl')
    page.click('#pocket-replay-launch',timeout=5000)
    player=page.frame_locator('iframe[title="Pocket Replay"]')
    player.locator('#deck:not([hidden])').wait_for()
    assert player.locator('#now').inner_text()=='Falling in Style II'
    print("Ready on the archive",flush=True)
    player.locator('#close').click()
    page.wait_for_selector('iframe[title="Pocket Replay"]',state='detached')
    browser.close()
