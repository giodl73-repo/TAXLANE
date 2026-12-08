// Complete original Rust response strings, with separate bounded raw ABI checks.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
const [site,q,commit]=process.argv.slice(2);
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const manifest=JSON.parse(fs.readFileSync(path.join(site,'BUILD-MANIFEST.json')));
if(manifest.commit!==commit)throw Error('Expected source commit differs');
const name=manifest.runtime+'/pkg/lifeline.wasm';
const module=fs.readFileSync(path.join(site,name)),entry=manifest.files.find(f=>f.path===name);
if(!entry||entry.bytes!==module.length||entry.sha256!==sha(module))throw Error('Actual compiled module differs');
const controls=fs.readFileSync(path.join(q,'controls.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
const native=fs.readFileSync(path.join(q,'native.jsonl'),'utf8').trimEnd().split('\n');
if(controls.length!==1879||native.length!==controls.length)throw Error('Incomplete original matrix');
const engine=(await WebAssembly.instantiate(module,{})).instance.exports;
const actual=[];
for(let i=0;i<controls.length;i++){
 const bytes=new TextEncoder().encode(controls[i].input),pointer=engine.input_buffer(bytes.length);
 if(!pointer)throw Error('Unexpected allocation rejection');
 new Uint8Array(engine.memory.buffer,pointer,bytes.length).set(bytes);
 const pointerOut=engine.evaluate();
 const raw=new TextDecoder('utf8',{fatal:true}).decode(new Uint8Array(engine.memory.buffer,pointerOut,engine.output_length()));
 actual.push(raw);if(raw!==native[i])throw Error('Complete original response differs: '+controls[i].name);
}
const abi=[];
for(const length of [65537,1000000]){const pointer=engine.input_buffer(length);if(pointer!==0)throw Error('Oversized input accepted');abi.push({length,pointer});}
const pointer=engine.input_buffer(2);new Uint8Array(engine.memory.buffer,pointer,2).set([0xff,0xfe]);const output=engine.evaluate();const invalidUtf8=new TextDecoder().decode(new Uint8Array(engine.memory.buffer,output,engine.output_length()));
if(invalidUtf8!=='{"ok":false,"error":"Input must be UTF-8"}')throw Error('Malformed UTF8 boundary differs');
fs.writeFileSync(path.join(q,'wasm.jsonl'),actual.join('\n')+'\n',{flag:'wx'});
const receipt={commit,controls:1879,fullOriginalNativeWasmResponseBytesEqual:true,wasm:{path:name,bytes:module.length,sha256:sha(module)},files:Object.fromEntries(['controls.jsonl','native.jsonl','wasm.jsonl'].map(n=>{const b=fs.readFileSync(path.join(q,n));return[n,{bytes:b.length,sha256:sha(b)}];})),separateAbiControls:{oversized:abi,invalidUtf8}};
fs.writeFileSync(path.join(q,'wasm-receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));
