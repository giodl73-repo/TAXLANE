// Execute original safe wasm-bindgen string functions; compare full Rust strings/errors.
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import crypto from 'node:crypto';
const [site,evidence]=process.argv.slice(2);
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const source=path.resolve(site,'pkg/anchor_web.js'),module=fs.readFileSync(path.resolve(site,'pkg/anchor_web_bg.wasm'));
const api=await import(pathToFileURL(source).href);api.initSync({module});
const cases=fs.readFileSync(path.join(evidence,'controls.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
const expected=fs.readFileSync(path.join(evidence,'native.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
if(cases.length!==781||expected.length!==781||sha(fs.readFileSync(path.join(evidence,'controls.jsonl')))!=='2baf7bba56656ef18e839aac95564a1a62b2f1f8a7ac578c6085489654760f15'||sha(fs.readFileSync(path.join(evidence,'native.jsonl')))!=='eaee3b2add0393ba7746d61d22a87105b4bcc2b988314ccd31c16f8f96e2db0e')throw Error('Original complete corpus/native baseline differs');
const actual=[],mismatches=[];
for(const [i,c]of cases.entries()){
 let result;try{result={ok:true,value:api[{service:'assess_service',adequacy:'assess_adequacy',source:'explore_source'}[c.kind]](c.input)};}catch(error){result={ok:false,value:String(error)};}
 actual.push(result);if(result.ok!==expected[i].ok||result.value!==expected[i].value)mismatches.push({index:i,name:c.name,expected:expected[i],actual:result});
}
const bytes=Buffer.from(actual.map(r=>JSON.stringify(r)).join('\n')+'\n');
fs.writeFileSync(path.join(evidence,'wasm.jsonl'),bytes,{flag:'wx'});fs.writeFileSync(path.join(evidence,'mismatches.json'),JSON.stringify(mismatches,null,2)+'\n',{flag:'wx'});
const receipt={controls:cases.length,allCompleteOriginalResponsesEqual:mismatches.length===0,mismatches:mismatches.length,wasm:{bytes:module.length,sha256:sha(module)},fullOutput:{bytes:bytes.length,sha256:sha(bytes)},scope:'Original wasm-bindgen safe string interface, full success/error strings. No JSON response normalization or interface exclusions.'};
fs.writeFileSync(path.join(evidence,'wasm-receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));if(mismatches.length)process.exitCode=1;
