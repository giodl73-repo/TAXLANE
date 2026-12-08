// Full original native strings/errors through the real HTTP module worker.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {chromium} from 'playwright';
const [url,commit,matrix,out]=process.argv.slice(2),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
if(fs.existsSync(out))throw Error('Use new worker evidence output');
const cases=fs.readFileSync(path.join(matrix,'controls.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse),expected=fs.readFileSync(path.join(matrix,'native.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
if(cases.length!==722||expected.length!==722||sha(fs.readFileSync(path.join(matrix,'controls.jsonl')))!=='7e66a9c923d5ffda4921808f96541d4d618626ad9e6546f9e0cff6f0010974b0'||sha(fs.readFileSync(path.join(matrix,'native.jsonl')))!=='e83ae5ac6410699f0ec7a55988c5591ad7e85ed615e76829b53d7cf8cd28783b')throw Error('Original corpus/native baseline differs');
const browser=await chromium.launch({headless:true}),context=await browser.newContext({serviceWorkers:'block'}),page=await context.newPage();
try{
 const provenance=await(await context.request.get(new URL('provenance.json',url).href)).json();if(provenance.commit!==commit)throw Error('Source provenance differs');
 let moduleEntry,manifestSha=null;
 if(commit==='5d8c5ba62e8154f0185bfa3db8a3fc71277b8d3d')moduleEntry={bytes:98385,sha256:'b3904cb0e4a930526828daefe42d5b5a7cce2712b5efdedd6926d3c45a10b6d8'};
 else{const raw=await(await context.request.get(new URL('BUILD-MANIFEST.json',url).href)).body(),m=JSON.parse(raw);if(m.commit!==commit||m.runtime!=='runtime/'+commit||m.schema!=='bastion.pages-build.v1')throw Error('Runtime identity differs');moduleEntry=m.files.find(f=>f.path===m.runtime+'/pkg/bastion_web_bg.wasm');if(!moduleEntry)throw Error('Versioned module absent');manifestSha=sha(raw);}
 const wasmBodies=[],pdfRequests=[];page.on('request',r=>{if(new URL(r.url()).pathname.endsWith('.pdf'))pdfRequests.push(r.url());});page.on('response',r=>{if(new URL(r.url()).pathname.endsWith('.wasm'))wasmBodies.push(r.body().then(b=>({url:r.url(),bytes:b.length,sha256:sha(b)})));});await page.goto(url);
 const responses=await page.evaluate(cases=>{
  const worker=new Worker(new URL('./worker.js',location.href),{type:'module'});window.__controlWorker=worker;let timer;
  return new Promise((resolve,reject)=>{const out=[];let index=0,started=false;
   const fail=e=>{clearTimeout(timer);reject(Error(e));};
   const send=()=>{clearTimeout(timer);timer=setTimeout(()=>fail('worker response deadline'),20000);const c=cases[index];worker.postMessage({task:c.kind==='nato'?'nato':'remedy',id:index,input:c.input});};
   timer=setTimeout(()=>fail('worker initialization deadline'),20000);worker.onerror=()=>fail('actual worker failed');
   worker.onmessage=({data})=>{if(data.type==='ready'){if(!started){started=true;send();}return;}if(data.type==='fatal'){fail(data.message);return;}if(data.id!==index){fail('response id differs');return;}
    if(data.type==='error')out.push({ok:false,value:data.message});else if(data.type==='result')out.push({ok:true,value:data.canonical});else{fail('response type differs');return;}
    index++;if(index===cases.length){clearTimeout(timer);resolve(out);}else send();
   };
  });
 },cases);
 const wasm=await Promise.all(wasmBodies);if(!wasm.length||wasm.some(w=>w.sha256!==moduleEntry.sha256||w.bytes!==moduleEntry.bytes)||pdfRequests.length)throw Error('Module differs or primary task fetched optional PDF');
 const mismatches=responses.flatMap((r,i)=>r.ok===expected[i].ok&&r.value===expected[i].value?[]:[{index:i,name:cases[i].name,expected:expected[i],actual:r}]);fs.mkdirSync(out,{recursive:true});const bytes=Buffer.from(responses.map(r=>JSON.stringify(r)).join('\n')+'\n');fs.writeFileSync(path.join(out,'actual-worker.jsonl'),bytes,{flag:'wx'});fs.writeFileSync(path.join(out,'mismatches.json'),JSON.stringify(mismatches,null,2)+'\n',{flag:'wx'});
 const receipt={source_commit:commit,site:url,manifest_sha256:manifestSha,controls:722,excluded_controls:0,complete_response_strings_and_errors_equal:mismatches.length===0,wasm:wasm[0],primary_pdf_requests:pdfRequests,actual_worker_output:{bytes:bytes.length,sha256:sha(bytes)},scope:'Fresh actual HTTP worker, complete original success/error strings without normalization/exclusions; optional PDF never fetched by primary task. No real-world/operational validation.'};fs.writeFileSync(path.join(out,'receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));if(mismatches.length)process.exitCode=1;
 await page.evaluate(()=>window.__controlWorker?.terminate());
}finally{await browser.close();}
