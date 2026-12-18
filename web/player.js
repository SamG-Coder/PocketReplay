const $ = id => document.getElementById(id);
const canvas = $('game'), overlay = $('overlay'), go = $('go'), pause = $('pause');
const audio = new Set(), messages = [], held = new Set(), releases = [];
const title = decodeURIComponent('@@NAME@@');
const preview = window.parent !== window;
document.title = $('caption').textContent = title;
let player, stopped=false, paused=true, muted=false, next=0, frame=0;
const gmUI = {
  gamma(r,g,b) {
    // Interpolate each channel towards black or white for legacy fades.
    [r,g,b].forEach((v,i)=>{
      const channel=$('gamma'+'RGB'[i]);
      channel.setAttribute('slope',1-Math.abs(v));
      channel.setAttribute('intercept',Math.max(0,v));
    });
    canvas.style.filter=r||g||b?'url(#displayGamma)':'';
  },
  audioContext(ctx) { audio.add(ctx); return ctx; },
  message(text) { if (text.trim()) messages.push(text.trim()); },
  failure(error) {
    if (stopped) return;
    console.error('Player:',error);if(preview)window.parent.postMessage({problem:String(error)},'*');
    stopped=true;
    presentNotice(String(error), 'Reload', restart, false);
  }
};

function syncSound() {
  for (const ctx of audio) {
    if(ctx.state==='closed') continue;
    if(paused || muted || document.hidden) ctx.suspend().catch(()=>{});
    else ctx.resume().catch(()=>{});
  }
}
function restart() { if(preview) parent.postMessage({restart:true},'*');else location.reload(); }
function presentNotice(text,label,action,heading=true) {
  paused=true;
  pause.disabled=true;
  overlay.hidden=false;
  $('notice').textContent=text;
  $('notice').classList.toggle('title',heading);
  go.textContent=label;
  go.hidden=false;
  go.onclick=action;
  go.focus({preventScroll:true});
  syncSound();
}
function resume() {
  if(stopped || !player) return;
  if(messages.length){
    presentNotice(messages.shift(),'Continue',resume,false);
    return;
  }
  paused=false;
  pause.disabled=false;
  overlay.hidden=true;
  canvas.focus({preventScroll:true});
  player.focus(true);
  syncSound();
  next=performance.now();
  cancelAnimationFrame(frame);
  frame=requestAnimationFrame(tick);
}
function suspend() {
  if(paused || stopped || !player) return;
  if(document.pointerLockElement===canvas)document.exitPointerLock();
  player.focus(false);
  held.clear();
  releases.length=0;
  presentNotice('Paused','Resume',resume);
}
function tick(time) {
  if(paused || stopped) return;
  try {
    if(time-next>250) next=time;
    for(let n=0; time>=next && n<4; n++) {
      const delay=player.step();
      if(!stopped&&player.room()!==lastRoom)refreshRoom();
      if (stopped) return;
      if(!player.mouse_look() && document.pointerLockElement===canvas)document.exitPointerLock();
      for(const release of releases.splice(0)) release();
      held.clear();
      if(delay<0){
        stopped=true;
        presentNotice('Game ended','Play again',restart);
        return;
      }
      next+=delay;
      $('caption').textContent=player.caption() || title;
      canvas.style.cursor=player.cursor()?'default':'none';
      if(messages.length) return resume();
    }
    frame=requestAnimationFrame(tick);
  } catch(e) {gmUI.failure(e);}
}
function start() {
  try {
    player=new wasm_bindgen.Player(bytes('@@PROJECT@@'));
    if (!stopped) {
      initView();
      resume();
      const controls=JSON.parse(player.controls());
      if(preview) parent.postMessage({ready:true,controls},'*');
      else mountControls($('deck'),title,controls,false,virtualKey);
    }
  } catch(e) {gmUI.failure(e);}
}

function bytes(encoded) {
  if (Uint8Array.fromBase64) return Uint8Array.fromBase64(encoded);
  const raw=atob(encoded), data=new Uint8Array(raw.length);
  for(let i=0;i<data.length;i++) data[i]=raw.charCodeAt(i);
  return data;
}

async function boot() {
  const stream=new Blob([bytes('@@WASM@@')]).stream().pipeThrough(new DecompressionStream('gzip'));
  await Promise.all([gmGPU.init(canvas),new Response(stream).arrayBuffer().then(module_or_path=>wasm_bindgen({module_or_path}))]);
  if (preview) start();
  else presentNotice(title,'Play',start);
}

