let engine;
self.onmessage=async({data})=>{
  let fatal=data.type==='init';
  try {
    if(data.type==='init') {
      const response=await fetch(new URL('pkg/lifeline.wasm',self.location.href));
      if(!response.ok)throw Error('Rust engine download failed');
      engine=(await WebAssembly.instantiate(await response.arrayBuffer(),{})).instance.exports;
      self.postMessage({type:'ready'});return;
    }
    if(data.type!=='evaluate'||!engine)throw Error('Rust engine is not ready');
    const bytes=new TextEncoder().encode(data.input);
    if(bytes.length>65536)throw Error('Use at most 64 KiB of aggregate example rows');
    fatal=true;
    const pointer=engine.input_buffer(bytes.length);
    if(!pointer)throw Error('Input allocation failed');
    new Uint8Array(engine.memory.buffer,pointer,bytes.length).set(bytes);
    const output=engine.evaluate();
    const raw=new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array(engine.memory.buffer,output,engine.output_length()));
    const result=JSON.parse(raw);
    self.postMessage({type:'result',id:data.id,...result,raw});
  } catch(error) { self.postMessage({type:'error',id:data.id,error:error.message,fatal}); }
};
