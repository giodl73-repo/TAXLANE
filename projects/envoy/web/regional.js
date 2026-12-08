const $=id=>document.getElementById(`regional-${id}`);
const ids=['east_asia_and_oceania','europe_and_eurasia','middle_east_and_north_africa','south_and_central_asia','sub_saharan_africa','western_hemisphere','world'];
const above=['south_and_central_asia','world'];
const label=id=>id.replaceAll('_',' ').replace(/\b\w/g,c=>c.toUpperCase());
const integer=value=>new Intl.NumberFormat('en-US',{maximumFractionDigits:0}).format(value);
const ratio=value=>value===null?'Not observed':`${(value/100).toFixed(2)}%`;
function node(tag,text){const el=document.createElement(tag);el.textContent=text;return el;}
for(const id of ids){const box=document.createElement('input');box.type='checkbox';box.value=id;box.checked=true;box.id=`region-${id}`;const wrapper=node('label','');wrapper.append(box,document.createTextNode(label(id)));$('choices').append(wrapper);box.addEventListener('change',()=>invalidate('Selection changed. Apply to refresh the result.'));}
let worker,ready=false,revision=0,timer,result,attempt=0;
const buttons=['apply','all','above','other','empty'];
function invalidate(message){revision++;clearTimeout(timer);result=null;$('results').hidden=true;$('download').disabled=true;$('status').textContent=message;}
function fail(message){attempt++;ready=false;worker?.terminate();invalidate(message);for(const id of buttons)$(id).disabled=true;}
function render(data){
 $('capture').textContent=`${data.source_id} · FY${data.fiscal_year} · ${data.unit} · ${data.raw_capture_available?'Original capture verified offline.':'Historical derivation; original bytes unavailable.'}`;
 const fields=[['obligations_dollars','Obligations ($)',integer],['disbursements_dollars','Disbursements ($)',integer],['difference_dollars','Signed difference ($)',integer],['ratio_bps','Same-year disbursement / obligation',ratio],['above_obligation_regions','Buckets with disbursements above obligations',integer]];
 $('summary').replaceChildren(...fields.map(([key,title,format])=>{const row=node('tr','');const heading=node('th',title);heading.scope='row';row.append(heading,...['selected','complement','baseline'].map(part=>node('td',format(data[part][key]))));return row;}));
 $('rows').replaceChildren(...data.rows.map(r=>{const row=node('tr','');const heading=node('th',label(r.id));heading.scope='row';row.append(heading,node('td',r.selected?'Included':'Unselected'),...['obligations_dollars','disbursements_dollars','difference_dollars'].map(k=>node('td',integer(r[k]))),node('td',ratio(r.ratio_bps)));return row;}));
 $('unknowns').textContent=`Not observed: ${Object.keys(data.observations).map(label).join(', ')}. Financial composition establishes none of these.`;
 $('empty-note').hidden=!data.empty_selection;$('results').hidden=false;$('download').disabled=false;
}
function apply(){if(!ready)return;invalidate('Calculating regional totals locally in Rust WebAssembly…');const input=`regional-source:${$('vintage').value}:${[...$('choices').querySelectorAll('input:checked')].map(el=>el.value).join(',')}`;timer=setTimeout(()=>fail('Regional calculation timed out. Restart the regional engine.'),15000);worker.postMessage({type:'evaluate',id:revision,input});}
function preset(selected){for(const box of $('choices').querySelectorAll('input'))box.checked=selected.includes(box.value);apply();}
function start(){const generation=++attempt;worker?.terminate();ready=false;for(const id of buttons)$(id).disabled=true;invalidate('Loading regional Rust WebAssembly…');
 try{
  worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});timer=setTimeout(()=>{if(generation===attempt)fail('Regional engine loading timed out. Restart to retry.');},20000);
  worker.onerror=()=>{if(generation===attempt)fail('Unable to start regional Rust WebAssembly. Restart to retry.');};
  worker.onmessage=({data})=>{if(generation!==attempt)return;if(data.type==='ready'){clearTimeout(timer);ready=true;for(const id of buttons)$(id).disabled=false;apply();return;}if(data.type==='error'&&data.id===undefined){fail(`Unable to load regional Rust WebAssembly: ${data.error}`);return;}if(data.id!==revision)return;clearTimeout(timer);if(data.type==='error'||!data.ok){invalidate(`Cannot explore regions: ${data.error}`);return;}result=data.result;render(result);$('status').textContent='Regional selection ready · computed locally in Rust WebAssembly.';};worker.postMessage({type:'init'});
 }catch(error){if(generation===attempt)fail(`Unable to start regional Rust WebAssembly: ${error.message}. Restart to retry.`);}
}
$('vintage').addEventListener('change',()=>{if(ready)apply();else invalidate('Capture changed. Restart the regional engine.');});
$('apply').addEventListener('click',apply);$('all').addEventListener('click',()=>preset(ids));$('above').addEventListener('click',()=>preset(above));$('other').addEventListener('click',()=>preset(ids.filter(id=>!above.includes(id))));$('empty').addEventListener('click',()=>preset([]));$('restart').addEventListener('click',start);
$('download').addEventListener('click',()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)],{type:'application/json'}));const link=node('a','');link.href=url;link.download=`envoy-regional-${result.capture_date}.json`;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
start();
