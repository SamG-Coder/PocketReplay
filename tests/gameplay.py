"""Input replays for the archive's ranked games. Read-only observations of the VM.
Replays use real browser controls, never set game variables or jump rooms.
"""
from play import Session, sync_playwright, OUT, WORK, games
import frames
import math, time, json, sys

def check(s, condition, timeout=16000):
    deadline=time.monotonic()+timeout/1000
    while not s.f.evaluate(f"stopped || ({condition})"):
        if time.monotonic()>deadline:raise AssertionError((condition,s.state()))
        s.page.wait_for_timeout(30)
    assert not s.state()['stopped'],s.state()

def first(s):
    p=s.page
    check(s,'player.room()===366')
    s.do(['key:Enter'])
    check(s,'player.room()===359 && player.position(2504).length>0')
    s.do(['wait:640','shot:city','key:Space'])
    check(s,'player.position(180).length>0&&player.mouse_look()')
    s.do(['move:20,100','move:260,220','wait:160'])
    player=s.f.evaluate('JSON.parse(player.instances()).obj_camera2')
    assert abs((player[4]+180)%360-180)<2,player
    p.keyboard.down('w')
    check(s,'player.position(180)[0] >= 7851')
    p.keyboard.up('w')
    s.do(['wait:160','shot:garage','key:f'])
    check(s,'player.position(2546).length>0')
    s.do(['wait:300','down:w','wait:1550','down:d','wait:360','up:d','wait:280','up:w','shot:ride'])
    x,y=s.f.evaluate('[...player.position(2546)].slice(0,2)')
    assert x<7700 and abs(y-3136)>30,(x,y)
    s.do(['key:s,1700','wait:350','key:f'])
    check(s,'player.position(180).length>0')
    s.do(['key:m'])
    check(s,'player.room()===383')
    before=s.f.evaluate('player.position(2557)[0]')
    s.do(['key:ArrowRight,380'])
    assert s.f.evaluate('player.position(2557)[0]')>before
    s.do(['key:Space'])
    check(s,'player.room()===359&&player.position(180).length>0')
    return 'Entered city, mouse look, walked to motorcycle, rode, steered, dismounted, panned map and returned'

def race_start(s):
    s.do('wait:1350 click:320,205 click:320,275 key:Enter wait:180 click:320,160 wait:280 continue key:1 click:15,15 key:Space wait:400 continue wait:180 key:Enter wait:220 click:122,92 wait:700 click:106,196 wait:470'.split())
    check(s,'player.room()===1')
    check(s,'player.position(397)[0] <= 165')
    s.do(['down:ArrowUp'])
    check(s,'player.position(30)[0]>300')
    s.do(['shot:race-start'])

def second(s):
    race_start(s)
    p=s.page
    trace=[]
    start=time.monotonic()
    while time.monotonic()-start<68:
        data=s.f.evaluate("""()=>{let o=JSON.parse(player.instances());return [player.room(),stopped,o.You,o.Peach,o.Luigi,player.caption()]}""")
        trace.append(data)
        if data[1] or data[0]!=1:break
        if data[2][2]>800:p.keyboard.up('ArrowUp')
        p.wait_for_timeout(160)
    (OUT/'track.json').write_text(json.dumps(trace))
    s.do(['shot:race-end'])
    assert not s.state()['stopped']
    return 'Race start and acceleration verified'

def worm(s):
    check(s,'player.room()===1')
    s.do(['click:324,160'])
    check(s,'player.room()===0 && player.position(0).length>0')
    start=s.f.evaluate("player.position(0)[1]")
    s.do(['down:ArrowUp','key:ArrowLeft,350','up:ArrowUp'])
    check(s,f'player.position(0)[1] < {start-50}')
    s.do(['shot:dive','key:r','wait:240'])
    check(s,f'player.room()===0 && player.position(0)[1] > {start-45}')
    s.do(['key:Escape'])
    check(s,'player.room()===1')
    s.do(['wait:500','click:320,215'])
    check(s,"paused && go.textContent==='Continue'")
    s.do(['continue'])
    check(s,'!paused && player.room()===1')
    return 'Moved the worm, restarted, returned to menu, opened and closed high scores'

def example(s):
    if s.state()['room']==779:s.do(['wait:2500','key:Enter'])
    check(s,'player.room()===457 || player.room()===504')
    if s.state()['room']==457:s.do(['wait:1800','key:Enter'])
    check(s,'player.room()===504')
    s.do('wait:1350 click:223,207 wait:500 click:99,121'.split())
    check(s,'player.room()===503')
    s.do(['wait:3700','key:Enter'])
    check(s,'paused || player.room()!==503',5500)
    check(s,"paused && go.textContent==='Continue'")
    s.do('continue wait:1500'.split())
    check(s,'player.room()===495 && player.position(5559).length>0')
    for key,axis,value in [('ArrowRight',0,64),('ArrowRight',0,96),('ArrowDown',1,64)]:
        s.do([f'key:{key},200'])
        check(s,f'player.position(5559)[{axis}]==={value}')
        s.page.wait_for_timeout(250)
    s.do(['key:x'])
    check(s,'player.room()===526 && player.position(2869).length>0')
    s.do(['wait:1100','down:ArrowRight','down:x'])
    check(s,'player.position(2869)[0]>44 && player.position(2869)[1]<4710')
    s.do(['wait:390','up:x','up:ArrowRight','shot:area-one'])
    return 'Selected the example, continued past intro, navigated map, moved and jumped in Area 1'

