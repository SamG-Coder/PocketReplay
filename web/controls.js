const keyData = {
  8:['Backspace','Bksp'],9:['Tab','Tab'],13:['Enter','Enter'],16:['ShiftLeft','Shift'],17:['ControlLeft','Ctrl'],18:['AltLeft','Alt'],
  27:['Escape','Esc'],32:['Space','Space'],33:['PageUp','PgUp'],34:['PageDown','PgDn'],35:['End','End'],36:['Home','Home'],
  37:['ArrowLeft','←'],38:['ArrowUp','↑'],39:['ArrowRight','→'],40:['ArrowDown','↓'],45:['Insert','Ins'],46:['Delete','Del']
};
for(let i=48;i<=57;i++)keyData[i]=['Digit'+(i-48),String(i-48)];
for(let i=65;i<=90;i++)keyData[i]=['Key'+String.fromCharCode(i),String.fromCharCode(i)];
for(let i=96;i<=105;i++)keyData[i]=['Numpad'+(i-96),'N'+(i-96)];
for(let i=112;i<=123;i++)keyData[i]=['F'+(i-111),'F'+(i-111)];

// A shared touch layout for the explorer and single-game HTML exports.
function mountControls(deck,id,detected,feed,send){
  const storageKey='yyg.controls.'+id;
  const found=detected.keys.filter(k=>keyData[k]);
  const defaults=found.length?found:[37,38,39,40,32,13];
  let selected=defaults.slice(),editing=false,expanded=feed||matchMedia('(pointer:coarse)').matches;
  try{
    const saved=JSON.parse(localStorage.getItem(storageKey));
    if(Array.isArray(saved)&&saved.length)selected=[...new Set(saved.filter(k=>keyData[k]))];
  }catch{}
  const create=(tag,cls,txt)=>{
    const el=document.createElement(tag);
    el.className=cls;
    if(txt)el.textContent=txt;
    return el;
  };
  function action(name,cls,fn){
    const b=create('button',cls,name);
    b.type='button';b.onclick=fn;return b;
  }
  const pressed=new Map(),buttons=new Map();
  // A diagonal or two fingers can own the same key. Release only the last owner.
  function update(pointer,keys=[]){
    const old=pressed.get(pointer)||[];
    if(keys.length)pressed.set(pointer,keys);else pressed.delete(pointer);
    for(const k of new Set([...old,...keys])){
      const down=[...pressed.values()].some(v=>v.includes(k));
      const b=buttons.get(k);
      if(!b||b.classList.contains('held')===down)continue;
      b.classList.toggle('held',down);
      const [input,label]=keyData[k];
      const text={8:'\b',9:'\t',13:'\r',32:' '}[k]||(k>=48&&k<=90?label.toLowerCase():'');
      send({input,text,down});
      if(down&&navigator.vibrate&&navigator.userActivation?.hasBeenActive)navigator.vibrate(6);
    }
  }
  function release(){for(const id of [...pressed.keys()])update(id);}
  const stop=()=>{release();window.removeEventListener('blur',release);};
  window.addEventListener('blur',release);
  function bind(el,resolve,slide=false){
    el.onpointerdown=e=>{
      if(e.button!==0)return;
      e.preventDefault();
      el.setPointerCapture(e.pointerId);
      update(e.pointerId,resolve(e));
    };
    if(slide)el.onpointermove=e=>{if(el.hasPointerCapture(e.pointerId))update(e.pointerId,resolve(e));};
    el.onlostpointercapture=el.onpointerup=el.onpointercancel=e=>update(e.pointerId);
    el.oncontextmenu=e=>e.preventDefault();
  }
  function key(k,cls=''){
    const [code,label]=keyData[k];
    const b=create('button','key key'+k+' '+cls+(label.length>2?' word':''),label);
    b.title=code;b.setAttribute('aria-label',code);
    b.onkeydown=e=>{if(['Space','Enter'].includes(e.code)){e.preventDefault();update(code,[k]);}};
    b.onkeyup=b.onblur=()=>update(code);
    buttons.set(k,b);
    if(!cls.startsWith('arm'))bind(b,()=>[k]);
    return b;
  }
  function dpad(codes){
    const el=create('div','pad');
    const arm=codes.map((k,i)=>{
      const part=selected.includes(k)?key(k,'arm side'+i):create('span','arm off side'+i);
      if(k>=37&&k<=40)part.classList.add('arrow');
      el.append(part);return part;
    });
    el.append(create('i','hub'));
    bind(el,e=>{
      const rect=el.getBoundingClientRect();
      const dx=(e.clientX-rect.left)/rect.width-.5,dy=(e.clientY-rect.top)/rect.height-.5;
      const keys=[];
      if(Math.abs(dx)>.08&&Math.abs(dx)>=Math.abs(dy)*.53)keys.push(codes[dx<0?0:2]);
      if(Math.abs(dy)>.08&&Math.abs(dy)>=Math.abs(dx)*.53)keys.push(codes[dy<0?1:3]);
      return keys.filter(k=>selected.includes(k));
    },true);
    return el;
  }
  function paint(){
    release();buttons.clear();deck.hidden=false;
    deck.replaceChildren();
    deck.classList.toggle('editing',editing);
    deck.classList.toggle('compact',!expanded);
    const configure=()=>{editing=!editing;expanded=true;paint();};
    if(!expanded||editing){
      const bar=create('div','keybar');
      bar.append(create('span','', (found.length?found.length+' keys detected':'Standard keys')+(detected.mouse?' + pointer':'')));
      bar.append(action(editing?'Done':'Show controls','map',editing?configure:()=>{expanded=true;paint();}));
      deck.append(bar);
      if(!editing)return;
      const options=create('div','options');
      for(const [n,[code,label]] of Object.entries(keyData)){
        const k=Number(n);
        const el=action(label,'',()=>{
          if(selected.includes(k)&&selected.length===1)return;
          selected=selected.includes(k)?selected.filter(v=>v!==k):[...selected,k];
          el.setAttribute('aria-pressed',String(selected.includes(k)));
          try{localStorage.setItem(storageKey,JSON.stringify(selected));}catch{}
        });
        el.title=code;
        el.setAttribute('aria-pressed',String(selected.includes(k)));
        if(found.includes(k))el.classList.add('detected');
        options.append(el);
      }
      const tools=create('div','keybar');
      tools.append(action('Restore detected keys','map',()=>{
        selected=defaults.slice();
        try{localStorage.removeItem(storageKey);}catch{}
        paint();
      }), action('Hide controls','map',()=>{editing=expanded=false;paint();}));
      deck.append(options,tools);
      return;
    }
    const groups=create('div','keyGroups'),tools=create('div','rockers');
    const extra=new Set(selected);
    const arrows=[37,38,39,40],letters=[65,87,68,83];
    const hasDir=codes=>codes.filter(k=>extra.has(k)).length>=2;
    const directions=[arrows,letters].find(hasDir);
    if(directions){
      groups.append(dpad(directions));
      directions.forEach(k=>extra.delete(k));
    }
    const secondPad=hasDir(letters)&&extra.has(87)&&extra.has(83);
    const side=[80,27,13,9].find(k=>extra.has(k)&&extra.size>1);
    if(side)extra.delete(side);
    const order=[32,90,88,16,17,13,67,86,...extra];
    let main=secondPad?letters:[...new Set(order.filter(k=>extra.has(k)))].slice(0,4);
    const face=create('div','face n'+main.length);
    main.forEach((k,i)=>{
      if(!extra.delete(k))return;
      const pos=secondPad?i:([[],[2],[0,2],[0,2,1],[0,2,1,3]][main.length])[i];
      face.append(key(k,'disc side'+pos));
    });
    if(main.length)groups.append(face);
    if(side)tools.append(key(side,'rocker'));
    const change=action('Keys','rocker',configure);
    change.setAttribute('aria-label','Edit keys');
    change.title='Edit keys · '+found.length+' detected';
    tools.append(change);
    deck.append(groups,tools);
    if(extra.size){
      const rest=create('div','buttons');
      for(const k of extra)rest.append(key(k));
      deck.append(rest);
    }
  }
  paint();
  return stop;
}
