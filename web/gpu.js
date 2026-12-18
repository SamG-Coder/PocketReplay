// WebGPU receives real geometry in painter order. Vertex data is a borrowed
// view into WASM memory and must be queued before submit() returns.
const gmGPU = (() => {
  const textures = new Map(), pipelines = new Map();
  const counts = {frames:0, draws:0, vertices:0, uploads:0};
  let device, canvas, context, format, buffer, shader, layout, samplers, depth;

  const source = `
    struct Varying {
      @builtin(position) position: vec4f,
      @location(0) uv: vec2f,
      @location(1) tint: vec4f,
      @location(2) fog: vec4f,
      @location(3) @interpolate(flat) threshold: f32,
    }
    @vertex fn vs(@location(0) pos: vec4f, @location(1) uv: vec2f,
                  @location(2) tint: vec4f, @location(3) fog: vec4f,
                  @location(4) threshold: f32) -> Varying {
      return Varying(pos, uv, tint, fog, threshold);
    }
    @group(0) @binding(0) var pixels: texture_2d<f32>;
    @group(0) @binding(1) var filtering: sampler;
    @fragment fn fs(v: Varying) -> @location(0) vec4f {
      let c = textureSample(pixels, filtering, v.uv) * v.tint;
      if (c.a <= v.threshold) {discard;}
      return vec4f(mix(c.rgb,v.fog.rgb,clamp(v.fog.a,0.,1.)),c.a);
    }
  `;

  async function init(target) {
    canvas = target;
    const adapter = await navigator.gpu?.requestAdapter();
    if (!adapter) throw Error('WebGPU is unavailable. Try a recent Edge or Chrome with hardware acceleration enabled on localhost or HTTPS.');
    device = await adapter.requestDevice();
    device.addEventListener('uncapturederror', e => gmUI.failure(e.error.message));
    device.lost.then(info => gmUI.failure('Graphics device lost. Reload to retry. ' + info.message));
    context = canvas.getContext('webgpu');
    if (!context) throw Error('This browser cannot display a WebGPU canvas.');
    format = navigator.gpu.getPreferredCanvasFormat();
    context.configure({device, format, alphaMode:'opaque'});
    shader = device.createShaderModule({code:source});
    layout = device.createBindGroupLayout({entries:[
      {binding:0, visibility:GPUShaderStage.FRAGMENT, texture:{}},
      {binding:1, visibility:GPUShaderStage.FRAGMENT, sampler:{}}
    ]});
    samplers = [0,1,2,3].map(flags => {
      const address = flags & 2 ? 'repeat' : 'clamp-to-edge';
      const filter = flags & 1 ? 'linear' : 'nearest';
      return device.createSampler({addressModeU:address, addressModeV:address, minFilter:filter, magFilter:filter});
    });
    upload(0,1,1,new Uint8Array([255,255,255,255]));
  }

  function upload(id,w,h,bytes) {
    if (w>device.limits.maxTextureDimension2D || h>device.limits.maxTextureDimension2D)
      throw Error('Texture exceeds the WebGPU device limit.');
    const size = [w,h,1];
    const tex = device.createTexture({size,format:'rgba8unorm',usage:GPUTextureUsage.TEXTURE_BINDING | GPUTextureUsage.COPY_DST});
    device.queue.writeTexture({texture:tex}, bytes, {bytesPerRow:4*w}, size);
    textures.set(id, {tex, view:tex.createView(), groups:[]});
    counts.uploads++;
  }

  function release(id) {
    textures.get(id)?.tex.destroy();
    textures.delete(id);
  }

  function pipeline(id) {
    if (pipelines.has(id)) return pipelines.get(id);
    const factors = [null,'zero','one','src','one-minus-src','src-alpha','one-minus-src-alpha',
                     'dst-alpha','one-minus-dst-alpha','dst','one-minus-dst','src-alpha-saturated'];
    const component = {srcFactor:factors[id&255] || 'one', dstFactor:factors[(id>>8)&255] || 'zero'};
    const pipe = device.createRenderPipeline({
      layout:device.createPipelineLayout({bindGroupLayouts:[layout]}),
      vertex:{module:shader, entryPoint:'vs', buffers:[{arrayStride:60, attributes:[
        {shaderLocation:0,offset:0,format:'float32x4'},
        {shaderLocation:1,offset:16,format:'float32x2'},
        {shaderLocation:2,offset:24,format:'float32x4'},
        {shaderLocation:3,offset:40,format:'float32x4'},
        {shaderLocation:4,offset:56,format:'float32'}
      ]}]},
      fragment:{module:shader,entryPoint:'fs',targets:[{format,writeMask:(id>>19)&15,blend:{color:component,alpha:component}}]},
      depthStencil:{format:'depth32float',depthCompare:id&65536?'less-equal':'always',depthWriteEnabled:!!(id&131072)},
      primitive:{topology:'triangle-list',frontFace:'cw',cullMode:id&262144?'back':'none'}
    });
    pipelines.set(id,pipe);
    return pipe;
  }

  function submit(w,h,clear,vertices,batches) {
    if (canvas.width!==w || canvas.height!==h) {
      canvas.width=w;
      canvas.height=h;
      canvas.style.setProperty('--ratio',w/h);
    }
    if (!buffer || buffer.size < vertices.byteLength) {
      buffer?.destroy();
      buffer=device.createBuffer({size:Math.max(65536,vertices.byteLength*2),
        usage:GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST});
    }
    if (vertices.length) device.queue.writeBuffer(buffer,0,vertices);
    if(!depth || depth.width!==w || depth.height!==h){
      depth?.destroy();
      depth=device.createTexture({size:[w,h],format:'depth32float',usage:GPUTextureUsage.RENDER_ATTACHMENT});
    }
    const encoder=device.createCommandEncoder();
    const pass=encoder.beginRenderPass({
      depthStencilAttachment:{view:depth.createView(),depthLoadOp:'clear',depthClearValue:1,depthStoreOp:'discard'},
      colorAttachments:[{
      view:context.getCurrentTexture().createView(), loadOp:'clear', storeOp:'store',
      clearValue:Array.from(clear, n => n/255)
    }]});
    pass.setVertexBuffer(0,buffer);
    let previous=-1;
    for(let i=0;i<batches.length;i+=9) {
      const img=textures.get(batches[i]), mode=batches[i+1], blend=batches[i+2];
      if (blend !== previous) {
        pass.setPipeline(pipeline(blend));
        previous=blend;
      }
      img.groups[mode] ??= device.createBindGroup({layout,entries:[
        {binding:0, resource:img.view}, {binding:1,resource:samplers[mode]}
      ]});
      pass.setBindGroup(0,img.groups[mode]);
      pass.setScissorRect(batches[i+3],batches[i+4],batches[i+5],batches[i+6]);
      pass.draw(batches[i+8],1,batches[i+7]);
    }
    pass.end();
    device.queue.submit([encoder.finish()]);
    counts.frames++;
    if (window.parent!==window && [2,16,65].includes(counts.frames)) {
      const snapshot=document.createElement('canvas');
      snapshot.width=320; snapshot.height=200;
      const c=snapshot.getContext('2d');
      c.drawImage(canvas,0,0,320,200);
      const values=new Uint32Array(c.getImageData(0,0,320,200).data.buffer);
      if(values.filter(p=>p!==values[0]).length>1300) {
        window.parent.postMessage({frame:snapshot.toDataURL('image/webp',.86)},'*');
      }
    }
    counts.draws=batches.length/9;
    counts.vertices=vertices.length/15;
  }
  return {init, upload, release, submit, counts};
})();