def challenge(s):
    assert s.f.evaluate('JSON.parse(player.script_errors()).length')==0
    check(s,'paused && player.room()===1')
    s.do('continue wait:620 click:473,301'.split())
    check(s,'player.room()===4 && player.position(15).length>=8')
    s.do(['wait:750'])
    for i,(from_x,to_x) in enumerate([(128,42),(384,213)]):
        s.do(f'move:{from_x},634 wait:180 mouse:left wait:230 move:{to_x},145 wait:200 release:left wait:370'.split())
        check(s,f'Math.abs(player.position(15)[{i*2}]-{to_x})<3')
    s.do('click:591,554 click:849,554 click:980,40'.split())
    check(s,'player.room()===18')
    s.do(['wait:600','click:100,148'])
    check(s,'player.room()===30 && player.position(1).length>0')
    s.do(['wait:3300'])
    start=s.f.evaluate('player.position(1)[0]')
    s.do(['down:ArrowRight'])
    check(s,f'player.position(1)[0]>{start+8}',8000)
    s.do(['up:ArrowRight','down:ArrowUp'])
    check(s,'player.position(1)[1]<270',2500)
    s.do(['up:ArrowUp'])
    s.do('key:b key:n key:b key:m,300 wait:450 shot:challenge'.split())
    check(s,'player.room()===30 && player.position(21).length>0')
    return 'Placed two player tokens, selected challenge, moved and jumped, sent attack, special and guard inputs'

def third_city(s):
    assert s.f.evaluate('JSON.parse(player.script_errors()).length')==0
    check(s,'player.room()===941',45000)
    s.do(['wait:1200','key:Enter'])
    check(s,'player.position(7104).length>0',35000)
    s.do(['wait:450','click:110,160'])
    check(s,'player.room()===399 && player.mouse_look() && player.position(0).length>0',155000)
    start=s.f.evaluate('player.position(0)[0]')
    s.do(['down:w'])
    check(s,f'Math.abs(player.position(0)[0]-{start})>40',6000)
    s.do('up:w move:100,150 move:450,200 wait:370 shot:third-walk key:m'.split())
    check(s,'player.room()===396')
    s.do(['move:210,460','wait:350','key:m'])
    check(s,'player.room()===399 && player.mouse_look()')
    return 'Started a new game, watched the taxi intro, walked in the city, opened and closed the map'

def cats(s):
    s.do('click:135,237 click:311,224 click:150,140 click:310,270 click:310,404 key:g key:o key:l key:d click:530,430 wait:2800'.split())
    check(s,'player.room()===115 && player.position(1).length>0')
    def walk(x=None,y=None):
        for axis,target in enumerate((x,y)):
            if target is None:continue
            d=target-s.f.evaluate(f'player.position(1)[{axis}]')
            if abs(d)<4:continue
            key=(('ArrowLeft','ArrowRight'),('ArrowUp','ArrowDown'))[axis][d>0]
            s.page.keyboard.down(key)
            try:
                sign='>=' if d>0 else '<='
                check(s,f'player.position(1)[{axis}]{sign}{target-(3 if d>0 else -3)}',3500)
            finally:s.page.keyboard.up(key)
            s.page.wait_for_timeout(90)
    def talk(id):
        s.do(['key:ControlLeft'])
        check(s,f'player.position({id}).length>0',1200)
        s.do(['key:Enter'])
    s.do(['key:Enter','key:ArrowRight,420','key:ArrowDown,390','wait:510','key:Enter'])
    walk(369,205)
    talk(245)
    walk(397)
    s.do(['key:ArrowDown,820','wait:480'])
    check(s,'player.position(246).length===2',1000)
    s.do(['key:Enter'])
    walk(y=141)
    walk(425)
    talk(248)
    walk(397,325)
    walk(181,241)
    talk(252)
    walk(261,195)
    s.do(['key:Enter'])
    check(s,'player.position(253).length===0')
    walk(y=325)
    walk(397,205)
    walk(369)
    talk(254)
    s.do(['click:689,410'])
    check(s,'player.position(255).length>0')
    s.do(['shot:delivery'])
    return 'Created a cat, talked using Ctrl, dismissed a boundary warning, collected chervil and delivered it to Treekit'

def shotgun(s):
    check(s,'player.room()===0 && player.position(0).length>0')
    x=s.f.evaluate("player.position(0)[0]")
    s.do(['key:d,660','move:115,260','click:115,260','wait:300','click:510,270'])
    check(s,f'player.position(0)[0]>{x+25}')
    s.do(['shot:action','key:F2'])
    check(s,'player.position(0).length===0')
    s.do('wait:7600 shot:round-over key:Enter wait:850 click:50,364 wait:650 click:313,326'.split())
    check(s,'player.position(0).length>0',3000)
    return 'Moved, fired, ended round with F2, passed high-score screen and started another round'

