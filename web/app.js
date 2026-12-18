// The catalogue is public metadata. Game bytes only enter IndexedDB on request.
const $=id=>document.getElementById(id);
const panel=$('panel'), search=$('search'), grid=$('grid');
const LIMIT=128*1024*1024, size=36, archive='https://yygarchive.org/';
const workerData='@@WORKER@@', templateData='@@TEMPLATE@@';
const checks=@@CHECKS@@;
const replaySteps=@@GAMEPLAY@@;
const demo=@@DEMO@@;
const site=@@SITE@@;
const archiveHost=window!==parent&&location.href==='about:srcdoc'&&window.name.match(/^pocket-archive-(\d+)$/);
function exitArchive(){parent.postMessage({closePocketReplay:true},'https://yygarchive.org');}
let topRated;
let games=[], index=new Map(), downloads=new Map(), tab='Explore', page=0, feature=0;
let db, workerURL, template, current, toastTimer, shuffleOrder=null, sortSet=false;
const readList=key=>{try{return JSON.parse(localStorage.getItem('yyg.'+key))||[];}catch{return [];}};
const saveList=(key,value)=>{try{localStorage.setItem('yyg.'+key,JSON.stringify(value));}catch{}};
let hearts=new Set(readList('hearts')), recent=readList('recent');
const icon=id=>'<svg aria-hidden="true"><use href="#'+id+'"/></svg>';
function node(tag,cls,text) {
  const n=document.createElement(tag);
  if(cls)n.className=cls;
  if(text!=null)n.textContent=text;
  return n;
}
function button(label,cls,click,symbol) {
  const n=node('button',cls,label);
  if(symbol)n.insertAdjacentHTML('afterbegin',icon(symbol));
  n.onclick=click;
  return n;
}
function setLabel(btn,label){btn.title=label;btn.setAttribute('aria-label',label);}
function say(text){
  clearTimeout(toastTimer);$('toast').textContent=text;$('toast').hidden=false;
  toastTimer=setTimeout(()=>$('toast').hidden=true,3500);
}
function openDb(){
  return new Promise((ok,fail)=>{
    const req=indexedDB.open('yyg.explorer.v1',1);
    req.onupgradeneeded=()=>['files','cards','catalogue'].forEach(store=>req.result.createObjectStore(store));
    req.onsuccess=()=>ok(req.result);
    req.onerror=()=>fail(req.error);
  });
}
function store(name,key,value){
  if(!db)return Promise.resolve();
  return new Promise((ok,fail)=>{
    const tx=db.transaction(name,value===undefined?'readonly':'readwrite');
    const s=tx.objectStore(name);
    const req=value===undefined?(key===null?s.getAll():s.get(key)):value===null?s.delete(key):s.put(value,key);
    tx.oncomplete=()=>ok(req.result);
    tx.onabort=()=>fail(tx.error);
  });
}
function textOnly(html) {
  const raw=String(html||'').replace(/<br\s*\/?>|<\/p>/gi,'\n').replace(/<[^>]*>/g,'');
  return raw.replace(/&(lt|gt|quot|apos|#39|amp|nbsp);/g,(_,n)=>({lt:'<',gt:'>',quot:'"',apos:"'","#39":"'",amp:'&',nbsp:' '})[n]).trim();
}
function fileType(g){return g.path.split('.').at(-1).toUpperCase().slice(0,5);}
function display(g){return g.id===129932?'Falling in Style II':g.title.trim()||'Untitled';}
const shortBytes=n=>(n/(1024*1024)).toFixed(1)+' MiB';
function paint(el,g) {
  const card=downloads.get(g.id);
  const img=el.querySelector('img')||node('img');
  if(card?.pic){img.alt='Game preview';img.src=card.pic;el.querySelector("canvas")?.remove();el.prepend(img);}
  else img.remove();
  el.querySelector('.tag')?.remove();
  const label=card?.issue?'Check failed':card?.ready?'Played':card?'Downloaded':checks[g.id]==='rendered'?'Startup tested':fileType(g);
  if(card){
    const marker=node('span','tag',card.issue?'!':'');
    if(!card.issue)marker.innerHTML=icon('check');
    marker.title=label;marker.setAttribute('aria-label',label);
    el.append(marker);
  }
}
function updateCard(g,values) {
  if(!g.id||!db)return;
  const card={...downloads.get(g.id),...values,id:g.id};
  downloads.set(g.id,card);
  store('cards',g.id,card).catch(()=>{});
  document.querySelectorAll('[data-art="'+g.id+'"]').forEach(n=>paint(n,g));
}
function fav(btn,g){
  const liked=hearts.has(g.id);
  btn.classList.toggle('liked',liked);
  setLabel(btn,liked?'Remove from favourites':'Add to favourites');
  btn.setAttribute('aria-pressed',String(liked));
  btn.onclick=()=>{
    if(liked)hearts.delete(g.id);else hearts.add(g.id);
    saveList('hearts',[...hearts]);
    fav(btn,g);
    if(tab==='Favourites') render();
    else document.querySelectorAll('[data-like="'+g.id+'"]').forEach(b=>fav(b,g));
  };
  btn.dataset.like=g.id;
}
function gameInfo(g){
  return [g.category,g.date.slice(0,4)].filter(Boolean).join('  ·  ');
}
function tile(g) {
  const card=node('div','tile');
  const art=button('','art',()=>openGame(g,true),'play');
  art.dataset.art=g.id;
  setLabel(art,'Play '+display(g));
  if(!downloads.get(g.id)?.pic){const canvas=node('canvas');illustrate(canvas,g);art.prepend(canvas);}
  paint(art,g);
  const like=button('','round mini',null,'heart');
  fav(like,g);
  const label=button('','label',()=>openGame(g));
  const subtitle=[g.dev.trim(),g.date.slice(0,4)].filter(Boolean).join('  ·  ');
  label.append(node('strong','',display(g)),node('small','',subtitle));
  setLabel(label,'Details for '+display(g));
  card.append(art,label,like);
  return card;
}
function shelf(name,list,subtitle){
  if(!list.length)return;
  const h=node('div','heading'), row=node('div','shelf');
  const caption=node('div');
  caption.append(node('h2','',name));
  caption.title=subtitle;
  h.append(caption);
  for(const [kind,dx] of [['back',-1],['next',1]]){
    const b=button('','round',()=>row.scrollBy({left:dx*row.clientWidth*.86,behavior:'smooth'}),kind);
    setLabel(b,(dx>0?'More ':'Previous ')+name);h.append(b);
  }
  for(const g of list) row.append(tile(g));
  $('shelves').append(h,row);
  const [prev,next]=h.querySelectorAll('button');
  function arrows(){
    const room=row.scrollWidth-row.clientWidth;
    prev.hidden=next.hidden=room<2;
    prev.disabled=row.scrollLeft<2;
    next.disabled=row.scrollLeft>room-2;
  }
  row.addEventListener('scroll',arrows,{passive:true});
  row.updateArrows=arrows;
  requestAnimationFrame(arrows);
}
window.addEventListener('resize',()=>document.querySelectorAll('.shelf').forEach(row=>row.updateArrows()));
function findDev(g){selectTab('Explore');search.value='@'+g.dev.trim();render();window.scrollTo(0,0);}
function hydrate(ids){return ids.map(id=>index.get(id)).filter(Boolean);}
function searchId(s) {
  const m=s.match(/^(?:(?:https?:\/\/)?(?:www\.)?yygarchive\.org\/)?(?:#play=|#game=|game\/|#)?(\d+)\/?$/i);
  return m?Number(m[1]):null;
}
function render() {
  if(!games.length)return;
  const query=search.value.trim().toLowerCase(), id=searchId(query);
  const genre=$('genre').value, year=$('year').value, type=$('type').value, sort=$('sort').value;
  const home=tab==='Explore'&&!query&&!genre&&!year&&!type&&sort==='downloads'&&!page;
  $('shelves').replaceChildren();
  const shortcuts=$('shortcuts');shortcuts.replaceChildren();
  if(home&&recent.length){
    shortcuts.append(node('h3','','Jump back in'));
    for(const g of hydrate(recent.slice(0,6))){
      const item=button('','shortcut',()=>openGame(g,true));
      const pic=downloads.get(g.id)?.pic;
      const art=node(pic?'img':'canvas');
      if(pic){art.src=pic;art.alt='';}else illustrate(art,g);
      item.append(art,node('span','',display(g)));
      shortcuts.append(item);
    }
  }
  if(home) {
    shelf('Play in your browser',tested().slice(0,18),'Games that passed the startup check');
    topRated??=games.filter(g=>g.nratings>=100)
      .sort((a,b)=>b.rating-a.rating||b.nratings-a.nratings).slice(0,18);
    shelf('Top rated',topRated,'Highest rated games with at least 100 ratings');
  }
  let list=tab==='Favourites'?hydrate([...hearts].reverse()):tab==='Recent'?hydrate(recent):
    tab==='Downloaded'?hydrate([...downloads.values()].sort((a,b)=>b.time-a.time).map(c=>c.id)):games;
  if(query){
    const words=query.split(/\s+/);
    if(id!==null&&index.has(id))list=list.filter(g=>g.id===id);
    else if(query.startsWith('@'))list=list.filter(g=>g.dev.trim().toLowerCase()===query.slice(1));
    else list=list.filter(g=>words.every(w=>g.key.includes(w)));
  }
  if(genre||year||type)list=list.filter(g=>(!genre||genre===g.category)&&(!year||g.date.startsWith(year))&&(!type||type===fileType(g)));
  if(sort==='random')shuffleOrder??=new Map(shuffled(games).map((g,i)=>[g.id,i]));
  if(sort!=='downloads'||sortSet) {
    const by={downloads:(a,b)=>b.downloads-a.downloads,rating:(a,b)=>b.rating-a.rating||b.nratings-a.nratings,
      title:(a,b)=>a.title.localeCompare(b.title),date:(a,b)=>b.date.localeCompare(a.date),early:(a,b)=>a.date.localeCompare(b.date),random:(a,b)=>shuffleOrder.get(a.id)-shuffleOrder.get(b.id)};
    list=list.slice().sort(by[sort]);
  }
  const n=Math.ceil(list.length/size);page=Math.min(Math.max(0,n-1),page);
  $('sectionTitle').textContent=query?'Search results':tab==='Explore'?'All games':tab;
  $('total').textContent=list.length.toLocaleString('en-US');
  grid.replaceChildren(...list.slice(page*size,(page+1)*size).map(tile));
  $('importShelf').hidden=site||tab!=='Downloaded'||!!archiveHost||!db;
  $('library').hidden=false;$('empty').hidden=!!list.length;
  $('empty').textContent=query||genre||year||type?'No matches. Try another title or clear your filters.':({
    Favourites:'Use the heart on a game to save it here.',Downloaded:'Play an archive game to cache its file here for offline use.',Recent:'Games you play will appear here.'
  })[tab]||'';
  $('page').textContent='Page '+(page+1)+' of '+n.toLocaleString('en-US');
  $('pager').hidden=n<=1;$('older').disabled=page===0;$('more').disabled=page+1>=n;
}
function selectTab(name) {
  tab=name;page=0;sortSet=false;
  document.querySelectorAll('[data-tab]').forEach(n=>n.classList.toggle('current',n.dataset.tab===tab));
  document.querySelectorAll('select').forEach(n=>n.selectedIndex=0);
  search.value='';render();window.scrollTo(0,0);
}
function base64(s){
  if(Uint8Array.fromBase64)return Uint8Array.fromBase64(s);
  const raw=atob(s), out=new Uint8Array(raw.length);
  for(let i=0;i<raw.length;i++)out[i]=raw.charCodeAt(i);
  return out;
}
function encode(bytes){
  if(bytes.toBase64)return bytes.toBase64();
  let s='';
  for(let i=0;i<bytes.length;i+=24576)s+=btoa(String.fromCharCode(...bytes.subarray(i,i+24576)));
  return s;
}
function convert(buffer,signal){
  workerURL??=URL.createObjectURL(new Blob([base64(workerData)],{type:'text/javascript'}));
  return new Promise((resolve,reject)=>{
    const worker=new Worker(workerURL);
    const timeout=setTimeout(()=>finish(null,'The game took too long to unpack.'),90000);
    function finish(data,err){
      clearTimeout(timeout);worker.terminate();signal.removeEventListener('abort',cancel);
      if(err)reject(Error(err));else resolve(data);
    }
    const cancel=()=>finish(null,'Cancelled');
    signal.addEventListener('abort',cancel,{once:true});
    worker.onmessage=e=>finish(e.data,e.data.error);
    worker.onerror=e=>finish(null,e.message||'Could not start the conversion worker.');
    worker.postMessage(buffer,[buffer]);
  });
}
function progress(text,error=false){
  $('progress').hidden=!text;
  $('progress').textContent=text;
  $('progress').classList.toggle('error',error);
}
function reportLink(g){
  const link=node('a','soft','Report issue');
  const params=new URLSearchParams({
    title:'Game #'+g.id+' — '+Array.from(display(g)).slice(0,100).join(''),
    body:['Archive game '+g.id,archive+'#game='+g.id,
      'https://samg-coder.github.io/PocketReplay/#play='+g.id,'',
      'What happened?','','Steps to reproduce','','Browser and device','','Please leave out personal information and game files.'].join('\n')
  });
  link.href='https://github.com/SamG-Coder/PocketReplay/issues/new?'+params;
  link.target='_blank';link.rel='noopener noreferrer';
  return link;
}
function original(g){
  const link=node('a','soft','Archive page');
  link.href=archive+'#game='+g.id;link.target='_blank';link.rel='noopener';
  return link;
}
function download(blob,name,label) {
  return button(label,'soft',()=>{
    const a=node('a');a.download=name;a.href=URL.createObjectURL(blob);a.click();
    setTimeout(()=>URL.revokeObjectURL(a.href),60000);
  },'down');
}
async function fetchGame(g,signal) {
  const cached=await store('files',g.id);
  if(signal.aborted)throw Error('Cancelled');
  if(cached){progress('Opening cached file…');return cached;}
  if(demo&&g.id===demo.entry.id)return cacheGame(g,new Blob([base64(demo.bytes)]));
  if(!g.path.startsWith('/download/yyg-sandbox-')||g.path.includes('..'+'/'))throw Error('This entry has no supported archive link.');
  const url='https://archive.org'+g.path.split('/').map(p=>encodeURIComponent(p)).join('/');
  const r=await fetch(url,{signal,credentials:'omit'});
  if(!r.ok)throw Error('Archive download failed (HTTP '+r.status+').');
  const reader=r.body.getReader(), parts=[];
  let n=0;
  while(true) {
    const {done,value}=await reader.read();
    if(done)break;
    n+=value.length;
    if(n>LIMIT){await reader.cancel();throw Error('This file exceeds the 128 MiB limit.');}
    parts.push(value);
    progress('Downloading from the archive…  '+shortBytes(n));
  }
  const blob=new Blob(parts);
  if(!n || (await blob.slice(0,48).text()).trim().startsWith('<'))throw Error('The archive did not return a game file.');
  return cacheGame(g,blob);
}
async function cacheGame(g,blob){
  if(db){
    try{await store('files',g.id,blob);updateCard(g,{time:Date.now(),size:blob.size});}
    catch{say('Storage is full. Playing without a local copy.');}
  }
  return blob;
}
function roomImage(pixels){
  if(!pixels.length)return;
  const c=node('canvas');c.width=320;c.height=200;
  c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(pixels.buffer,pixels.byteOffset,pixels.byteLength),320,200),0,0);
  return c.toDataURL('image/webp',.9);
}
// Opt-in reuse of the test downloads. Do not associate a filename alone with an archive ID.
const verified=@@VERIFIED@@;
let importing;
$('useCache').onclick=()=>importing?importing.abort():$('cachePick').click();
$('cachePick').onchange=async e=>{
  const files=[...e.target.files];e.target.value='';
  if(importing||!files.length)return;
  importing=new AbortController();
  const signal=importing.signal;
  let added=0;
  $('useCache').textContent='Stop import';
  try{
    for(const [i,file] of files.entries()){
      if(signal.aborted)break;
      const id=Number(file.name.match(/^(\d+)\.bin$/i)?.[1]),g=index.get(id);
      if(!g||!verified[id]||downloads.has(id)||file.size>LIMIT)continue;
      $('cacheStatus').textContent=(i+1)+' / '+files.length+'   ·   '+display(g);
      try{
        const data=await file.arrayBuffer();
        const digest=new Uint8Array(await crypto.subtle.digest('SHA-256',data));
        if(signal.aborted||!digest.every((x,i)=>x===parseInt(verified[id].slice(i*2,i*2+2),16)))continue;
        const {report,pixels}=await convert(data,signal);
        if(signal.aborted||downloads.has(id))continue;
        await store('files',id,new Blob([file]));
        updateCard(g,{time:Date.now(),size:file.size,pic:roomImage(pixels),version:report.version});
        added++;
      }catch(error){
        if(error.name==='QuotaExceededError')break;
      }
    }
  }finally{
    $('cacheStatus').textContent=added+' added · '+(files.length-added)+' skipped or already cached';
    $('useCache').textContent='Import tested games';importing=null;
    if(!panel.open)render();
  }
};
function inventory(report) {
  const r=report.resources;
  $('resources').hidden=false;
  const info=node('p','',report.rooms.length+' rooms · '+r.Sprites.length+' sprites · '+r.Objects.length+' objects · '+report.events+' events · '+r.Sounds.length+' sounds');
  const inv=$('inventory');inv.replaceChildren(info);
  for(const [label,items] of Object.entries({Rooms:report.rooms.map(a=>a.name+' ('+a.width+' × '+a.height+')'),...r})){
    if(!items.length)continue;
    const p=node('p');p.append(node('b','',label+'  '),items.join(', '));inv.append(p);
  }
}
function revoke() {
  if(!current)return;
  current.release?.();
  current.abort.abort();
  $('stage').replaceChildren();

  current=null;
}
function drawCover(g){
  const canvas=node('canvas');
  illustrate(canvas,g,true);
  $('stage').hidden=false;$('stage').replaceChildren(canvas);
  if(downloads.get(g.id)?.pic) {
    const img=node('img');img.src=downloads.get(g.id).pic;img.style.objectFit='contain';
    $('stage').replaceChildren(img);
  }
}
function clearPanel() {
  revoke();
  panel.classList.remove('vertical');
  for(const id of ['deck','gesture','feedBar'])$(id).hidden=true;
  panel.classList.remove('playing');
  $('stage').hidden=true;$('stage').replaceChildren();
  $('resources').hidden=true;$('resources').open=false;
  $('desc').hidden=false;$('desc').textContent='';$('meta').textContent='';
  $('actions').replaceChildren();progress('');
  if(!panel.open)panel.showModal();
  panel.scrollTop=0;
}
function openGame(g,play=false,file=null,feed=false){
  clearPanel();
  current={g,abort:new AbortController(),feed};
  prepareMode(g,feed);
  $('title').textContent=display(g);
  drawCover(g);
  const actions=$('actions');
  $('desc').textContent=textOnly(g.desc);
  if(g.id){
    const steps=replaySteps[g.id];
    if(steps) $('desc').prepend(node('strong','','Browser playtest'),'\n'+steps+'.\n\n');
    else if(checks[g.id]==='blocked') $('desc').prepend(node('strong','','Exited or stalled during a longer startup check.'),'\n\n');
    else if(checks[g.id]==='converted') $('desc').prepend(node('strong','','Recovered, but the game failed to start.'),'\n\n');
    else if(checks[g.id]==='downloaded') $('desc').prepend(node('strong','','No supported Game Maker project found in this file.'),'\n\n');
    const card=downloads.get(g.id);
    $('meta').textContent=[g.dev.trim(),g.category,g.date,fileType(g),g.downloads.toLocaleString('en-US')+' downloads',g.nratings?'★ '+g.rating.toFixed(1):''].filter(Boolean).join('  ·  ');
    const like=button('','round',null,'heart');fav(like,g);
    actions.append(button(card?'Play cached game':site?'Download & play':'Play now','primary',()=>run(current),'play'),like,button('Play in feed','soft',()=>startFeed(g)),button('By '+g.dev.trim(),'soft',()=>{panel.close();findDev(g);}),original(g),reportLink(g));
    if(card){
      actions.append(button('Remove '+shortBytes(card.size),'soft',async()=>{
        await store('files',g.id,null);await store('cards',g.id,null);downloads.delete(g.id);panel.close();render();
      }));
      if(card.issue)progress(card.issue,true);
    }
  }
  if(play)run(current,file);
}
async function run(job,file){
  job.file=file;
  const {g,abort}=job, signal=abort.signal;
  const actions=$('actions');
  actions.replaceChildren(button('Cancel','soft',()=>panel.close()));
  $('desc').hidden=true;
  progress(file?'Reading file…':'Contacting archive…');
  let source;
  try{
    if(site&&!navigator.gpu)throw Error('WebGPU is unavailable. Open this site in a recent browser with hardware acceleration enabled.');
    source=file||await fetchGame(g,signal);
    if(source.size>LIMIT)throw Error('This file exceeds the 128 MiB limit.');
    if(signal.aborted)return;
    progress('Reading Game Maker resources…');
    const data=await source.arrayBuffer();
    if(signal.aborted)return;
    const {report,project,pixels}=await convert(data,signal);
    if(signal.aborted)return;
    const pic=roomImage(pixels);
    if(downloads.has(g.id))updateCard(g,{pic:pic||downloads.get(g.id).pic,version:report.version,issue:null});
    progress('Starting WebGPU…');
    template??=new TextDecoder().decode(base64(templateData));
    const title=encodeURIComponent(display(g)).replaceAll("'","%27");
    const html=new Blob([template.replace('@@NAME@@',title).replace('@@PROJECT@@',encode(project))],{type:'text/html'});

    const iframe=node('iframe');
    iframe.allow='fullscreen; autoplay; gamepad';
    iframe.title=display(g);
    iframe.name=job.feed?'play-feed':'explore';
    iframe.srcdoc=await html.text();
    if(signal.aborted)return;
    job.frame=iframe;
    panel.classList.add('playing');
    $('stage').replaceChildren(iframe);
    $('meta').textContent='Game Maker '+report.version+'   ·   '+shortBytes(source.size)+(downloads.has(g.id)?'   ·   Cached on device':'');
    const name=(g.id?display(g):file.name.replace(/\.[^.]+$/,'')).replace(/[<>:"/\\|?*]/g,'_');
    if(site)actions.replaceChildren();
    else actions.replaceChildren(download(html,name+'.html','WebGPU game'),download(new Blob([project]),name+'.'+report.ext,'Project .'+report.ext),
      download(new Blob([JSON.stringify(report,null,2)]),name+'.json','Report'));
    if(g.id){
      const like=button('','round',null,'heart');fav(like,g);
      actions.append(like,original(g),reportLink(g));
      if(!job.feed)actions.append(button('Play in feed','soft',()=>startFeed(g)));
    }
    if(!site)inventory(report);
    job.warning=[report.extensions?'External extensions may be unavailable.':'',report.midi?'MIDI needs a SoundFont.':''].filter(Boolean).join(' ');
  }catch(e){
    if(signal.aborted)return;
    const msg=e.message==='Failed to fetch'?'Could not reach the archive. Check your connection and try again.':e.message;
    progress(msg,true);
    if(source&&downloads.has(g.id))updateCard(g,{issue:msg});
    actions.replaceChildren(button('Try again','soft',()=>openGame(g,true,file)));
    if(!site)actions.append(button('Open file','soft',()=>$('pick').click()));
    if(g.id)actions.append(original(g),reportLink(g));
  }
}
window.addEventListener('message',e=>{
  const job=current;
  if(!job?.frame||e.source!==job.frame.contentWindow)return;
  const {g}=job;
  if(e.data?.wheel&&job.feed){feedWheel(e.data.wheel);return;}
  if(e.data?.ready){
    progress(job.warning);
    showKeys(job,e.data.controls);
    if(g.id){
      recent=[g.id,...recent.filter(id=>id!==g.id)].slice(0,60);
      saveList('recent',recent);
      if(downloads.has(g.id))updateCard(g,{ready:true,issue:null});
    }
  }else if(e.data?.restart){openGame(g,true,job.file,job.feed);
  }else if(Math.abs(e.data?.swipe)===1&&job.feed){advance(e.data.swipe);
  }else if(e.data?.problem){
    progress(e.data.problem,true);
    if(downloads.has(g.id))updateCard(g,{issue:e.data.problem});
  }else if(e.data?.frame?.startsWith('data:image/')&&downloads.has(g.id))updateCard(g,{pic:e.data.frame});
});
function openFile(file){
  if(file)openGame({id:0,title:file.name.replace(/\.[^.]+$/,'').replaceAll('_',' '),desc:'',dev:'',path:file.name},true,file);
}
$('home').onclick=()=>selectTab('Explore');
for(const el of document.querySelectorAll('[data-tab]'))el.onclick=()=>selectTab(el.dataset.tab);

$('older').onclick=()=>{page--;render();$('library').scrollIntoView();};
$('more').onclick=()=>{page++;render();$('library').scrollIntoView();};
$('import').onclick=()=>$('pick').click();
$('pick').onchange=e=>{openFile(e.target.files[0]);e.target.value='';};
$('close').onclick=()=>panel.close();
panel.onclose=()=>{revoke();if(archiveHost)exitArchive();else render();};
panel.onclick=e=>{if(e.target===panel)panel.close();};
document.ondragover=e=>{e.preventDefault();if(!panel.open)$('drop').hidden=false;};
document.ondragleave=e=>{if(!e.relatedTarget)$('drop').hidden=true;};
document.ondrop=e=>{e.preventDefault();$('drop').hidden=true;openFile(e.dataTransfer.files[0]);};
let debounce;
search.oninput=()=>{page=0;clearTimeout(debounce);debounce=setTimeout(render,130);};
search.onkeydown=e=>{if(e.key==='Enter'){clearTimeout(debounce);render();grid.querySelector('.art')?.focus();}};
for(const el of document.querySelectorAll('select'))el.onchange=()=>{page=0;if(el.id==='sort'){sortSet=true;shuffleOrder=null;}render();};
$('help').onclick=()=>{
  clearPanel();$('title').textContent='About Pocket Replay';
  $('desc').textContent='Pocket Replay is an independent browser player for games from the YoYo Games Archive. Select a tile to download and play, or its title for details. Search by name, creator, tag, ID or archive link. Press / to search and use arrow keys to move between tiles.\n\nStandard Game Maker 4.20, 5.0, 5.3, 6, 7, 8.0 and 8.1 executables, Game Maker 7 and 8 projects and ZIPs containing them are supported in part. Older runners, extensions, online games and external resources can fail. The file limit is 128 MiB.\n\nThe illustrated covers use the title and description. Downloaded games get a preview from room data or a rendered frame when available. Game files stay in browser storage until removed or evicted. Use Downloaded and select a title to remove a file. In Play feed, swipe up for a random game from the entire archive, or down to go back. Offline, the feed uses downloaded games. If a game fails, swipe again or choose Report issue to open a GitHub draft. Keys are detected from events and common GML calls. Use Keys to change the layout for a game. The sliders icon opens Room & view. Expand can show more of a tall room on a single camera. Some games need earlier rooms to set up the level.\n\nConversion uses OpenGMK and Instance. The Windows program is never launched. Only open games you trust. Games belong to their creators.';
  if(site){
    for(const [label,url] of [['GitHub','https://github.com/SamG-Coder/PocketReplay'],['Licences','notices.txt'],['Source','source.zip']]){
      const a=node('a','soft',label);a.href=url;a.target='_blank';a.rel='noopener';$('actions').append(a);
    }
  }
  for(const [label,url] of [['YoYo Games Archive',archive],['OpenGMK','https://github.com/OpenGMK/OpenGMK'],['Instance','https://github.com/groverburger/instance']]){
    const a=node('a','soft',label);a.href=url;a.target='_blank';a.rel='noopener';$('actions').append(a);
  }
};
document.addEventListener('keydown',e=>{
  if(panel.open||e.ctrlKey||e.altKey||e.metaKey||e.target.matches('input,select'))return;
  if(e.key==='/'){e.preventDefault();search.focus();return;}
  if(!e.key.startsWith('Arrow'))return;
  const active=document.activeElement;
  const visible=[...document.querySelectorAll('.art')].filter(n=>n.offsetWidth);
  if(!visible.includes(active)){visible[0]?.focus();return;}
  const p=active.getBoundingClientRect(),dx=Number(e.key==='ArrowRight')-Number(e.key==='ArrowLeft'),dy=Number(e.key==='ArrowDown')-Number(e.key==='ArrowUp');
  const choices=visible.map(el=>{
    const q=el.getBoundingClientRect(),x=q.x-p.x,y=q.y-p.y;
    return [el,dx*x+dy*y,Math.abs(dy*x+dx*y)];
  }).filter(([,d,s])=>d>10&&(dy||s<40)).sort((a,b)=>a[1]+a[2]*2-b[1]-b[2]*2);
  if(choices.length){e.preventDefault();choices[0][0].focus();}
});
function deepLink(){
  if(archiveHost){
    const match=index.get(Number(archiveHost[1]));
    if(match)startFeed(match);
    return;
  }
  if(location.hash==='#feed'){startFeed();return;}
  if(location.hash.startsWith('#feed=')){
    const match=index.get(Number(location.hash.slice(6)));
    if(match)startFeed(match);
    return;
  }
  const id=searchId(location.hash),g=index.get(id);
  if(g)openGame(g,location.hash.startsWith('#play='));
}
async function load(){
  if(site){
    $('import').hidden=true;
    $('credits').hidden=false;
    document.ondragover=document.ondragleave=document.ondrop=null;
    if('serviceWorker' in navigator && /^https?:$/.test(location.protocol))
      navigator.serviceWorker.register('./sw.js').catch(()=>say('Offline page caching is unavailable.'));
  }
  if(archiveHost){
    $('import').hidden=true;
    $('help').innerHTML=icon('cross');setLabel($('help'),'Return to archive');
    $('help').onclick=exitArchive;
    document.ondragover=document.ondragleave=document.ondrop=null;
  }
  if(navigator.gpu)$('gpu').textContent='WebGPU  ·  Rust / WASM';
  try {db=await openDb();downloads=new Map((await store('cards',null)).map(c=>[c.id,c]));}
  catch{say('Browser storage unavailable. Games will open without caching.');}
  if(demo&&!location.hash){
    const g=demo.entry;
    g.key=(g.title+' '+g.dev+' '+g.tags+' '+g.id).toLowerCase();
    games=[g];index.set(g.id,g);
    startFeed(g);
  }
  try{
    let data=await store('catalogue','data');
    if(!data){
      const r=await fetch(archive+'games.json',{credentials:'omit'});
      if(!r.ok)throw Error('HTTP '+r.status);
      data=await r.blob();
      if(db) store('catalogue','data',data).catch(()=>{});
    }
    games=JSON.parse(await data.text());
    for(const g of games){
      g.key=(g.title+' '+g.dev+' '+g.tags+' '+g.id).toLowerCase();
      index.set(g.id,g);
    }
    games.sort((a,b)=>b.downloads-a.downloads);
    if(current?.feed&&demo){
      $('skip').disabled=false;
      refill();bag=bag.filter(item=>item.id!==current.g.id);
    }
    for(const cat of [...new Set(games.map(g=>g.category))].sort())$('genre').add(new Option(cat,cat));
    for(const yr of [...new Set(games.map(g=>g.date.slice(0,4)))].sort().reverse())$('year').add(new Option(yr,yr));
    $('notice').hidden=true;render();deepLink();window.addEventListener('hashchange',deepLink);
  }catch(e){if(games.length)render();$('notice').textContent='Could not load the archive ('+e.message+'). '+(site?'Check your connection. ':'You can still open a local file. ');$('notice').append(button('Retry','soft',()=>location.reload()));}
}
load();
