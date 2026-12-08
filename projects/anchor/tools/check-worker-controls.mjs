// Full original native strings/errors through the real HTTP module worker.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {chromium} from 'playwright';
const [url,commit,matrix,out]=process.argv.slice(2),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
if(fs.existsSync(out))throw Error('Use new worker evidence output');
const cases=fs.readFileSync(path.join(matrix,'controls.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse),expected=fs.readFileSync(path.join(matrix,'native.jsonl'),'utf8').trimEnd().split('\n').map(JSON.parse);
if(cases.length!==781||expected.length!==781||sha(fs.readFileSync(path.join(matrix,'controls.jsonl')))!=='2baf7bba56656ef18e839aac95564a1a62b2f1f8a7ac578c6085489654760f15'||sha(fs.readFileSync(path.join(matrix,'native.jsonl')))!=='eaee3b2add0393ba7746d61d22a87105b4bcc2b988314ccd31c16f8f96e2db0e')throw Error('Original complete corpus/native baseline differs');
const browser=await chromium.launch({headless:true}),context=await browser.newContext({serviceWorkers:'block'}),page=await context.newPage();
try{
 const provenance=await(await context.request.get(new URL('provenance.json',url).href)).json();if(provenance.commit!==commit)throw Error('Source provenance differs');
 const manifestBytes=await(await context.request.get(new URL('BUILD-MANIFEST.json',url).href)).body(),manifest=JSON.parse(manifestBytes);
 if(manifest.commit!==commit||manifest.runtime!=='runtime/'+commit||manifest.schema!=='anchor.pages-build.v1')throw Error('Runtime identity differs');
 const moduleEntry=manifest.files.find(f=>f.path===manifest.runtime+'/pkg/anchor_web_bg.wasm');if(!moduleEntry)throw Error('Versioned module identity absent');
 const wasmBodies=[];page.on('response',r=>{if(new URL(r.url()).pathname.endsWith('.wasm'))wasmBodies.push(r.body().then(bytes=>({url:r.url(),bytes:bytes.length,sha256:sha(bytes)})));});
 await page.goto(url);
 const result=await page.evaluate(async({cases})=>{
  const [service,adequacy]=await Promise.all(['cohort-service-path.fixture','cohort-adequacy-distribution.fixture'].map(async n=>{const r=await fetch(n);if(!r.ok)throw Error('fixture unavailable');return r.text();}));
  const worker=new Worker(new URL('./worker.js',location.href),{type:'module'});let timer;
  window.__controlWorker=worker;
  return new Promise((resolve,reject)=>{
   const responses=[];let index=0,started=false;
   const fail=e=>{clearTimeout(timer);reject(Error(e));};
   const send=()=>{clearTimeout(timer);timer=setTimeout(()=>fail('worker response deadline'),20000);const c=cases[index];worker.postMessage(c.kind==='source'?{type:'source',id:index,input:c.input}:{id:index,service:c.kind==='service'?c.input:service,adequacy:c.kind==='adequacy'?c.input:adequacy});};
   timer=setTimeout(()=>fail('worker initialization deadline'),20000);worker.onerror=()=>fail('actual worker failed');
   worker.onmessage=({data})=>{if(data.type==='ready'){if(!started){started=true;send();}return;}if(data.type==='fatal'){fail(data.message);return;}if(data.id!==index){fail('unexpected worker response id');return;}
    const c=cases[index];if(data.type==='error')responses.push({ok:false,value:data.message});else if(c.kind==='source'&&data.type==='source-result')responses.push({ok:true,value:data.canonical});else if(data.type==='result')responses.push({ok:true,value:c.kind==='service'?data.service:data.adequacy});else{fail('unexpected worker response type');return;}
    index++;if(index===cases.length){clearTimeout(timer);resolve(responses);}else send();
   };
  });
 },{cases});
 const wasm=await Promise.all(wasmBodies);if(!wasm.length||wasm.some(w=>w.sha256!==moduleEntry.sha256||w.bytes!==moduleEntry.bytes))throw Error('Actual wasm response bytes missing or differ from source manifest');
 const mismatches=result.flatMap((r,i)=>r.ok===expected[i].ok&&r.value===expected[i].value?[]:[{index:i,name:cases[i].name,expected:expected[i],actual:r}]);
 fs.mkdirSync(out,{recursive:true});const bytes=Buffer.from(result.map(r=>JSON.stringify(r)).join('\n')+'\n');fs.writeFileSync(path.join(out,'actual-worker.jsonl'),bytes,{flag:'wx'});fs.writeFileSync(path.join(out,'mismatches.json'),JSON.stringify(mismatches,null,2)+'\n',{flag:'wx'});
 const receipt={source_commit:commit,site:url,manifest_sha256:sha(manifestBytes),controls:781,excluded_controls:0,complete_response_strings_and_errors_equal:mismatches.length===0,wasm:wasm[0],actual_worker_output:{bytes:bytes.length,sha256:sha(bytes)},scope:'Fresh actual HTTP worker and anonymous browser context; all original service/adequacy/source success/error strings, no normalization or exclusions.'};fs.writeFileSync(path.join(out,'receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));if(mismatches.length)process.exitCode=1;
 // Response.body must finish before terminating the worker that fetched it.
 await page.evaluate(()=>window.__controlWorker?.terminate());
}finally{await browser.close();}