def classic_platformer(s):
    check(s,'player.room()===2')
    s.do(['key:Space'])
    check(s,'player.room()===15 && player.position(0)[1]>320')
    s.do(['wait:210','down:ArrowRight'])
    check(s,'player.position(0)[0]>=238')
    s.do(['down:Space'])
    check(s,'player.position(0)[1]<270')
    s.do(['wait:330','up:Space','shot:jump'])
    check(s,'player.position(0)[0]>585 && player.position(0)[1]>305')
    s.do(['up:ArrowRight'])
    return 'Started a new game, ran, jumped and reached the next platform with the camera following'

def coaster(s):
    check(s,'player.position(4).length===12')
    s.do('wait:1600 click:1054,691 wait:1050 click:778,418 wait:350 click:1077,572'.split())
    check(s,'player.position(55).length===22 && player.position(11)[1]===10')
    s.do('wait:550 click:748,36 move:90,190 wait:180 mouse:left wait:210 move:446,260 wait:220 move:738,418 wait:260 move:945,394 wait:240 move:1130,402 wait:240 move:1420,657 wait:240 release:left'.split())
    check(s,'player.position(5).length>=10')
    s.do(['click:903,35'])
    check(s,'player.position(4)[0]>205 && player.position(55).length<22')
    s.do(['shot:ride-track','click:961,38'])
    check(s,'player.position(4)[0]===108 && player.position(55).length===22')
    return 'Opened level one, drew rails, rode the train, collected a star and reset. Physics is approximate.'

def offline_versus(s):
    assert not s.f.evaluate('JSON.parse(player.script_errors()).length')
    s.do('continue wait:320 continue wait:410 continue wait:570 key:Enter wait:800 click:123,146 wait:510 click:121,233 wait:570 key:d wait:240 key:m wait:430 key:d wait:200 key:d wait:210 key:m wait:690 key:d wait:270 key:m wait:890'.split())
    check(s,'player.room()===0 && player.position(705).length>0 && player.position(553).length>0')
    s.do(['wait:3850','down:d'])
    check(s,'player.position(705)[0]>128',8000)
    s.do(['up:d','key:n'])
    check(s,'player.position(9).length>0',3000)
    s.do(['shot:versus','key:m','key:b,330'])
    return 'Selected one-player Versus, chose two fighters and Grasslands, moved and threw a projectile against the CPU'

def practice(s):
    check(s,'player.room()===1')
    s.do('click:235,272 click:540,419 wait:550 click:631,392'.split())
    check(s,'paused && player.room()===0')
    s.do(['continue','wait:480'])
    check(s,'player.mouse_look() && player.position(24).length>0')
    x,y=s.f.evaluate('[...player.position(24)]')
    s.do(['key:w,770','key:s,250'])
    check(s,f'Math.hypot(player.position(24)[0]-{x},player.position(24)[1]-{y})>1')
    def ammo():
        v=s.f.evaluate("player.observe(24,'ammunition:1')")
        return float(v.split('=Real(')[1].split(')')[0])
    n=ammo()
    s.do('click:360,224 wait:180 move:452,222 mouse:left wait:580 release:left'.split())
    first=ammo()
    s.do('wait:320 mouse:left wait:500 release:left shot:practice'.split())
    assert ammo()<first<n
    return 'Hosted a local practice map, walked, looked around and fired two bursts. Network play is unavailable.'

def colors(s):
    check(s,'player.room()===34')
    s.do('wait:550 click:603,239 wait:550 click:600,270'.split())
    check(s,'player.room()===51')
    for room in (52,53,54,55,29):
        s.do(['wait:330','click:952,653'])
        check(s,f'player.room()==={room}',3000)
    s.do(['wait:530','click:570,653'])
    check(s,'player.room()===60 && player.position(0)[1]===336')
    def cross(x,key='ArrowRight',jump=False):
        s.page.keyboard.down(key)
        if jump:s.do(['key:ArrowUp,230'])
        sign='>=' if key=='ArrowRight' else '<='
        try:check(s,f'player.position(0)[0]{sign}{x}',3500)
        finally:s.page.keyboard.up(key)
    cross(480)
    check(s,'player.position(0)[1]===528')
    cross(556)
    cross(730,jump=True)
    check(s,'player.position(0)[1]===400')
    cross(940)
    check(s,'player.position(10).length===0 && player.position(0)[1]===528')
    cross(1350,jump=True)
    check(s,'player.position(13).length===0 && player.position(16).length>0')
    s.do(['shot:colors'])
    cross(1138,'ArrowLeft')
    cross(1020,'ArrowLeft',True)
    check(s,'player.position(0)[1]===272')
    cross(896,'ArrowLeft',True)
    check(s,'player.position(0)[1]===208')
    s.do(['key:ControlLeft'])
    check(s,'player.room()===0 && player.position(0).length>0')
    s.do(['wait:400','shot:next-level'])
    return 'Started a new game, completed the tutorial, collected both bottles and used Ctrl to enter level one'

