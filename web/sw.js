// The page contains both WASM modules. Games and catalogue entries have
// their own IndexedDB lifecycle. Never intercept requests to the archive.
const root = new URL(self.registration.scope);
const entry = new URL('index.html',root).href;
const prefix = 'pocket-replay:'+root.pathname+':';
const version = prefix+'@@VERSION@@';
self.addEventListener('install',event=>event.waitUntil((async()=>{
  const cache=await caches.open(version);
  await cache.add(new Request(entry,{cache:'reload'}));
  await self.skipWaiting();
})()));
self.addEventListener('activate',event=>event.waitUntil((async()=>{
  for(const key of await caches.keys())
    if(key.startsWith(prefix)&&key!==version)await caches.delete(key);
  await self.clients.claim();
})()));
self.addEventListener('fetch',event=>{
  const req=event.request;
  const url=new URL(req.url);
  url.hash=url.search='';
  if(req.mode!=='navigate'||req.method!=='GET'||![root.href,entry].includes(url.href))return;
  event.respondWith((async()=>{
    const cache=await caches.open(version);
    return (await cache.match(entry))||fetch(req);
  })());
});
