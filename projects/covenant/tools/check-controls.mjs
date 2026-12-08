// Complete original responses using the original raw Rust-owned buffer ABI.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
const [site,out]=process.argv.slice(2),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const module=fs.readFileSync(path.join(site,'pkg/covenant.wasm')),engine=(await WebAssembly.instantiate(module,{})).instance.exports;
const cases=fs.readFileSync(path.join(out,'controls.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse),native=fs.readFileSync(path.join(out,'native.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse),responses=[],mismatches=[];
if(cases.length!==646||native.length!==646||sha(fs.readFileSync(path.join(out,'controls.jsonl')))!=='93b398fbc5413c34e5e0523c4515c3ca887f97409365e3cee9f493b825fdbecb'||sha(fs.readFileSync(path.join(out,'native.jsonl')))!=='9b831576d743aca235880ba6efa70926bddfc47a629ff4df6fea522f02631eb4')throw Error('Original complete corpus/native baseline differs');
let allocationBoundaryCases=0;
for(const [i,c]of cases.entries()){
 const bytes=new TextEncoder().encode(c.input),pointer=engine.input_buffer(bytes.length);let r;
 if(bytes.length>65536){if(pointer!==0)throw Error('Oversized ABI allocation accepted');r={ok:false,value:'Use at most 64 KiB of synthetic aggregate rows'};allocationBoundaryCases++;}
 else {if(!pointer)throw Error('Input allocation failed');new Uint8Array(engine.memory.buffer,pointer,bytes.length).set(bytes);const ptr=engine.evaluate(),reply=JSON.parse(new TextDecoder().decode(new Uint8Array(engine.memory.buffer,ptr,engine.output_length())));r={ok:reply.ok,value:reply.ok?reply.canonical:reply.error};}
 responses.push(r);if(r.ok!==native[i].ok||r.value!==native[i].value)mismatches.push({index:i,name:c.name,expected:native[i],actual:r});
}
const raw=Buffer.from(responses.map(x=>JSON.stringify(x)).join('\n')+'\n');fs.writeFileSync(path.join(out,'wasm.jsonl'),raw,{flag:'wx'});fs.writeFileSync(path.join(out,'mismatches.json'),JSON.stringify(mismatches,null,2)+'\n',{flag:'wx'});
const receipt={controls:cases.length,completeOriginalResponsesEqual:mismatches.length===0,mismatches:mismatches.length,allocationBoundaryCases,wasm:{bytes:module.length,sha256:sha(module)},fullOutput:{bytes:raw.length,sha256:sha(raw)},scope:'Full native and direct raw-ABI results; above64KiB cases verify null allocation plus original worker rejection text, not an impossible Rust evaluation call.'};fs.writeFileSync(path.join(out,'wasm-receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));if(mismatches.length)process.exitCode=1;