def puzzle(s):
    check(s,'player.room()===203')
    s.do(['wait:510','key:Enter'])
    check(s,'player.room()===125')
    s.do(['wait:580','click:207,178'])
    check(s,'player.room()===2 && player.position(0)[1]>360')
    s.do(['down:ArrowRight'])
    check(s,'player.position(0)[0]>=185')
    s.do(['key:z,185'])
    check(s,'player.position(0)[0]>=253')
    s.do(['up:ArrowRight','wait:540'])
    check(s,'player.position(0)[1]>300')
    s.do(['down:z'])
    check(s,'player.position(0)[1]<205')
    s.do(['down:ArrowRight','wait:180','up:z'])
    check(s,'player.position(0)[0]>=439')
    s.do(['up:ArrowRight'])
    check(s,'player.room()===83 && player.position(0).length>0')
    s.do(['wait:440','key:ArrowRight,240','key:r','wait:500','shot:karoshi'])
    check(s,'player.position(0)[0]===32')
    return 'Selected stage zero, jumped both ledges, cleared it and restarted the following stage with R'

def kingdom(s):
    check(s,'player.room()===4',30000)
    s.do(['wait:670','key:ShiftLeft'])
    check(s,'paused && !stopped')
    for _ in range(16):
        if not s.state()['paused']:break
        s.do(['continue','wait:190'])
    check(s,'!paused && player.room()===2 && player.position(113)[0]===16')
    s.do(['wait:550','key:ArrowRight','wait:740','key:ArrowRight'])
    check(s,'player.position(113)[0]===80')
    s.do(['wait:370','key:ShiftLeft'])
    check(s,'player.room()===0 && player.position(1).length>0')
    s.do(['wait:640','down:ArrowRight'])
    check(s,'player.position(1)[0]>46')
    s.do(['down:ShiftLeft'])
    check(s,'player.position(1)[1]<197',1100)
    s.do(['wait:290','up:ShiftLeft','shot:king-jump'])
    check(s,'player.position(1)[0]>125',2000)
    s.do(['up:ArrowRight','shot:king-run'])
    return 'Advanced the story, navigated the map, entered world one and jumped past the first enemy'

def campaign(s):
    check(s,'player.room()===51')
    s.do(['wait:660','click:80,463'])
    check(s,'player.room()===39 && player.position(0)[1]===352')
    s.do('move:540,342 down:d'.split())
    check(s,'player.position(0)[0]>=122')
    s.do(['key:w,230'])
    check(s,'player.position(2).length>0')
    s.do(['mouse:left','wait:260','key:w,290'])
    check(s,'player.room()===54',5000)
    s.do('release:left up:d wait:540 click:90,462'.split())
    check(s,'player.room()===17 && player.position(0).length>0')
    s.do(['key:d,470','shot:campaign'])
    check(s,'player.position(0)[0]>150')
    return 'Started campaign, jumped the gap, picked up a gun, fired, cleared the tutorial and moved in Team Player'

def forest(s):
    check(s,'player.room()===4',55000)
    # A missing decoder used to expire the audio timer after 100 frames
    # and force demo playback even while trying to start a game.
    start=s.state()['frame']
    check(s,f'gmGPU.counts.frames>{start+210}')
    assert s.state()['room']==4
    s.do(['key:Enter'])
    check(s,'player.room()===5')
    s.do(['wait:1250','key:Enter'])
    check(s,'player.room()===6')
    s.do(['wait:1350','key:z'])
    check(s,'player.room()===64')
    s.do(['wait:1250','key:z','wait:1450','key:z'])
    check(s,'player.room()===10 && player.position(2)[1]>=938')
    assert not s.f.evaluate('player.position(968).length')
    s.do(['wait:250','down:ArrowRight'])
    check(s,'player.position(2)[0]>260',6500)
    s.do(['down:z'])
    check(s,'player.position(2)[1]<905',2500)
    s.do(['wait:200','up:z'])
    check(s,'player.position(2)[0]>1000')
    s.do(['up:ArrowRight','shot:forest'])
    return 'Waited past the old title timeout, started Main Game, selected Emerald Forest and ran and jumped under player control'

def hills(s):
    check(s,'player.room()===4',24000)
    s.do(['click:160,310'])
    check(s,'player.room()===96 && player.position(16).length>0')
    s.do(['down:ArrowRight'])
    check(s,'player.position(16)[0]>=148')
    s.do(['down:Space'])
    check(s,'player.position(16)[0]>=225 && player.position(16)[1]<5930')
    s.do(['up:Space'])
    check(s,'player.position(16)[0]>=475 && /Score: [1-9]/.test(player.caption())')
    s.do(['up:ArrowRight','shot:hills'])
    return 'Started Mushroom Hills, ran and jumped across the first gap, collected coins and checked the score'

def crates(s):
    check(s,'player.room()===3')
    s.do(['key:Space'])
    check(s,'player.room()===2 && player.position(7)[1]>=313')
    s.do(['down:ArrowRight'])
    check(s,'player.position(7)[0]>=240 && player.caption().includes("wumpa: 3")')
    s.do(['key:Shift,190'])
    check(s,'player.position(7)[0]>=350 && player.position(7)[1]<255')
    s.do(['up:ArrowRight','wait:480','key:z,220','wait:370','down:ArrowRight'])
    check(s,'player.position(7)[0]>=400 && player.caption().includes("wumpa: 5 lives: 4")')
    s.do(['up:ArrowRight','shot:crates'])
    return 'Started Test Level, jumped to the next platform, spun through the crate and collected five fruit with four lives remaining'

