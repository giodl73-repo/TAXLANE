// Original safe string functions; exact full success/error strings, no normalization.
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import crypto from 'node:crypto';
const [site,evidence]=process.argv.slice(2),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const module=fs.readFileSync(path.resolve(site,'pkg/bastion_web_bg.wasm')),api=await import(pathToFileURL(path.resolve(site,'pkg/bastion_web.js')).href);api.initSync({module});
const cases=fs.readFileSync(path.join(evidence,'controls.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse),native=fs.readFileSync(path.join(evidence,'native.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
if(cases.length!==722||native.length!==722||sha(fs.readFileSync(path.join(evidence,'controls.jsonl')))!=='7e66a9c923d5ffda4921808f96541d4d618626ad9e6546f9e0cff6f0010974b0'||sha(fs.readFileSync(path.join(evidence,'native.jsonl')))!=='e83ae5ac6410699f0ec7a55988c5591ad7e85ed615e76829b53d7cf8cd28783b')throw Error('Original complete corpus/native baseline differs');
const actual=[],mismatches=[];
for(const [i,c]of cases.entries()){
 let response;try{response={ok:true,value:api[c.kind==='nato'?'explore_nato':'compare_remedies'](c.input)};}catch(error){response={ok:false,value:String(error)};}
 actual.push(response);if(response.ok!==native[i].ok||response.value!==native[i].value)mismatches.push({index:i,name:c.name,expected:native[i],actual:response});
}
const bytes=Buffer.from(actual.map(r=>JSON.stringify(r)).join('\n')+'\n');fs.writeFileSync(path.join(evidence,'wasm.jsonl'),bytes,{flag:'wx'});fs.writeFileSync(path.join(evidence,'mismatches.json'),JSON.stringify(mismatches,null,2)+'\n',{flag:'wx'});
const receipt={controls:cases.length,allCompleteOriginalResponsesEqual:mismatches.length===0,mismatches:mismatches.length,wasm:{bytes:module.length,sha256:sha(module)},fullOutput:{bytes:bytes.length,sha256:sha(bytes)},scope:'Original safe wasm-bindgen string functions; every complete native success/error string, no normalization or exclusions.'};fs.writeFileSync(path.join(evidence,'wasm-receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));if(mismatches.length)process.exitCode=1;
