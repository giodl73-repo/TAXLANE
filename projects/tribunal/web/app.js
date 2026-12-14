import config from './config.js';
const $=id=>document.getElementById(id);
const number=value=>new Intl.NumberFormat('en-US',{maximumFractionDigits:3}).format(value);
const label=value=>value.replaceAll('_',' ').replaceAll('-',' ').replace(/^./,c=>c.toUpperCase());
function node(tag,text,cls){const el=document.createElement(tag);if(text!==undefined)el.textContent=text;if(cls)el.className=cls;return el;}
function format(value,unit){if(value===null||value===undefined)return 'Not observed';if(unit==='boolean')return value?'Constraint met':'Constraint not met';if(unit==='percent')return `${number(value/100)}%`;if(unit==='ratio')return number(value/1000);if(unit==='millions')return `$${number(value)}M`;return typeof value==='number'?`${number(value)}${unit==='text'?'':` ${unit}`}`:label(value);}
let worker,ready=false,timer,revision=0,result=null,examples,attempt=0,downloads,draftEdited=false;
let launcherState;
function reportLauncherState(state){
 if(window.parent===window||launcherState===state)return;
 launcherState=state;
 window.parent.postMessage({type:'portfolio.workbench.status.v1',project:'TRIBUNAL',state},location.origin);
}
function status(message){$('status').textContent=message;}
function invalidate(message){revision++;result=null;$('results').hidden=true;$('download').disabled=true;if(ready)clearTimeout(timer);if(message)status(message);}
function fatal(message){clearTimeout(timer);attempt++;ready=false;downloads?.abort();worker?.terminate();invalidate(message+(/[.!?]$/.test(message)?' ':'. ')+'Retry the comparison when you are ready.');for(const id of ['compare','reset','adverse'])$(id).disabled=true;$('retry').hidden=false;$('retry').disabled=false;reportLauncherState('error');}
function sourceLinks(){
  for(const link of document.querySelectorAll('[data-source]'))link.href=`https://github.com/giodl73-repo/${config.brand}`;
  $('taxlane').href=`https://giodl73-repo.github.io/TAXLANE/#evidence-${config.lane}`;
  $('wasm').href=`pkg/${config.name}.wasm`;
}
document.title=`${config.brand} · Federal court caseflow`;
$('brand').textContent=config.brand;$('title').textContent=config.title;$('lede').textContent=config.lede;$('boundary').textContent=`Synthetic aggregate demonstration. ${config.boundary}`;
sourceLinks();
function render(current,baseline){
  $('metric-rows').replaceChildren(...config.metrics.map(([key,title,unit,meaning])=>{
    const row=node('tr');const heading=node('th',title);heading.scope='row';heading.append(node('small',meaning));
    const before=node('td',format(baseline.analysis[key],unit));const after=node('td',format(current.analysis[key],unit));
    if(unit==='boolean'){before.className=baseline.analysis[key]?'pass':'concern';after.className=current.analysis[key]?'pass':'concern';}
    if(current.analysis[key]!==baseline.analysis[key])after.append(node('small','Changed from reset example'));
    row.append(heading,before,after);return row;
  }));
  const max=Math.max(1,...current.rows.flatMap(row=>config.chart.map(key=>row[key])));
  $('chart').replaceChildren(...current.rows.map(row=>{
    const group=node('div',undefined,'chart-row');group.append(node('h3',label(row.name)));
    config.chart.forEach((key,index)=>{const line=node('div',undefined,'bar-row');line.append(node('span',`${config.chartLabels[index]}: ${number(row[key])}`));const bar=node('div',undefined,`bar bar-${index}`);bar.style.width=`${100*row[key]/max}%`;bar.setAttribute('aria-hidden','true');line.append(bar);group.append(line);});return group;
  }));
  const head=node('tr');for(const field of config.fields){const th=node('th',label(field));th.scope='col';head.append(th);}$('input-head').replaceChildren(head);
  $('input-rows').replaceChildren(...current.rows.map(row=>{const tr=node('tr');for(const [index,field]of config.fields.entries()){const td=node(index===0?'th':'td',typeof row[field]==='boolean'?(row[field]?'true':'false'):String(row[field]));if(index===0)td.scope='row';tr.append(td);}return tr;}));
  $('results').hidden=false;$('download').disabled=false;
}
function compare(){
 if(!ready)return;invalidate('Comparing locally in Rust WebAssembly…');
 const input=$('input').value;if(new TextEncoder().encode(input).length>65536){status('Input exceeds 64 KiB. Shorten the aggregate example and compare again.');return;}
 const id=revision;timer=setTimeout(()=>fatal('Calculation timed out.'),10000);
 worker.postMessage({type:'evaluate',id,input,baseline:examples[0]});
}
$('input').addEventListener('input',()=>{draftEdited=true;invalidate('Inputs changed. Compare again to refresh results.');});
$('compare').addEventListener('click',compare);
$('reset').addEventListener('click',()=>{draftEdited=true;$('input').value=examples[0];compare();});
$('adverse').addEventListener('click',()=>{draftEdited=true;$('input').value=examples[1];compare();});
$('download').addEventListener('click',()=>{if(!result)return;const url=URL.createObjectURL(new Blob([JSON.stringify(result,null,2)],{type:'application/json'}));const link=node('a');link.href=url;link.download=`${config.name}-synthetic-comparison.json`;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
async function start(){
 const generation=++attempt;clearTimeout(timer);ready=false;downloads?.abort();worker?.terminate();invalidate('Loading Rust WebAssembly…');
 for(const id of ['compare','reset','adverse'])$(id).disabled=true;
 $('retry').disabled=true;$('retry').hidden=true;
 downloads=new AbortController();
 try{
 if(!examples){
  const loaded=await Promise.all(['example.tsv','adverse.tsv'].map(async path=>{const response=await fetch(path,{signal:AbortSignal.any([downloads.signal,AbortSignal.timeout(10000)])});if(!response.ok)throw Error(`Example download failed (${response.status})`);return response.text();}));
  if(generation!==attempt)return;
  examples=loaded;if(!draftEdited)$('input').value=examples[0];
 }
 if(generation!==attempt)return;
 worker=new Worker(new URL('worker.js',import.meta.url),{type:'module'});
 timer=setTimeout(()=>{if(generation===attempt)fatal('Rust WebAssembly loading timed out.');},15000);
 worker.onerror=()=>{if(generation===attempt)fatal('Unable to start Rust WebAssembly.');};
 worker.onmessage=({data})=>{
  if(generation!==attempt)return;
  if(data.type==='ready'){clearTimeout(timer);ready=true;for(const id of ['compare','reset','adverse'])$(id).disabled=false;compare();return;}
  if(data.type==='error'&&data.id===undefined){fatal(`Unable to load Rust WebAssembly: ${data.error}`);return;}
  if(data.id!==revision)return;clearTimeout(timer);
  if(data.type==='error'||!data.ok){invalidate(`Cannot compare: ${data.error}`);return;}
  result={synthetic:true,current:data.result,baseline:data.baseline};render(data.result,data.baseline);status('Comparison ready · computed locally in Rust WebAssembly.');
  reportLauncherState('ready');
 };
 worker.postMessage({type:'init'});
 }catch(error){if(generation===attempt)fatal(`Unable to load examples or start the engine: ${error.message}`);}
}
$('retry').addEventListener('click',start);
start();