def tribe(s):
    check(s,'player.room()===35')
    s.do(['wait:780','click:160,290'])
    check(s,'player.room()===0 && player.position(0).length>0')
    s.do('wait:600 click:202,79 click:82,75 click:367,77'.split())
    check(s,'[33,45,42].every(i=>player.position(i).length>0)')
    s.do(['key:Enter','wait:580','key:Enter'])
    # Bushes grow at random locations. Aim for the closest one on the ground.
    target='Math.min(...player.position(29).filter((v,i,a)=>i%2===0 && v>400 && a[i+1]>465))'
    check(s,f'Number.isFinite({target})',46000)
    bush=s.f.evaluate(target)
    s.do(['down:ArrowRight'])
    check(s,f'player.position(0)[0]>={bush-16}',35000)
    s.do(['up:ArrowRight','wait:250','down:ArrowDown'])
    check(s,'!player.observe(0,"food").includes("food=Real(0.0)") && player.observe(0,"food").includes("food=Real(")')
    s.do(['wait:930','up:ArrowDown','shot:gather','down:ArrowLeft'])
    check(s,'player.position(0)[0]<20 && player.observe(0,"food").includes("food=Real(0.0)")',35000)
    s.do(['up:ArrowLeft','key:ArrowDown,1280','shot:cave'])
    check(s,'player.observe(42,"berry_progress").includes("berry_progress=Real(") && !player.observe(42,"berry_progress").includes("berry_progress=Real(0.0)")')
    return 'Recruited all three workers, walked to a berry bush, harvested, returned to the cave and trained a preparer'

def cat_stage(s):
    check(s,'player.room()===5')
    s.do(['key:Space'])
    check(s,'player.room()===0 && player.position(0)[1]===449')
    s.do(['down:ArrowRight'])
    check(s,'player.position(0)[0]>=105')
    s.do(['key:ArrowUp,145'])
    check(s,'player.position(0)[1]<345')
    s.do(['shot:cat-jump'])
    check(s,'player.position(0)[0]>=215')
    s.do(['up:ArrowRight','shot:cat-blocks'])
    return 'Started Stage 1, ran, jumped over the first enemy and reached the first group of blocks'

def torina(s):
    check(s,'player.room()===131')
    s.do(['wait:850','key:Enter'])
    check(s,'player.room()===129')
    s.do(['wait:380','click:96,104'])
    check(s,'player.room()===0 && player.position(523).length>0')
    s.do(['wait:1250','down:ArrowUp'])
    check(s,'player.position(523)[0]>1190')
    s.do(['up:ArrowUp','key:ArrowRight,280','shot:torina','key:m'])
    check(s,'player.room()===126 && player.position(1167).length>0')
    s.do(['key:z,360','shot:torina-map','key:Space'])
    check(s,'player.room()===0 && player.position(523)[0]>1190')
    return 'Started a new game, walked into the car park, turned, opened the city map and returned to the same area'

def highway(s):
    check(s,'player.room()===355 && gmGPU.counts.frames>80')
    s.do(['key:Enter'])
    check(s,'player.room()===349')
    s.do(['wait:1240','key:z'])
    check(s,'player.room()===354')
    s.do('wait:650 key:ArrowRight wait:280 key:z'.split())
    check(s,'player.room()===352')
    s.do(['wait:670','key:z'])
    check(s,'player.room()===0 && player.position(1964).length>0')
    s.do(['down:ArrowRight'])
    check(s,'player.position(1964)[0]>245')
    s.do(['up:ArrowRight','key:x'])
    check(s,'player.observe(1964,"jumping").includes("jumping=Real(1.0)")',1500)
    s.do(['shot:highway'])
    check(s,'player.observe(1964,"jumping").includes("jumping=Real(0.0)")')
    s.do(['key:a'])
    check(s,'player.position(2028).length>0',1200)
    s.do(['shot:highway-attack'])
    return 'Selected Battle Mode, changed fighter, loaded Battle Highway, moved, jumped and triggered a spin attack'

def duel(s):
    check(s,'player.room()===32 && gmGPU.counts.frames>105')
    s.do('key:h wait:510 key:h wait:510 key:s wait:310 key:s wait:310 key:h wait:510 key:h wait:310 key:d wait:220 key:h wait:410 key:h'.split())
    check(s,'player.room()===1 && player.position(362).length>0 && player.position(307).length===0')
    # The thrown weapon has the same name as a sprite at index 60.
    # Require object 15 to exist, even when the CPU attacks first.
    for _ in range(8):
        s.do(['key:u'])
        if s.f.evaluate('player.position(15).length>0'):break
        s.page.wait_for_timeout(160)
        if s.f.evaluate('player.position(15).length>0'):break
    check(s,'player.position(15).length>0',1600)
    s.do(['shot:duel','wait:490','down:d','key:w,165','key:h','key:j','up:d'])
    check(s,'player.position(16)[0]!==176')
    start=s.state()['frame']
    check(s,f'gmGPU.counts.frames>{start+240} && player.room()===1')
    s.do(['shot:grasslands'])
    return 'Started a one-player duel on Grasslands, verified a kunai projectile, moved and continued the fight against the CPU'

