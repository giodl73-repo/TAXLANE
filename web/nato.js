const $=id=>document.getElementById(`nato-${id}`);
const names={'france':'France','united-kingdom':'United Kingdom','canada':'Canada','nato-europe-canada':'NATO Europe and Canada','nato-total':'NATO total','united-states':'United States'};
const percent=bps=>`${(bps/100).toFixed(2)}%`;
function node(tag,text){const el=document.createElement(tag);el.textContent=text;return el;}
const actions=['apply','reset','aggregate','none'];let worker,ready=false,revision=0,timer,result,canonical,attempt=0;
function invalidate(message){revision++;if(ready)clearTimeout(timer);result=null;canonical=null;$('native-result').textContent='';$('results').hidden=true;$('download').disabled=true;$('status').textContent=message;}
function fail(message){clearTimeout(timer);$('stop').disabled=true;attempt++;ready=false;worker?.terminate();invalidate(message);for(const id of actions)$(id).disabled=true;}
function render(data){
 const selected=data.selected;$('selected').textContent=selected?`United States: ${percent(data.full.us_gdp_bps)} of GDP. ${names[selected.id]}: ${percent(selected.gdp_bps)} of GDP. Signed US minus entry: ${selected.us_gap_bps} basis points. Diagnostic context, not a target.`:'No comparison selected. Source observations remain present; no missing value is converted to zero.';
 const rows=[{id:'united-states',gdp_bps:data.full.us_gdp_bps,us_gap_bps:null},...data.full.peers];
 $('rows').replaceChildren(...rows.map(r=>{const tr=node('tr',''),th=node('th',names[r.id]);th.scope='row';if(selected?.id===r.id)th.append(node('small','Selected comparison'));tr.append(th,node('td',percent(r.gdp_bps)),node('td',r.us_gap_bps===null?'US reference':String(r.us_gap_bps)));return tr;}));
 const c=data.full.us_category_distribution;
 $('categories').replaceChildren(...[['equipment','Equipment','Major equipment and related R&D; Table 8a'],['personnel','Personnel','Military/civilian expenditure and pensions; Table 8a'],['infrastructure','Infrastructure','National construction and common NATO infrastructure; Table 8b'],['other','Other','Operations/maintenance, other R&D and unallocated items; Table 8b']].map(([key,title,meaning])=>{const tr=node('tr',''),th=node('th',title);th.scope='row';tr.append(th,node('td',percent(c[key+'_bps'])),node('td',meaning));return tr;}));
 $('rounding').textContent=`Published category total: 99.99%. Native rounding residual versus 100%: ${c.rounding_residual_bps} basis point. Published shares remain unnormalized.`;
 $('unknowns').textContent=`Not observed: ${Object.keys(data.observations).map(s=>s.replaceAll('_',' ')).join(', ')}. Spending shares establish none of these.`;
 $('results').hidden=false;$('download').disabled=false;
}
function apply(){if(!ready)return;invalidate('Comparing expenditure context locally in Rust WebAssembly…');timer=setTimeout(()=>fail('Expenditure calculation timed out. Restart the engine.'),15000);worker.postMessage({task:'nato',id:revision,input:'nato-source:'+$('peer').value});}
function choose(id){$('peer').value=id;apply();}
function start(){const generation=++attempt;clearTimeout(timer);worker?.terminate();ready=false;$('stop').disabled=false;$('peer').disabled=true;for(const id of actions)$(id).disabled=true;invalidate('Loading expenditure Rust WebAssembly…');
 try{
  worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});timer=setTimeout(()=>{if(generation===attempt)fail('Expenditure engine loading timed out. Restart to retry.');},20000);
  worker.onerror=()=>{if(generation===attempt)fail('Unable to start expenditure Rust WebAssembly. Restart to retry.');};
  worker.onmessage=({data})=>{if(generation!==attempt)return;if(data.type==='ready'){if(ready)return;clearTimeout(timer);ready=true;$('peer').disabled=false;for(const id of actions)$(id).disabled=false;apply();return;}if(data.type==='fatal'){fail(`Unable to load expenditure Rust WebAssembly: ${data.message}`);return;}if(data.id!==revision)return;clearTimeout(timer);if(data.type==='error'){invalidate(`Cannot compare expenditure: ${data.message}`);return;}try{canonical=data.canonical;result=JSON.parse(canonical);render(result);$('native-result').textContent=canonical;$('status').textContent='Expenditure comparison ready · computed locally in Rust WebAssembly.';}catch(error){fail(`Cannot display expenditure: ${error.message}`);}};
 }catch(error){if(generation===attempt)fail(`Unable to start expenditure Rust WebAssembly: ${error.message}. Restart to retry.`);}
}
$('stop').addEventListener('click',()=>fail('Expenditure comparison stopped. Restart to retry.'));
$('peer').addEventListener('change',()=>invalidate('Selection changed. Apply to refresh the comparison.'));
$('apply').addEventListener('click',apply);$('reset').addEventListener('click',()=>choose('france'));$('aggregate').addEventListener('click',()=>choose('nato-total'));$('none').addEventListener('click',()=>choose('none'));$('restart').addEventListener('click',start);
$('download').addEventListener('click',()=>{if(!result)return;const url=URL.createObjectURL(new Blob([canonical],{type:'application/json'})),link=node('a','');link.href=url;link.download='bastion-nato-2025-context.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});start();
