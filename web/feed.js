let sequence=[],cursor=-1,bag=[],bagOnline;
function tested(){
  const list=games.filter(g=>checks[g.id]==='rendered'||(checks[g.id]!=='blocked'&&downloads.get(g.id)?.ready));
  return [index.get(129932),...list.filter(g=>g.id!==129932)].filter(Boolean);
}
function shuffled(list){
  const out=list.slice();
  for(let i=out.length-1;i>0;i--){
    const j=Math.floor(Math.random()*(i+1));
    [out[i],out[j]]=[out[j],out[i]];
  }
  return out;
}
function refill(){
  // Every online catalogue entry has the same chance, including games
  // that previously failed. Only offline sessions need the local files.
  bagOnline=navigator.onLine;
  bag=shuffled(bagOnline?games:games.filter(g=>downloads.has(g.id)));
  if(bag.length>1&&bag.at(-1).id===sequence.at(-1)?.id){
    const j=Math.floor(Math.random()*(bag.length-1));
    [bag[j],bag[bag.length-1]]=[bag[bag.length-1],bag[j]];
  }
}
function advance(delta) {
  if(!games.length)return say('Waiting for the archive…');
  if(delta<0&&cursor<1)return;
  if(delta>0&&cursor>=0&&games.length===1)return;
  if(cursor+delta===sequence.length) {
    if(!bag.length||bagOnline!==navigator.onLine)refill();
    if(!bag.length)return say('You’re offline. Download a game while online to play here.');
    sequence.push(bag.pop());
  }
  cursor+=delta;
  openGame(sequence[cursor],true,null,true);
}
function startFeed(g){
  bag=[];sequence=[];cursor=-1;
  if(g){sequence.push(g);refill();bag=bag.filter(item=>item.id!==g.id);}
  advance(1);
}
$('feed').onclick=()=>startFeed();
$('skip').onclick=()=>{advance(1);};
$('history').onclick=()=>advance(-1);
function prepareMode(g,feed){
  $('deck').replaceChildren();
  if(!feed)return;
  panel.classList.add('vertical');
  $('feedBar').hidden=$('gesture').hidden=false;
  $('history').disabled=cursor<=0;
  $('skip').disabled=games.length===1;
  $('now').textContent=display(g);
  $('byline').textContent=g.dev.trim();
  fav($('saveGame'),g);
  $('feedReport').href=reportLink(g).href;
  if(!matchMedia('(prefers-reduced-motion: reduce)').matches)
    $('glass').animate([{opacity:.18,transform:'translateY(12px)'},{opacity:1,transform:'none'}],{duration:210});
}
function showKeys(job,detected){
  job.release=mountControls($('deck'),job.g.id||job.g.title,detected,job.feed,
    event=>job.frame.contentWindow?.postMessage(event,'*'));
}
let contact;
panel.addEventListener('pointerdown',e=>{
  if(!current?.feed||e.target.closest('button,.options,.buttons,.pad,details,a,iframe'))return;
  contact={x:e.clientX,y:e.clientY,id:e.pointerId};
  panel.setPointerCapture(e.pointerId);
});
panel.addEventListener('pointerup',e=>{
  if(contact?.id!==e.pointerId||!current?.feed)return;
  const dy=e.clientY-contact.y;
  if(Math.abs(dy)>Math.max(44,Math.abs(e.clientX-contact.x)*1.4))advance(dy<0?1:-1);
  contact=null;
});
let lastWheel=-Infinity;
function feedWheel(value){
  if(Math.abs(value)>=19&&performance.now()-lastWheel>800){
    lastWheel=performance.now();advance(value>0?1:-1);
  }
}
panel.addEventListener('wheel',e=>{
  if(!current?.feed||e.target.closest('#deck,details')||Math.abs(e.deltaY)<19)return;
  e.preventDefault();
  feedWheel(e.deltaY);
},{passive:false});
window.addEventListener('keydown',e=>{
  if(!current?.feed)return;
  if(e.key==='PageDown'||e.key==='PageUp'){e.preventDefault();advance(e.key==='PageDown'?1:-1);}
});