def bridge(s):
    check(s,'player.room()===37')
    s.do(['click:330,287'])
    check(s,'player.room()===1')
    s.do(['click:69,24'])
    check(s,'player.room()===2')
    s.do('wait:250 click:98,9 click:384,240 click:195,8 click:384,240 wait:300'.split())
    check(s,'player.observe(46,"aantal_members").includes("aantal_members=Real(3.0)")')
    check(s,'player.observe(-1,"cost").includes("cost=Real(300.0)")')
    s.do(['click:427,10'])
    check(s,'player.position(24)[0]>380',61000)
    s.do(['shot:bridge-crossing'])
    check(s,'player.position(41).length>0',62000)
    s.do(['shot:bridge-complete','click:333,375'])
    check(s,'player.room()===1')
    return 'Built a three-member bridge for $300, ran the train across it, completed level 1 and returned to the level list'

def hover(s):
    check(s,'player.room()===2',60000)
    s.do(['wait:1280','click:105,230'])
    check(s,'player.room()===44 && player.mouse_look() && player.position(66).length>0')
    s.do(['wait:1380','down:w'])
    check(s,'player.position(66)[0]>170')
    s.do('up:w move:397,310 move:448,307 mouse:left'.split())
    check(s,'player.position(71).length>0')
    s.do(['shot:hover-fire','release:left','key:d,650','key:w,460','shot:hover'])
    check(s,'player.position(66)[1]!==112')
    s.do(['key:Escape'])
    check(s,'player.room()===2 && !paused')
    return 'Entered the 3D tutorial, drove forward, aimed, fired a shell, turned and returned to the main menu'

def valley(s):
    check(s,'player.room()===9 && gmGPU.counts.frames>350',22000)
    s.do(['click:321,375'])
    check(s,'player.room()===11')
    s.do('wait:400 click:232,142 shot:valley-menu click:245,458'.split())
    check(s,'player.room()===15')
    s.do(['wait:840','click:190,149'])
    check(s,'player.position(0).length>0')
    y=s.f.evaluate('player.position(0)[1]')
    s.do('move:318,66 down:ArrowUp mouse:left'.split())
    check(s,f'player.position(0)[1]<{y-65} && player.position(10).length>0',4500)
    s.do(['shot:valley','release:left','up:ArrowUp'])
    return 'Changed the team size, started Valley of Strife, spawned a footsoldier, advanced and fired the rifle'

def resort(s):
    check(s,'player.room()===18 && player.position(115).length>0',32000)
    s.do(['key:Enter,240'])
    check(s,'player.position(338).length>0')
    s.do('wait:370 key:ArrowRight,200 wait:310 key:Enter,240'.split())
    check(s,'paused')
    assert 'No saved game' in s.state()['notice']
    # The game sleeps for three seconds on selection. Wait for the VM
    # to resume stepping before sending more input.
    resume=s.state()['frame']
    s.do(['continue'])
    check(s,f'gmGPU.counts.frames>{resume+24}',26000)
    s.do(['key:ArrowLeft,260'])
    selection=s.state()['frame']
    check(s,f'gmGPU.counts.frames>{selection+12}')
    for _ in range(3):
        s.do(['key:Enter,360','wait:850'])
        if s.state()['room']!=18:break
    check(s,'player.room()===39',26000)
    for _ in range(22):
        if s.state()['room']!=39:break
        s.page.keyboard.press('Space',delay=135)
        s.page.wait_for_timeout(115)
    check(s,'player.room()===11 && player.position(407).length>0',24000)
    rings=s.f.evaluate('player.position(4).length')
    s.do(['down:ArrowRight'])
    check(s,'player.position(407)[0]>3200',36000)
    check(s,f'player.position(407)[0]>4900 && player.position(4).length<{rings}',22000)
    s.do(['up:ArrowRight','shot:resort'])
    return 'Handled Continue with no save, selected New Game, advanced the dialogue and ran through rings in Tropical Resort Act 1'

def factory(s):
    check(s,'player.room()===24 && player.position(41).length>0',35000)
    assert 90 in json.loads(s.f.evaluate('player.controls()'))['keys']
    s.do(['wait:980','key:n'])
    check(s,'player.room()===1 && player.position(0)[1]>365')
    s.do(['wait:550'])
    for count in (2,1):
        s.do(['down:ArrowRight'])
        check(s,'player.position(0)[0]>=158')
        s.do(['up:ArrowRight','wait:120','down:z'])
        check(s,'player.position(0)[1]<338',2000)
        s.do(['down:ArrowRight','up:z'])
        check(s,'player.position(0)[0]>=254')
        s.do(['up:ArrowRight','wait:260'])
        check(s,'player.position(0)[1]>302 && player.position(0)[1]<306')
        s.do(['down:z'])
        check(s,'player.position(0)[1]<287',2000)
        s.do(['down:ArrowRight','up:z'])
        check(s,f'player.position(0).length==={(count-1)*2}')
        s.do(['up:ArrowRight','wait:500'])
    check(s,'player.room()===2 && player.position(0).length===4')
    s.do(['wait:1200','key:Space','wait:480','key:ArrowRight,255','shot:factory'])
    check(s,'Math.max(player.position(0)[0],player.position(0)[2])>140')
    s.do(['key:r'])
    # Restart can reverse the instance enumeration order.
    check(s,'[player.position(0)[0],player.position(0)[2]].sort((a,b)=>a-b).join() === "64,128"')
    return 'Cleared the first level with both workers, switched control on level 2 and verified restart'

