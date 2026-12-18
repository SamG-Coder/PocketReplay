"""Turn the completed top-100 browser checks into a public metadata report."""
from collections import Counter
import json
import re
from pathlib import Path

root=Path(__file__).resolve().parents[1]
source=root/'.work/final.jsonl'
rows={}
for line in source.read_text(encoding='utf8').splitlines():
    entry=json.loads(line)
    rows[entry['rank']]=entry
if sorted(rows)!=list(range(1,101)):
    raise RuntimeError("Run tests/compat.py --log final.jsonl for ranks 1 through 100 before updating the report.")
counts=Counter(r['stage'] for r in rows.values())
print('Top 100',counts)
followup={}
for filename in ('extended.jsonl','prompts.jsonl'):
    path=source.with_name(filename)
    if not path.exists():continue
    for line in path.read_text(encoding='utf8').splitlines():
        r=json.loads(line)
        if r.get('sha256') and rows.get(r['rank'],{}).get('sha256')==r['sha256']:
            followup[r['rank']]=r
blocked={r['id'] for r in followup.values() if r['stage']!='rendered' or r.get('frames',0)<2}
hashes={r['id']:r['sha256'] for r in rows.values() if r['stage']=='rendered' and r['id'] not in blocked}
(root/'web/verified.json').write_text(json.dumps(hashes),encoding='utf8')
checks={r['id']:('blocked' if r['id'] in blocked else r['stage']) for r in rows.values()}
(root/'web/checks.json').write_text(json.dumps(checks),encoding='utf8')
rendered=counts['rendered']
converted=rendered+counts['converted']
previews=sum(bool(r.get('thumbnail')) for r in rows.values())
played={}
history=source.with_name('gameplay.jsonl')
if history.exists():
    for line in history.read_text(encoding='utf8').splitlines():
        probe=json.loads(line)
        if rows.get(probe['rank'],{}).get('id')==probe['id']:
            played[probe['rank']]=probe
passed={i:r for i,r in played.items() if r.get('verified') and not r.get('state',{}).get('stopped')}
routes={r['id']:r['verified'] for r in passed.values() if r['id'] in hashes}
(root/'web/gameplay.json').write_text(json.dumps(routes).replace('<',r'\u003c'),encoding='utf8')
script_failures=sum(bool(r.get('script_errors')) for r in rows.values() if r['stage']=='rendered')
text=f"""# Archive compatibility

The sample covers the 100 most downloaded titles in the [YoYo Games Archive](https://yygarchive.org/) catalogue snapshot. The check runs each downloaded file individually in a clean offline Edge context with WebGPU. It never runs a Windows executable natively.

**{converted} projects recovered · {rendered} rendered starts · {previews} room previews · {len(hashes)} eligible for bulk import · {len(passed)} input replays passed**

## Gameplay checks

The replays in [tests/gameplay.py](tests/gameplay.py) send keyboard and mouse input in the browser. They observe the running game to check the steps below. A passing replay covers the listed actions only. These are the latest recorded results for each rank, collected during development across successive builds.

| Rank | Archive entry | Last replay |
| ---: | --- | --- |
"""
for i,r in sorted(played.items()):
    title=rows[i]['name'].strip().replace('|','&#124;').replace('<','&lt;')
    detail=r['verified'] if i in passed else 'Replay needs investigation'
    text+=f"| {i} | [{title}](https://yygarchive.org/#game={r['id']}) | {detail} |\n"
text+=f"""
## Startup checks

A rendered start means the WebGPU backend submitted at least one frame without reporting a fatal error during the 1.25 second sample after startup. A startup prompt, loading screen or blank frame can pass. This check does not establish correct gameplay, input, audio, visual accuracy or completion. A recovered project can still fail to start. The preview column covers the static room renderer, independent of later gameplay captures.

Some legacy sound calls use browser audio instead of their original DLLs. Tracker modules and pattern-triggered events may be silent or missing. Games that require native physics, networking or desktop capture can still fail. The test never loads a DLL.

The rank 20 archive, Little fighter 5 turbo, contains `LF4t.exe` and a Little Fighter data directory. The reader found no supported Game Maker game there. Coaster Rider uses an approximate physics implementation. War Zone Online was tested in offline practice only. Hover Tank 3D's network mode is untested. Iji can warn that its settings file is corrupt on a fresh profile. Testing followed Continue without saving. Mubbly Tower uses simplified box physics. ScreenSaver2 uses a generated wallpaper in place of a desktop screenshot. Swerve can clip through terrain and Sonic Advanced v4 has visible gaps in the background. The browser approximates classic display effects and sound frequencies.

{script_failures} rendered starts reported errors in compiled scripts. The count is for scripts loaded by the VM. Event code can also fail later when an event first runs.

| Rank | Archive entry | Source | Room preview | Script errors | Result |
| ---: | --- | --- | :---: | ---: | --- |
"""
def result(r):
    if r['stage']=='rendered':
        return 'Rendered'+(' with prompt' if r.get('notice') else '')
    if r['stage']=='download':return 'Download failed'
    error=r.get('error') or ''
    if error=='Game ended':return 'Exited during check'
    if 'extension package' in error:return 'Missing extension support'
    if r['stage']=='downloaded':return 'Unsupported or unreadable file'
    missing=re.search(r'Unsupported external function: (\w+)',error)
    if missing:return f'Recovered, external function `{missing[1]}` unavailable'
    variable=re.search(r'Unknown variable (\w+)',error)
    if variable:return f'Recovered, undefined variable `{variable[1]}`'
    if 'COMPILATION' in error:return 'Recovered, GML compilation failed'
    if 'Timeout' in error:return 'Recovered, startup timed out'
    return 'Recovered, runtime error'
def game_link(r):
    title=r['name'].strip().replace('|','&#124;').replace('[','&#91;').replace(']','&#93;').replace('<','&lt;')
    return f"[{title}](https://yygarchive.org/#game={r['id']})"

for i,r in sorted(rows.items()):
    version=r.get('version') or next((str(h[1]/100) for h in r['header'] if h[1] in (600,700,800,810)), 'Unknown')
    errors=len(r.get('script_errors',[])) if 'calls' in r else '—'
    text+=f"| {i} | {game_link(r)} | {version} | {'Yes' if r.get('thumbnail') else '—'} | {errors} | {result(r)} |\n"

if followup:
    text+="""
## Longer startup checks

These separate runs count submitted WebGPU frames after launch. The prompt checks also press Continue on in-game messages. A menu can keep drawing frames without any gameplay. The table above uses the same short test across all 100 titles. Bulk import excludes titles that fail a follow-up check. Online shuffle includes every catalogue entry, regardless of these results.

At rank 40, A D R E N A L I N E displays a message that its Windows HTTP library failed to initialise. Continue exits the game before it offers single-player mode. Pokemon Twilight at rank 99 exits after reporting missing Windows networking libraries. Shotgun FunFun Online at rank 39 uses a simulated lobby with built-in computer players, which worked offline.

| Rank | Archive entry | Sample | Continue presses | Frames | Result |
| ---: | --- | ---: | ---: | ---: | --- |
"""
    for i,r in sorted(followup.items()):
        duration=f"{r['sample_ms']/1000:g} s" if 'sample_ms' in r else '—'
        text+=f"| {i} | {game_link(r)} | {duration} | {r.get('dismissed','—')} | {r.get('frames','—')} | {result(r)} |\n"
(root/'COMPATIBILITY.md').write_text(text,encoding='utf8')
print(Counter(result(r) for r in rows.values()))
