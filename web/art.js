// Deterministic cover art for entries with no screenshot in the catalogue.
// The text and description set both the palette and the composition.
const covers=new Map();
function illustrate(canvas,g) {
  const c=canvas.getContext('2d'), n=canvas.width=canvas.height=380;
  if(covers.has(g.id)){
    c.drawImage(covers.get(g.id),0,0);return;
  }
  let state=0x811c9dc5;
  for(const s of g.title+' '+g.desc)state=Math.imul(state^s.charCodeAt(0),16777619);
  const random=()=>((state=Math.imul(1664525,state)+1013904223>>>0)/4294967296);
  const hue=Math.floor(random()*360), alt=hue+(random()<.5?40:-45), style=Math.floor(random()*6);
  const tone=(h,s,l,a=1)=>'hsla('+h+','+s+'%,'+l+'%,'+a+')';
  const warm=style===4;
  const bg=c.createLinearGradient(40,0,300,n);
  bg.addColorStop(0,tone(hue,51,warm?71:31));
  bg.addColorStop(.5,tone(alt,66,warm?60:19));
  bg.addColorStop(1,tone(hue,70,warm?44:6));
  c.fillStyle=bg;c.fillRect(0,0,n,n);
  function glow(x,y,r,h,a){
    const k=c.createRadialGradient(x,y,0,x,y,r);
    k.addColorStop(0,tone(h,100,78,a));k.addColorStop(.5,tone(h,100,52,a*.45));k.addColorStop(1,tone(h,90,38,0));
    c.fillStyle=k;c.fillRect(0,0,n,n);
  }
  glow(random()*n,random()*n,340,hue,.95);glow(random()*n,random()*n,290,alt+15,.7);
  c.save();c.translate(190,180);c.rotate(random()*2-1);
  for(let i=0;i<36;i++) {
    const h=alt+i*1.4;
    c.strokeStyle=tone(h,95,85,.12+random()*.25);
    c.fillStyle=tone(h,93,random()>.4?75:9,.08+random()*.15);
    c.beginPath();
    if(style===0||style===4) {
      c.ellipse(-100+i*5,5+i*2,245-i*3,158-i*2,i*.021,0,7);c.stroke();
    } else if(style===1){
      c.rotate(.18);c.fillRect(50,-12,260,random()*55+10);
    } else if(style===2){
      c.moveTo(-340,130);c.lineTo(50+i*8,-400);c.lineTo(-60+i*8,350);c.fill();
    } else if(style===3) {
      c.arc(55,-38,40+i*6,.3+i*.07,4+i*.093);c.lineWidth=i%4===0?7:2;c.stroke();
    } else {
      c.moveTo(-300,6*i-200);c.bezierCurveTo(50,310-i*4,50,-310+i*4,300,5*i);c.stroke();
    }
  }
  c.restore();
  const shade=c.createLinearGradient(0,0,0,n);
  shade.addColorStop(0,'#0000');shade.addColorStop(.58,'#0003');shade.addColorStop(1,'#040506b0');
  c.fillStyle=shade;c.fillRect(0,0,n,n);
  const pixels=c.getImageData(0,0,n,n);
  for(let i=0;i<pixels.data.length;i+=4){
    const noise=(random()-.5)*18;
    for(let j=i;j<i+3;j++)pixels.data[j]+=noise;
  }
  c.putImageData(pixels,0,0);
  const name=display(g).toUpperCase();
  c.textAlign='center';c.textBaseline='middle';c.fillStyle='white';
  c.shadowColor='#0009';c.shadowBlur=13;
  let lines=[],font;
  for(let sz=66;sz>=23;sz-=2) {
    font=sz;
    c.font=(style===3?'bold '+sz+'px Georgia':(style%2?'italic ':'')+'900 '+sz+'px "Segoe UI",Arial');
    let line='';lines=[];
    for(const word of name.split(/\s+/)) {
      if(line&&c.measureText(line+' '+word).width>322){lines.push(line);line='';}
      line+=(line?' ':'')+word;
    }
    if(line)lines.push(line);
    if(lines.length*sz<=190&&lines.every(v=>c.measureText(v).width<338))break;
  }
  for(let i=0;i<lines.length;i++)c.fillText(lines[i],190,181+(i-(lines.length-1)/2)*font*1.03,338);
  if(g.id){
    if(covers.size>=100)covers.delete(covers.keys().next().value);
    const copy=document.createElement('canvas');
    copy.width=copy.height=n;
    copy.getContext('2d').drawImage(canvas,0,0);
    covers.set(g.id,copy);
  }
}
