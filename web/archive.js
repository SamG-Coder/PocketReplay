// Optional, isolated content script. Only attach to the Archive's game dialog.
(() => {
  const download=document.getElementById('modal-dl');
  const permalink=document.getElementById('modal-permalink');
  if(!download||!permalink||document.getElementById('pocket-replay-launch'))return;
  const button=document.createElement('button');
  button.id='pocket-replay-launch';
  button.type='button';
  button.textContent='Play in Pocket Replay';
  button.style.cssText='display:inline-flex;align-items:center;justify-content:center;min-height:40px;margin:8px 0 0;padding:0 19px;border-radius:24px;border:0;background:linear-gradient(145deg,#c92e58,#94113a);box-shadow:inset 0 1px #ffffff66,0 2px #570b23;color:white;font:600 14px system-ui;cursor:pointer';
  download.after(button);
  button.onclick=async e=>{
    if(!e.isTrusted||button.disabled)return;
    const id=permalink.pathname.match(/^\/game\/(\d+)\/?$/)?.[1];
    if(!id)return;
    button.disabled=true;
    try{
      const response=await fetch(chrome.runtime.getURL('player.html'));
      if(!response.ok)throw Error('Player missing');
      const modal=document.createElement('dialog');
      modal.style.cssText='position:fixed;inset:0;width:100vw;height:100dvh;max-width:none;max-height:none;overflow:hidden;background:#1a1a1d;border:0;margin:0;padding:0';
      const frame=document.createElement('iframe');
      frame.title='Pocket Replay';
      frame.name='pocket-archive-'+id;
      frame.allow='fullscreen; autoplay';
      frame.style.cssText='border:0;width:100%;height:100%;display:block';
      frame.srcdoc=await response.text();
      modal.append(frame);
      document.body.append(modal);
      const close=event=>{
        if(event.source===frame.contentWindow&&event.data?.closePocketReplay===true)modal.close();
      };
      addEventListener('message',close);
      modal.onclose=()=>{removeEventListener('message',close);modal.remove();button.focus();};
      modal.showModal();
      frame.focus();
    }catch{
      button.textContent='Could not open player · Retry';
    }finally{button.disabled=false;}
  };
})();