pause.onclick=suspend;
$('restart').onclick=restart;
$('mute').onclick=()=>{
  muted=!muted;
  $('mute').title=muted?'Unmute':'Mute';
  $('mute').setAttribute('aria-label',$('mute').title);
  $('volume').setAttribute('d',muted?'M16 9l6 6m0-6-6 6':'M16 8q4 4 0 8M19 5q7 7 0 14');
  syncSound();
  if(!paused) canvas.focus();
};
$('full').onclick=async()=>{
  try {
    if (document.fullscreenElement) await document.exitFullscreen();
    else await document.documentElement.requestFullscreen();
  } catch(e) {console.warn(e);}
  if(!paused) canvas.focus();
};
document.addEventListener('visibilitychange',()=>{if(document.hidden) suspend();});
window.addEventListener('blur',()=>{
  if(!paused && player) {player.focus(false);held.clear();releases.length=0;}
});
window.addEventListener('focus',()=>{if(!paused && player)player.focus(true);});
window.addEventListener('keydown',e=>{
  if($('viewMenu').open)return;
  if(feed&&['PageUp','PageDown'].includes(e.key)){
    e.preventDefault();if(!e.repeat)parent.postMessage({swipe:e.key==='PageUp'?-1:1},'*');return;
  }
  if(paused && e.key==='Escape' && !stopped && player && !e.repeat) {
    e.preventDefault();
    resume();
    return;
  }
  if(paused || e.metaKey || document.activeElement!==canvas) return;
  // Ctrl and Alt are also Game Maker buttons. Accept them on their own
  // and with movement keys without capturing browser shortcuts like Ctrl+L.
  if((e.ctrlKey || e.altKey) && !/^(Control|Alt|Shift)(Left|Right)$|^Arrow(Left|Right|Up|Down)$|^Space$/.test(e.code))return;
  e.preventDefault();
  if(e.repeat) return;
  const text=e.key.length===1 ? e.key : ({Enter:'\r',Backspace:'\b',Tab:'\t'}[e.key]||'');
  held.add(e.code);
  player.key(e.code,text,true);
});
window.addEventListener('keyup',e=>{
  if(paused)return;
  const up=()=>player.key(e.code,'',false);
  if(held.has(e.code)) releases.push(up); else up();
});
function pointer(e,b) {
  if(paused)return;
  const r=canvas.getBoundingClientRect();
  if(player.mouse_look()){
    const moving=e.type==='pointermove';
    player.relative(moving?e.movementX*canvas.width/r.width:0,
                    moving?e.movementY*canvas.height/r.height:0,b);
    return;
  }
  player.pointer((e.clientX-r.left)*canvas.width/r.width,(e.clientY-r.top)*canvas.height/r.height,b);
}
canvas.oncontextmenu=e=>e.preventDefault();
canvas.onpointermove=e=>pointer(e,0);
canvas.onpointerdown=e=>{
  if(paused)return;
  canvas.focus();
  // Pointer capture is unavailable while the mouse is locked. A denied
  // capture must never swallow the button event (e.g. repeated shots).
  if(!document.pointerLockElement){
    try { canvas.setPointerCapture(e.pointerId); } catch {}
  }
  if(player.mouse_look()&&e.pointerType==='mouse'&&e.button===0&&!document.pointerLockElement){
    try { canvas.requestPointerLock?.()?.catch(()=>{}); } catch {}
  }
  syncSound();
  const b=[1,3,2][e.button]||0;
  held.add(b);
  pointer(e,b);
};
canvas.onpointercancel=canvas.onpointerup=e=>{
  const b=[1,3,2][e.button]||0;
  if(held.has(b)) releases.push(()=>pointer(e,-b)); else pointer(e,-b);
};
function virtualKey({input,text,down}){
  if(!player||stopped||paused||!input)return;
  if(down){syncSound();held.add(input);player.key(input,text,true);}
  else if(held.has(input))releases.push(()=>player.key(input,'',false));
  else player.key(input,'',false);
}
window.addEventListener('message',e=>{
  if(e.source===parent&&preview&&e.data?.input)virtualKey(e.data);
});