def training_range(s):
    check(s,'player.room()===11')
    s.do('wait:490 click:81,109'.split())
    check(s,'player.room()===12 && player.mouse_look()')
    check(s,'player.observe(-1,"hintshow").includes("hintshow=Real(2.0)")',22000)
    s.do(['down:w'])
    check(s,'player.position(0)[0]>1700')
    s.do(['down:q'])
    check(s,'player.position(0)[0]>1770')
    s.do(['up:q','up:w','key:Space,220','wait:540','down:s'])
    check(s,'player.position(0)[0]<=1578')
    s.do(['up:s','down:a'])
    check(s,'player.observe(-1,"pistolrel").includes("pistolrel=Real(16.0)")',7000)
    s.do(['up:a','down:d'])
    check(s,'player.position(0)[1]>=1456')
    s.do(['up:d','key:w,340','move:320,240','mouse:left','wait:450','release:left'])
    check(s,'player.observe(-1,"pistolrel").includes("pistolrel=Real(15.0)")')
    s.do(['shot:range'])
    return 'Entered Training, walked, ran, picked up the pistol and fired a round at the range'

def crystal(s):
    check(s,'player.room()===49 && gmGPU.counts.frames>75')
    s.do(['click:188,104'])
    check(s,'player.room()===25 && player.position(145).length>0',90000)
    s.do(['wait:480','click:211,184'])
    check(s,'player.position(240).length>0')
    # New game asks to clear the save in this isolated, empty test profile.
    s.do('wait:580 confirm-next click:72,184'.split())
    check(s,'player.room()===34 && player.position(239).length>0')
    s.do('wait:2960 click:189,125'.split())
    check(s,'player.room()===5 && player.position(49).length>0',21000)
    s.do(['wait:840','down:d'])
    check(s,'player.position(49)[0]>=466',9500)
    s.do(['key:w,565'])
    check(s,'/Score: [1-9]/.test(player.caption())',6500)
    s.do(['up:d','shot:crystal'])
    return 'Started a new game, entered Crystal Falls, jumped past the first obstacles and scored from rings'

def fourth_cat(s):
    check(s,'player.room()===19')
    s.do(['wait:440','key:Enter'])
    check(s,'player.room()===0 && player.position(0).length>0')
    s.do(['down:ArrowRight'])
    check(s,'player.position(0)[0]>=213')
    s.do(['key:ArrowUp,360'])
    check(s,'player.position(0)[1]<230')
    check(s,'player.position(0)[0]>=420',5000)
    s.do(['up:ArrowRight','shot:cat-four'])
    return 'Started the first stage, jumped past the first enemy and advanced beyond the spike row'

def agent(s):
    check(s,'player.room()===55',25000)
    s.do(['wait:480','click:640,243'])
    for room in (48,53):
        check(s,f'player.room()==={room}',18000)
        for _ in range(44):
            if s.state()['room']!=room:break
            s.page.mouse.click(*s.point(685,558),delay=115)
            s.page.wait_for_timeout(146)
    check(s,'player.room()===16 && player.position(0)[1]===472',21000)
    s.do(['down:d'])
    check(s,'player.position(0)[0]>=649')
    s.do(['key:w,475','wait:65','key:w,290'])
    check(s,'player.position(0)[0]>=970')
    s.do(['up:d','wait:660','shot:agent'])
    return 'Advanced the briefing, entered the snow mission, climbed the first steps and reached the double-jump sign'

def zombies(s):
    check(s,'player.room()===1 && paused',60000)
    s.do(['continue','wait:420','click:316,172'])
    check(s,'player.room()===21')
    s.do(['click:315,145'])
    check(s,'player.room()===5 && player.position(0).length>0')
    s.do('move:512,407 mouse:left key:w,580 release:left'.split())
    check(s,'player.position(0)[1]<220 && player.position(309).length>0')
    s.do(['shot:zombies'])
    return 'Passed the first launch prompt, selected Classic, moved the soldier and fired the starting pistol in level 1'

def galaxy(s):
    s.do(['wait:720','key:Space'])
    check(s,'player.room()===33')
    s.do(['click:176,70'])
    check(s,'player.room()===28 && player.position(1).length>0')
    s.do(['down:ArrowRight'])
    check(s,'player.position(1)[0]>250')
    s.do(['down:ArrowUp'])
    check(s,'player.position(1)[1]<466')
    s.do(['up:ArrowUp'])
    check(s,'paused && player.position(217).length>0')
    s.do(['up:ArrowRight','continue'])
    check(s,'!paused && player.position(209).length>0')
    s.do(['shot:galaxy'])
    return 'Started a new game, jumped and ran to the castle, then advanced the dialogue into the opening scene'

