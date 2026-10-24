const $=id=>document.getElementById(id);
const worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});
let ready=false,revision=0,result=null;
let timer=setTimeout(()=>fatal('Official-source Rust loading timed out. Reload to retry.'),15000);
const number=n=>new Intl.NumberFormat('en-US').format(n);
function clear(message){revision++;result=null;$('source-results').hidden=true;$('source-download').disabled=true;$('source-status').textContent=message;clearTimeout(timer);}
function fatal(message){clear(message);ready=false;worker.terminate();$('source-segment').disabled=true;$('source-compare').disabled=true;}
function compare(){if(!ready)return;clear('Inspecting frozen official counts in Rust WebAssembly…');timer=setTimeout(()=>fatal('Official-source calculation timed out. Reload to retry.'),10000);worker.postMessage({type:'evaluate',id:revision,input:`aousc-source:${$('source-segment').value}`});}
function render(r){$('source-label').textContent=`${r.label} · ${r.unit}`;$('source-qualification').textContent=r.qualification;
 const fields=[['pending_start','Pending · March 31, 2024'],['filed','Filed · reporting year'],['terminated','Terminated · reporting year'],['pending_end','Pending · March 31, 2025'],['pending_change','Pending change'],['reconciliation_residual','Derived reconciliation residual']];
 $('source-rows').replaceChildren(...fields.map(([key,label])=>{const row=document.createElement('tr'),th=document.createElement('th'),td=document.createElement('td');th.scope='row';th.textContent=label;td.textContent=`${r[key]>0&&['pending_change','reconciliation_residual'].includes(key)?'+':''}${number(r[key])} ${r.unit}`;row.append(th,td);return row;}));$('source-results').hidden=false;$('source-download').disabled=false;}
$('source-segment').addEventListener('change',()=>clear('Selection changed. Inspect the segment to refresh results.'));
$('source-compare').addEventListener('click',compare);
$('source-download').addEventListener('click',()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)],{type:'application/json'}));const link=document.createElement('a');link.href=url;link.download=`tribunal-aousc-${result.segment}.json`;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
worker.onerror=()=>fatal('Unable to start official-source Rust WebAssembly. Reload to retry.');
worker.onmessage=({data})=>{if(data.type==='ready'){clearTimeout(timer);ready=true;$('source-segment').disabled=false;$('source-compare').disabled=false;compare();return;}if(data.type==='error'&&data.id===undefined){fatal(`Unable to load official-source Rust WebAssembly: ${data.error}`);return;}if(data.id!==revision)return;clearTimeout(timer);if(!data.ok){clear(`Cannot inspect: ${data.error}`);return;}result=data.result;render(result);$('source-status').textContent='Official segment ready · computed locally in Rust WebAssembly.';};
worker.postMessage({type:'init'});