const feed=preview&&window.name==='play-feed';
const screenArea=document.querySelector('main');
let swipe;
if(feed){
  screenArea.addEventListener('pointerdown',e=>{
    if(e.pointerType==='touch'&&e.isPrimary&&!e.target.closest('button,#box')&&!(e.target===canvas&&player?.mouse_look()))
      swipe={x:e.clientX,y:e.clientY,id:e.pointerId,start:performance.now()};
  },true);
  screenArea.addEventListener('pointerup',e=>{
    if(swipe?.id!==e.pointerId)return;
    const dy=e.clientY-swipe.y,dx=e.clientX-swipe.x;
    if(Math.abs(dy)>Math.max(70,Math.abs(dx)*1.6)&&performance.now()-swipe.start<600)
      parent.postMessage({swipe:dy<0?1:-1},'*');
    swipe=null;
  },true);
  screenArea.addEventListener('pointercancel',()=>swipe=null);
}
window.addEventListener('wheel',e=>{
  if($('viewMenu').open||e.target.closest('#box,#deck'))return;
  e.preventDefault();
  if(feed&&!e.shiftKey)parent.postMessage({wheel:e.deltaY},'*');
  else pointer(e,e.deltaY<0?4:-4);
},{passive:false});

// Transform only the presentation. GML still sees the original room and mouse units.
const views=new Map(), menu=$('viewMenu');
let lastRoom,wasPlaying=false;
function refreshRoom(){
  lastRoom=player.room();
  $('rooms').value=String(lastRoom);
  const settings=views.get(lastRoom)||{mode:'fit',zoom:100,panX:0,panY:0};
  for(const id of ['zoom','panX','panY'])$(id).value=settings[id];
  $('expand').hidden=!player.can_expand();
  chooseMode($('expand').hidden&&settings.mode==='expand'?'fit':settings.mode);
}
function resizeView(){
  const w=screenArea.clientWidth,h=screenArea.clientHeight;
  const fit=Math.min(w/canvas.width,h/canvas.height),fill=Math.max(w/canvas.width,h/canvas.height);
  const {mode,zoom,panX,panY}=views.get(lastRoom)||{mode:'fit',panX:0,panY:0};
  const scale=mode==='fit'||mode==='expand'?fit:mode==='fill'?fill:fit*zoom/100;
  const width=canvas.width*scale,height=canvas.height*scale;
  const position=(gap,pan)=>gap*.5+(mode==='custom'?Math.min(0,gap)*pan/200:0);
  Object.assign(canvas.style,{width:width+'px',height:height+'px',
    top:position(h-height,panY)+'px',left:position(w-width,panX)+'px'});
  $('panX').disabled=width<=w+.1;
  $('panY').disabled=height<=h+.1;
  $('percent').textContent=(zoom||100)+'%';
}
function chooseMode(mode){
  const values={mode};
  for(const id of ['zoom','panX','panY'])values[id]=Number($(id).value);
  views.set(lastRoom,values);
  player.expand(mode==='expand'?screenArea.clientWidth/screenArea.clientHeight:0);
  for(const opt of ['fit','fill','expand','custom'])$(opt).setAttribute('aria-pressed',String(mode===opt));
  $('adjust').hidden=mode!=='custom';
  $('viewHelp').textContent={fit:'Shows the full game at its original proportions.',fill:'Fills the screen and crops the edges.',expand:'Shows more of this room vertically. Games that use camera height for gameplay may behave differently.',custom:'Zoom in to move the camera. Fit restores the full frame.'}[mode];
  resizeView();
}
new ResizeObserver(()=>{
  if(player&&!stopped&&views.get(lastRoom)?.mode==='expand')
    player.expand(screenArea.clientWidth/screenArea.clientHeight);
  resizeView();
}).observe(screenArea);
new MutationObserver(resizeView).observe(canvas,{attributes:true,attributeFilter:['width','height']});
function initView(){
  for(const [id,name,w,h] of JSON.parse(player.rooms())){
    $('rooms').add(new Option((name||'Room '+id)+' · '+w+' × '+h,id));
  }
  refreshRoom();
  $('view').disabled=false;
}
for(const mode of ['fit','fill','expand','custom'])$(mode).onclick=()=>chooseMode(mode);
for(const id of ['zoom','panX','panY'])$(id).oninput=()=>chooseMode('custom');
$('view').onclick=()=>{
  if(stopped||!player)return;
  wasPlaying=!paused;
  if(wasPlaying){paused=true;cancelAnimationFrame(frame);player.focus(false);held.clear();releases.length=0;syncSound();}
  refreshRoom();$('rooms').onchange();menu.showModal();
};
$('rooms').onchange=()=>{$('enterRoom').textContent=Number($('rooms').value)===lastRoom?'Restart room':'Go to room';};
$('done').onclick=()=>menu.close();
menu.onclose=()=>{if(wasPlaying&&!stopped)resume();};
$('enterRoom').onclick=()=>{
  try{
    messages.length=0;
    player.jump(Number($('rooms').value));
    if(!stopped){refreshRoom();wasPlaying=true;}
  }catch(e){gmUI.failure(e);}
  menu.close();
};
boot().catch(gmUI.failure);