def sector_one(s):
    check(s,'player.room()===59 && JSON.parse(player.script_errors()).length===0')
    s.do(['key:Enter'])
    check(s,'player.room()===11')
    s.do(['wait:840','key:Enter'])
    check(s,'player.observe(172,"tier").includes("main") && player.position(182).length>0')
    # Some bundled settings lead to a warning with Continue highlighted.
    # Leave all defaults selected. Never choose the reset option.
    for _ in range(8):
        if s.state()['room']!=11:break
        s.do(['wait:950','key:Enter','wait:285'])
    check(s,'player.room()===52 && player.observe(-1,"cut").includes("Real(1.0)")')
    s.do(['wait:2250','key:Escape'])
    check(s,'player.room()===52 && player.observe(-1,"cut").includes("Real(2.0)")')
    s.do(['wait:1150','key:c','wait:310','key:Escape'])
    check(s,'player.room()===18 && player.position(234).length>0')
    s.do(['wait:1120','shot:sector-one','key:Escape'])
    check(s,'player.position(234).length===0')
    s.do(['down:ArrowRight'])
    check(s,'player.position(0)[0]>1610')
    s.do(['down:ArrowUp'])
    check(s,'player.position(0)[1]<3220')
    s.do(['up:ArrowUp'])
    check(s,'player.position(0)[0]>=2065')
    s.do(['up:ArrowRight','key:x'])
    check(s,'player.position(114).length>0')
    s.do(['wait:1120','key:c'])
    check(s,'player.position(195).length>0')
    s.do(['wait:620','shot:logbook','key:c','wait:380','down:ArrowRight'])
    check(s,'player.position(0)[0]>=2125')
    count=s.f.evaluate('player.position(133).length')
    s.do(['up:ArrowRight','key:z'])
    check(s,f'player.position(133).length<{count}')
    s.do(['shot:crate-kick'])
    return 'Selected Normal, advanced both cutscenes, entered Sector 1, jumped, fired the shotgun, read a logbook and kicked a crate apart'

def chase(s):
    check(s,'player.room()===24',24000)
    s.do(['wait:340','key:p','key:r','key:Enter','down:ArrowRight'])
    check(s,'player.position(6)[0]>510')
    s.do(['down:ArrowUp'])
    check(s,'player.position(6)[1]<400')
    s.do(['up:ArrowUp','wait:490','up:ArrowRight','shot:chase'])
    check(s,'/Score: [1-9]/.test(player.caption())')
    check(s,'player.room()===24')
    s.do(['wait:650','shot:chase-result','key:Enter'])
    check(s,'player.position(6).length>0 && player.position(18).length>0')
    return 'Entered a name, ran and jumped ahead of the wall, scored on defeat, returned to the menu and restarted'

def offline_lobby(s):
    check(s,'player.room()===4')
    s.do(['wait:570','click:105,103','click:170,417'])
    check(s,'player.room()===1')
    s.do(['wait:340','click:129,383'])
    # This game's server list and opponents are simulated locally. The
    # original lobby waits a random number of frames for AI players.
    check(s,'player.position(0).length>0',125000)
    s.do(['wait:520'])
    x,y=s.f.evaluate('player.position(0).slice(0,2)')
    s.do(['move:590,250','mouse:left','down:d','down:w'])
    check(s,'/gun_index=Real\\([1-9]/.test(player.observe(0,"gun_index"))')
    check(s,f'player.position(0)[0]>{x}+12 && player.position(0)[1]<{y}-10')
    s.do(['up:w','wait:410','up:d','wait:1950','release:left','shot:bot-match'])
    return 'Selected a lobby, readied up, joined the built-in offline bots, moved, jumped and fired the shotgun'

routes={1:first,2:second,3:worm,4:example,5:challenge,6:third_city,7:cats,8:shotgun,9:classic_platformer,10:coaster,11:offline_versus,12:practice,13:colors,14:puzzle,15:kingdom,16:campaign,17:forest,18:hills,19:crates,21:tribe,22:cat_stage,23:torina,24:highway,25:duel,26:bridge,27:hover,28:valley,29:resort,30:factory,31:training_range,32:crystal,33:fourth_cat,34:agent,35:zombies,36:galaxy,37:sector_one,38:chase,39:offline_lobby}
routes.update({int(k):frames.replay for k in frames.routes()})
def run(browser,rank):
    s=Session(browser,rank,stepped=routes[rank] is frames.replay)
    row={'rank':rank,'id':s.game['id'],'title':s.game['title']}
    try:
        row['verified']=routes[rank](s)
    except Exception as e:
        row['problem']=str(e)[:450]
        try:s.do([f'shot:failed-{rank}'])
        except Exception:pass
        raise
    finally:
        try:row['state']=s.state()
        except Exception:pass
        print(row,flush=True)
        with (WORK/'gameplay.jsonl').open('a',encoding='utf8') as log:log.write(json.dumps(row)+'\n')
        s.close()

if __name__=='__main__':
    with sync_playwright() as pw:
        b=pw.chromium.launch(channel='msedge',headless=True,args=['--mute-audio'])
        for rank in list(map(int,sys.argv[1:])) or list(routes):run(b,rank)
        b.close()
