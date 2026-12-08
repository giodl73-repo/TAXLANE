// Exercise the actual anonymous HTTP worker, retaining complete Rust envelopes.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import {chromium} from '@playwright/test';
const [siteUrl,commit,controlPath,nativePath,out]=process.argv.slice(2);
if(!out||!/^[0-9a-f]{40}$/.test(commit))throw Error('Expected site URL, full commit, controls, native stream and new output');
const url=new URL(siteUrl);
if(!['http:','https:'].includes(url.protocol)||url.username||url.password||!url.pathname.endsWith('/'))throw Error('Use a site directory URL without credentials');
fs.mkdirSync(out);
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const controlsBytes=fs.readFileSync(controlPath),nativeBytes=fs.readFileSync(nativePath);
if(sha(controlsBytes)!=='bc62b07c07c3a7944189028eba4957e34da0fd60a0cdc96d00e1b8d756bd47e3'||sha(nativeBytes)!=='9f991ae16eb89d016f546697f25bafb893237c0cdacce1d5eada7babee87cb9c')throw Error('Original complete corpus/native baseline differs');
const controls=controlsBytes.toString('utf8').trimEnd().split('\n').map(JSON.parse),native=nativeBytes.toString('utf8').trimEnd().split('\n');
if(controls.length!==1879||native.length!==controls.length)throw Error('Incomplete original matrix');
const browser=await chromium.launch(process.env.LIFELINE_BROWSER_PATH?{executablePath:process.env.LIFELINE_BROWSER_PATH}:{});
try{
 const context=await browser.newContext();const page=await context.newPage();
 await page.goto(new URL('build.html',siteUrl).href,{waitUntil:'domcontentloaded'});
 const response=await page.request.get(new URL('BUILD-MANIFEST.json',siteUrl).href);if(!response.ok())throw Error('Missing actual runtime manifest');
 const manifestBytes=await response.body(),manifest=JSON.parse(manifestBytes);
 if(manifest.commit!==commit||manifest.runtime!=='runtime/'+commit)throw Error('Actual source identity differs');
 const workerUrl=new URL(manifest.runtime+'/worker.js',siteUrl).href,wasmUrl=new URL(manifest.runtime+'/pkg/lifeline.wasm',siteUrl).href;
 const bridge=await page.request.get(workerUrl),bridgeBytes=await bridge.body(),bridgeEntry=manifest.files.find(f=>f.path===manifest.runtime+'/worker.js');
 if(!bridge.ok()||bridgeBytes.length!==bridgeEntry.bytes||sha(bridgeBytes)!==bridgeEntry.sha256)throw Error('Actual worker bridge differs');
 const wasmResponse=page.waitForResponse(r=>r.url()===wasmUrl,{timeout:45000});
 const evaluation=page.evaluate(({workerUrl,inputs})=>new Promise((resolve,reject)=>{
  const worker=new Worker(workerUrl,{type:'module'});window.__lifelineQualificationWorker=worker;let index=0;const results=[];
  const finish=error=>{clearTimeout(timer);if(error){worker.terminate();reject(error);}else resolve(results);};
  const timer=setTimeout(()=>finish(Error('Actual worker matrix deadline')),120000);
  worker.onerror=()=>finish(Error('Actual worker failed'));
  const next=()=>worker.postMessage({type:'evaluate',id:index,input:inputs[index]});
  worker.onmessage=({data})=>{if(data.type==='ready'){next();return;}if(data.type!=='result'||data.id!==index||typeof data.raw!=='string')return finish(Error('Malformed actual Rust response'));
   results.push(data.raw);if(++index===inputs.length)return finish();next();};worker.postMessage({type:'init'});
 }),{workerUrl,inputs:controls.map(c=>c.input)});
 const [actual,moduleResponse]=await Promise.all([evaluation,wasmResponse]);
 // Keep the worker alive until CDP has read the actual fetched module body.
 const moduleBytes=await moduleResponse.body();await page.evaluate(()=>{window.__lifelineQualificationWorker?.terminate();delete window.__lifelineQualificationWorker;});
 const moduleEntry=manifest.files.find(f=>f.path===manifest.runtime+'/pkg/lifeline.wasm');
 if(moduleResponse.status()!==200||moduleBytes.length!==moduleEntry.bytes||sha(moduleBytes)!==moduleEntry.sha256)throw Error('Actual executing module differs');
 const output=Buffer.from(actual.join('\n')+'\n');fs.writeFileSync(path.join(out,'actual-worker.jsonl'),output,{flag:'wx'});
 const mismatches=actual.flatMap((s,i)=>s===native[i]?[]:[{index:i,name:controls[i].name,native:native[i],actual:s}]);fs.writeFileSync(path.join(out,'mismatches.json'),JSON.stringify(mismatches,null,2)+'\n',{flag:'wx'});
 if(actual.length!==1879||mismatches.length||!output.equals(nativeBytes))throw Error('Complete native/actual-worker response difference');
 const receipt={source_commit:commit,site:siteUrl,worker:workerUrl,manifest_sha256:sha(manifestBytes),wasm:{url:wasmUrl,bytes:moduleBytes.length,sha256:sha(moduleBytes)},original_controls:{bytes:controlsBytes.length,sha256:sha(controlsBytes)},original_native:{bytes:nativeBytes.length,sha256:sha(nativeBytes)},controls:1879,excluded_controls:0,complete_response_strings_and_errors_equal:true,actual_worker_output:{bytes:output.length,sha256:sha(output)},scope:'Fresh anonymous actual HTTP worker, all1879 complete original Rust responses/errors, no normalization/exclusions. Oversized allocation and invalid raw UTF8 are separate ABI checks.'};
 fs.writeFileSync(path.join(out,'receipt.json'),JSON.stringify(receipt,null,2)+'\n',{flag:'wx'});console.log(JSON.stringify(receipt));
}finally{await browser.close();}
