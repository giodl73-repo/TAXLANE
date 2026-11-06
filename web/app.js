const $=id=>document.getElementById(id),label=s=>s.replaceAll('-',' ').replaceAll('_',' ');
function node(tag,text){const el=document.createElement(tag);if(text!==undefined)el.textContent=text;return el;}
const percent=value=>value===null?'Held / not established':`${new Intl.NumberFormat('en-US',{maximumFractionDigits:2}).format(value/100)}%`;
const observed=(o,isPercent=false)=>o.state==='current'?(isPercent?percent(o.value):String(o.value)):`${o.state} · held${o.value===null?'':` (${isPercent?percent(o.value):o.value} observation)`}`;
let worker,ready=false,timer,revision=0,examples,result,canonical,attempt=0,downloads,draftEdited=false;
function status(text){$('status').textContent=text;}
function invalidate(text){revision++;if(ready)clearTimeout(timer);result=null;canonical=null;$('native-result').textContent='';$('results').hidden=true;$('download').disabled=true;if(text)status(text);}
function fatal(text){clearTimeout(timer);attempt++;ready=false;downloads?.abort();worker?.terminate();invalidate(text+(/[.!?]$/.test(text)?' ':'. ')+'Retry the comparison when you are ready.');for(const id of ['compare','reset','missing','safety'])$(id).disabled=true;$('retry').hidden=false;$('retry').disabled=false;$('stop').disabled=true;}
function render(data){
 $('baseline').textContent=`Baseline floor: ${percent(data.baseline.readiness_floor_bps)} · ${label(data.baseline.posture)} · bottleneck: ${data.baseline.bottlenecks.map(label).join(', ')||'not established'}. Held facets: ${data.baseline.held_facets.map(label).join(', ')||'none'}.`;
 $('remedies').replaceChildren(...data.remedies.map(remedy=>{const article=node('article');article.className='remedy';article.dataset.id=remedy.id;article.append(node('h3',label(remedy.id)),node('p',`Model floor: ${percent(remedy.readiness_floor_bps)} · ${label(remedy.posture)}. Floor change: ${remedy.floor_change_bps===null?'Held':`${remedy.floor_change_bps} bps`}.`),node('p',`Bottlenecks: ${remedy.bottlenecks.map(label).join(', ')||'not established'}. Held facets: ${remedy.held_facets.map(label).join(', ')||'none'}. Safety regression: ${remedy.safety_regression?'Yes — held':'No detected regression'}.`),node('p',`Resource index: ${observed(remedy.resource_index)} · Lead time: ${observed(remedy.lead_time_days)} days · Transition burden: ${observed(remedy.transition_burden_bps,true)}.`));return article;}));
 const head=node('tr');for(const title of ['Facet / threshold','Baseline',...data.remedies.map(r=>label(r.id))]){const th=node('th',title);th.scope='col';head.append(th);}$('facet-head').replaceChildren(head);
 $('facets').replaceChildren(...data.baseline.facets.map((facet,index)=>{const row=node('tr'),th=node('th',`${label(facet.id)} / ${percent(facet.threshold_bps)}`);th.scope='row';row.append(th,...[data.baseline,...data.remedies].map(item=>node('td',observed(item.facets[index].observation,true))));return row;}));
 $('authorities').replaceChildren(...Object.entries(data.authority).map(([key,value])=>node('li',`${label(key)}: ${value}`)));$('results').hidden=false;$('download').disabled=false;
}
function compare(){if(!ready)return;invalidate('Comparing locally in Rust WebAssembly…');const input=$('input').value;if(new TextEncoder().encode(input).length>65536){status('Input exceeds 64 KiB. Shorten the synthetic fixture.');return;}const id=revision;timer=setTimeout(()=>fatal('Calculation timed out.'),10000);worker.postMessage({id,input});}
$('input').addEventListener('input',()=>{draftEdited=true;invalidate('Inputs changed. Compare again to refresh results.');});$('compare').addEventListener('click',compare);
for(const [id,index]of [['reset',0],['missing',1],['safety',2]])$(id).addEventListener('click',()=>{$('input').value=examples[index];compare();});
$('download').addEventListener('click',()=>{if(!result)return;const url=URL.createObjectURL(new Blob([canonical],{type:'application/json'})),a=node('a');a.href=url;a.download='bastion-synthetic-remedies.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
async function start(){
 const generation=++attempt;clearTimeout(timer);ready=false;downloads?.abort();worker?.terminate();invalidate('Loading Rust WebAssembly…');
 for(const id of ['compare','reset','missing','safety'])$(id).disabled=true;
 $('retry').hidden=true;$('retry').disabled=true;$('stop').disabled=false;downloads=new AbortController();
 try{
  if(!examples){
   const loaded=await Promise.all(['readiness-remedies.fixture','browser-missing.fixture','browser-safety.fixture'].map(async file=>{const response=await fetch(file,{signal:AbortSignal.any([downloads.signal,AbortSignal.timeout(10000)])});if(!response.ok)throw Error(`Fixture failed (${response.status})`);return response.text();}));
   if(generation!==attempt)return;examples=loaded;if(!draftEdited)$('input').value=examples[0];
  }
  if(generation!==attempt)return;
  worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});
  timer=setTimeout(()=>{if(generation===attempt)fatal('Rust WebAssembly loading timed out.');},15000);
  worker.onerror=()=>{if(generation===attempt)fatal('Unable to start Rust WebAssembly.');};
  worker.onmessage=({data})=>{if(generation!==attempt)return;if(data.type==='ready'){if(ready)return;clearTimeout(timer);ready=true;for(const id of ['compare','reset','missing','safety'])$(id).disabled=false;compare();return;}if(data.type==='fatal'){fatal(`Unable to load Rust WebAssembly: ${data.message}`);return;}if(data.id!==revision)return;clearTimeout(timer);if(data.type==='error'){invalidate(`Cannot compare: ${data.message}`);return;}try{canonical=data.canonical;result=JSON.parse(canonical);render(result);$('native-result').textContent=canonical;status('Comparison ready · computed locally in Rust WebAssembly.');}catch(error){fatal(`Cannot display result: ${error.message}`);}};
 }catch(error){if(generation===attempt)fatal(`Unable to load examples or start the engine: ${error.message}`);}
}
$('stop').addEventListener('click',()=>fatal('Comparison stopped.'));
$('retry').addEventListener('click',start);
start();
