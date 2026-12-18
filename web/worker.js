// A fresh worker for every file isolates parser traps and releases its memory.
self.onmessage=async ({data})=>{
  try {
    const raw=atob('@@WASM@@');
    const bytes=Uint8Array.from(raw,c=>c.charCodeAt(0));
    const stream=new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
    const module_or_path=await new Response(stream).arrayBuffer();
    await wasm_bindgen({module_or_path});
    const result=wasm_bindgen.convert(new Uint8Array(data));
    const report=JSON.parse(result.report()), project=result.take_project();
    const pixels=wasm_bindgen.thumbnail(project);
    result.free();
    self.postMessage({report,project,pixels},[project.buffer,pixels.buffer]);
  } catch(e) {
    self.postMessage({error:e instanceof WebAssembly.RuntimeError?
      'The Game Maker reader stopped on this file. It may use an unsupported runner or be damaged.':String(e)});
  }
};
