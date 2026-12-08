const $=id=>document.getElementById(id);
const dollars=value=>new Intl.NumberFormat('en-US',{style:'currency',currency:'USD',maximumFractionDigits:0}).format(value);
let worker,example=null,ready=false,request=0,result=null,canonical=null,timer,attempt=0,downloads,draftEdited=false;
function clearResult(){result=null;canonical=null;$('results').hidden=true;$('download').disabled=true;$('download-canonical').disabled=true;$('raw-path').hidden=true;$('raw-path-json').textContent='';}
function error(message){clearResult();$('error').textContent=message;$('error').hidden=false;$('status').textContent='No current result. Correct the example and compare again.';}
function fatal(message){attempt++;request++;clearTimeout(timer);ready=false;downloads?.abort();worker?.terminate();$('stop').disabled=true;error(message);$('run').disabled=true;$('retry').hidden=false;$('retry').disabled=false;$('status').textContent=example===null?'Example unavailable. Retry comparison to keep your draft.':'Engine unavailable. Retry comparison to keep your draft, or explicitly reset Cedar.';}
function invalidate(){request++;if(ready)clearTimeout(timer);clearResult();$('error').hidden=true;$('status').textContent=ready?'Rows changed. Compare again to calculate the current result.':'Rows changed. Retry comparison to calculate the current draft.';}
function evaluate(){
  if(!ready)return;
  clearResult();$('error').hidden=true;const id=++request;
  $('status').textContent='Comparing aggregate paths…';
  clearTimeout(timer);timer=setTimeout(()=>fatal('Calculation timed out. Retry the comparison to restart the engine.'),10000);
  worker.postMessage({type:'evaluate',id,input:$('input').value});
}
function plot(rows){
  const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg');
  svg.setAttribute('viewBox','0 0 560 250');svg.classList.add('chart');svg.setAttribute('role','img');svg.setAttribute('aria-label','Earnings, benefits and combined resources at the supplied steps; exact values follow in the table');
  const max=Math.max(1,...rows.map(r=>r.resources)),lo=rows[0].earnings,hi=rows.at(-1).earnings;
  const x=v=>55+(v-lo)/(hi-lo)*485,y=v=>215-v/max*185;
  const line=(points,color,width)=>{const p=document.createElementNS(ns,'polyline');p.setAttribute('points',points);p.setAttribute('fill','none');p.setAttribute('stroke',color);p.setAttribute('stroke-width',width);svg.append(p);};
  for(const value of [0,max/2,max]){const text=document.createElementNS(ns,'text');text.setAttribute('x','0');text.setAttribute('y',y(value)+4);text.textContent=dollars(value);svg.append(text);line(`55,${y(value)} 540,${y(value)}`,'#d2d9cf',1);}
  for(const [field,color,width] of [['earnings','#416e94',2],['benefits','#92712f',2],['resources','#466d56',3]])line(rows.map(r=>`${x(r.earnings)},${y(r[field])}`).join(' '),color,width);
  for(const [value,anchor] of [[lo,'start'],[hi,'end']]){const t=document.createElementNS(ns,'text');t.setAttribute('x',x(value));t.setAttribute('y','242');t.setAttribute('text-anchor',anchor);t.textContent=`${dollars(value)} earnings`;svg.append(t);}
  $('chart').replaceChildren(svg);
}
function render(data){
  result=data;$('results').hidden=false;$('download').disabled=false;
  const a=data.analysis;$('cliffs').textContent=a.cliff_count;$('largest').textContent=dollars(a.largest_cliff_dollars);
  $('finding').textContent=a.cliff_count?`${a.cliff_count} supplied transition${a.cliff_count===1?'':'s'} lose combined resources as earnings rise. The largest drop is ${dollars(a.largest_cliff_dollars)}.`:'No resource drop between the supplied steps. This does not establish adequacy or individual eligibility.';
  $('takeup').textContent=data.takeup_assessed?`${(a.minimum_takeup_bps/100).toFixed(2)}%`:'Not assessed: no eligible households';
  $('burden').textContent=`${a.maximum_admin_hours} hours`;$('rights').textContent=a.rights_floor_pass?'Pass in supplied rows':'Held: notice or appeal not protected';
  $('rows').replaceChildren(...data.rows.map(row=>{const tr=document.createElement('tr');for(const key of ['earnings','benefits','resources','resource_change']){const td=document.createElement('td');td.textContent=row[key]===null?'—':dollars(row[key]);if(key==='resource_change'&&row[key]<0)td.className='drop';tr.append(td);}return tr;}));
  plot(data.rows);$('status').textContent='Compared with the shared Rust core · synthetic aggregate scenario';
}
async function start(){
  const generation=++attempt;ready=false;downloads?.abort();worker?.terminate();clearTimeout(timer);invalidate();$('error').hidden=true;
  $('status').textContent='Loading the local Rust engine…';$('run').disabled=true;$('retry').hidden=true;$('retry').disabled=true;$('stop').disabled=false;
  $('input').disabled=false;$('source-download').disabled=false;downloads=new AbortController();
  try{
  if(example===null){
    const response=await fetch(new URL('cedar.tsv',document.baseURI),{signal:AbortSignal.any([downloads.signal,AbortSignal.timeout(10000)])});
    if(!response.ok)throw Error(`Example download failed (${response.status})`);const loaded=await response.text();
    if(generation!==attempt)return;example=loaded;if(!draftEdited)$('input').value=example;
  }
  if(generation!==attempt)return;$('reset').disabled=false;
  worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});
  worker.onmessage=({data})=>{
    if(generation!==attempt)return;
    if(data.type==='ready'){if(ready)return;ready=true;$('input').disabled=false;$('run').disabled=false;$('source-download').disabled=false;evaluate();return;}
    if(data.type==='error'&&data.id===undefined){fatal(`The Rust worker could not load: ${data.error}`);return;}
    if(!ready||data.id!==request)return;
    clearTimeout(timer);
    if(data.fatal){fatal('The Rust worker failed. Retry the comparison to keep your draft.');return;}
    if(data.type==='result'&&data.ok){try{if(typeof data.canonical!=='string'||JSON.stringify(JSON.parse(data.canonical))!==JSON.stringify(data.result))throw Error('Native response differs');render(data.result);canonical=data.canonical;$('raw-path-json').textContent=canonical;$('raw-path').hidden=false;$('download-canonical').disabled=false;}catch{fatal('Invalid calculation response. Retry the comparison.');}}else error(data.error||'The engine could not calculate this path.');
  };
  worker.onerror=()=>{if(generation===attempt)fatal('The Rust worker could not load. Retry the comparison or use the research/source links.');};
  timer=setTimeout(()=>{if(generation===attempt)fatal('Engine loading timed out. Retry the comparison or use the research links.');},10000);
  worker.postMessage({type:'init'});
  }catch(error){if(generation===attempt)fatal(`The example could not load or the engine could not start: ${error.message}`);}
}
function download(body,name,type){const url=URL.createObjectURL(new Blob([body],{type}));const a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
$('input').oninput=()=>{draftEdited=true;invalidate();};$('run').onclick=evaluate;
$('reset').onclick=()=>{invalidate();$('input').value=example;if(ready)evaluate();else start();};
$('source-download').onclick=()=>download($('input').value,'lifeline-hypothetical-rows.tsv','text/tab-separated-values');
$('download').onclick=()=>{if(result)download(JSON.stringify(result,null,2),'lifeline-resource-path.json','application/json');};
$('retry').onclick=start;
$('download-canonical').onclick=()=>{if(canonical!==null)download(canonical,'lifeline-resource-path-native.json','application/json');};
$('stop').onclick=()=>{fatal('Resource comparison stopped. Retry keeps your draft.');$('error').hidden=true;$('status').textContent='Resource comparison stopped. Retry comparison keeps your draft.';};
start();
