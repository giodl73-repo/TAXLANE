const $=id=>document.getElementById(id);
const dollars=value=>new Intl.NumberFormat('en-US',{style:'currency',currency:'USD',maximumFractionDigits:0}).format(value);
let worker,example='',ready=false,request=0,result=null,timer;
function clearResult(){result=null;$('results').hidden=true;$('download').disabled=true;}
function error(message){clearResult();$('error').textContent=message;$('error').hidden=false;$('status').textContent='No current result. Correct the example and compare again.';}
function invalidate(){request++;clearTimeout(timer);clearResult();$('error').hidden=true;$('status').textContent='Rows changed. Compare again to calculate the current result.';}
function evaluate(){
  if(!ready)return;
  clearResult();$('error').hidden=true;const id=++request;
  $('status').textContent='Comparing aggregate paths…';
  clearTimeout(timer);timer=setTimeout(()=>{worker.terminate();ready=false;error('Calculation timed out. Reset the example to restart the engine.');},10000);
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
function start(){
  if(worker)worker.terminate();ready=false;
  worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});
  worker.onmessage=({data})=>{
    if(data.type==='ready'){ready=true;$('input').disabled=false;$('run').disabled=false;$('source-download').disabled=false;evaluate();return;}
    if(data.id!==undefined&&data.id!==request)return;
    clearTimeout(timer);
    if(data.type==='result'&&data.ok)render(data.result);else error(data.error||'The engine could not calculate this path.');
  };
  worker.onerror=()=>{clearTimeout(timer);ready=false;error('The Rust worker could not load. Reset to retry, or use the research/source links.');};
  timer=setTimeout(()=>{worker.terminate();error('Engine loading timed out. Reset to retry or use the research links.');},10000);
  worker.postMessage({type:'init'});
}
function download(body,name,type){const url=URL.createObjectURL(new Blob([body],{type}));const a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
$('input').oninput=invalidate;$('run').onclick=evaluate;
$('reset').onclick=()=>{invalidate();$('input').value=example;if(ready)evaluate();else start();};
$('source-download').onclick=()=>download($('input').value,'lifeline-hypothetical-rows.tsv','text/tab-separated-values');
$('download').onclick=()=>{if(result)download(JSON.stringify(result,null,2),'lifeline-resource-path.json','application/json');};
try{const response=await fetch(new URL('cedar.tsv',import.meta.url));if(!response.ok)throw Error();example=await response.text();$('input').value=example;$('reset').disabled=false;start();}catch{error('The example could not load. Reload to retry or read the committed fixture below.');}
