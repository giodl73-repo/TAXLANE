const $ = id => document.getElementById(id);
const number = value => new Intl.NumberFormat('en-US').format(value);
const label = value => value.replaceAll('-', ' ').replace(/^./, c => c.toUpperCase());
const status = message => { $('status').textContent = message; };
let worker, timer, ready = false, revision = 0, result = null, examples, attempt = 0, downloads;
const edited = new Set();
const encoder = new TextEncoder();
function clearResults(message) {
  revision++; result = null; $('results').hidden = true; $('download').disabled = true;
  for(const id of ['service-native-download','adequacy-native-download'])$(id).disabled=true;
  for(const id of ['service-native','adequacy-native'])$(id).textContent='';
  if(ready) clearTimeout(timer); if(message) status(message);
}
function fail(message) {
  clearTimeout(timer); attempt++; ready = false; downloads?.abort(); worker?.terminate(); clearResults(message+(/[.!?]$/.test(message)?' ':'. ')+'Retry the comparison when you are ready.');
  $('compare').disabled = true; $('reset').disabled = true; $('held').disabled = true;
  $('retry').hidden = false; $('retry').disabled = false; $('stop').disabled=true;
}
function node(tag, text, className) {
  const element = document.createElement(tag); if(text !== undefined) element.textContent = text;
  if(className) element.className = className; return element;
}
function valueText(value, unit) {
  if(value === null) return 'No observation';
  return unit === 'days' ? `${number(value)} days` : `${number(value / 100)}%`;
}
function observation(facet, adequacy = false) {
  const cell = node('td');
  cell.append(node('span', valueText(adequacy ? facet.observed_bps : facet.observed, adequacy ? 'basis-points' : facet.unit)));
  cell.append(node('span', label(facet.posture), `posture ${facet.posture}`));
  cell.append(node('small', `Evidence: ${facet.evidence_state}`)); return cell;
}
function render(service, adequacy) {
  $('service-source').textContent = `Source: ${service.source_label} · ${service.cohort_id} · ${number(service.population)} fictional people · synthetic vintage`;
  $('service-summary').textContent = `${service.comparison.improved_facets.length} facets improved; ${service.comparison.worsened_facets.length} worsened. Baseline: ${service.baseline.concern_count} concerns, ${service.baseline.held_count} held. Alternative: ${service.alternative.concern_count} concerns, ${service.alternative.held_count} held.`;
  $('service-rows').replaceChildren(...service.baseline.facets.map((before, index) => {
    const row = node('tr'); const heading = node('th', label(before.id)); heading.scope = 'row';
    row.append(heading, observation(before), observation(service.alternative.facets[index]), node('td', `${label(before.comparison)} ${valueText(before.threshold, before.unit)}`)); return row;
  }));
  $('adequacy-source').textContent = `Source: ${adequacy.source_label} · ${adequacy.scenario_id} · ${adequacy.horizon_years}-year horizon · ${number(adequacy.total_population)} fictional people · synthetic vintage`;
  $('adequacy-summary').textContent = `${adequacy.adequacy_observations_changed} adequacy observations changed by the service-only alternative. The adequacy concerns and held evidence remain.`;
  $('distribution-rows').replaceChildren(...adequacy.facet_distribution.map(facet => {
    const row = node('tr'); const heading = node('th', label(facet.id)); heading.scope = 'row';
    row.append(heading, node('td', number(facet.affected_population)), node('td', number(facet.held_population))); return row;
  }));
  $('cohorts').replaceChildren(...adequacy.cohorts.map(cohort => {
    const section = node('div'); section.append(node('h3', `${label(cohort.id)} · ${number(cohort.population)} fictional people`));
    const scroll = node('div', undefined, 'table-scroll'); scroll.tabIndex = 0; scroll.role = 'region'; scroll.setAttribute('aria-label', `${label(cohort.id)} adequacy facets`);
    const table = node('table'); const head = node('thead'); const header = node('tr');
    for(const title of ['Facet','Baseline = service-only','Illustrative threshold']) {const th = node('th',title); th.scope='col'; header.append(th);}
    head.append(header); const body = node('tbody');
    for(const facet of cohort.facets) {const row=node('tr');const th=node('th',label(facet.id));th.scope='row';row.append(th,observation(facet,true),node('td',`At least ${valueText(facet.threshold_bps,'basis-points')}`));body.append(row);}
    table.append(head,body);scroll.append(table);section.append(scroll);return section;
  }));
  $('results').hidden = false; $('download').disabled = false;
  for(const id of ['service-native-download','adequacy-native-download'])$(id).disabled=false;
}
function compare() {
  if(!ready) return;
  clearResults('Comparing in Rust WebAssembly…');
  const service = $('service-input').value, adequacy = $('adequacy-input').value;
  if([service,adequacy].some(input => encoder.encode(input).byteLength > 65536)) {status('Input exceeds 64 KiB. Shorten the synthetic example and compare again.');return;}
  const id = revision;
  timer = setTimeout(() => fail('Calculation timed out.'), 10000);
  worker.postMessage({id,service,adequacy});
}
for(const id of ['service-input','adequacy-input']) $(id).addEventListener('input', () => {edited.add(id);clearResults('Inputs changed. Compare again to refresh results.');});
$('compare').addEventListener('click',compare);
$('reset').addEventListener('click', () => { $('service-input').value=examples[0];$('adequacy-input').value=examples[1];compare(); });
$('held').addEventListener('click', () => {
  $('service-input').value=examples[0].replace('baseline.disability.accommodation_bps=current:7000','baseline.disability.accommodation_bps=missing').replace('alternative.disability.accommodation_bps=current:8800','alternative.disability.accommodation_bps=stale:8800');
  $('adequacy-input').value=examples[1].replaceAll('poverty-protection=current:7200','poverty-protection=missing');compare();
});
$('download').addEventListener('click', () => {
  if(!result) return;
  const url=URL.createObjectURL(new Blob([JSON.stringify({synthetic:true,service:JSON.parse(result.service),adequacy:JSON.parse(result.adequacy)},null,2)],{type:'application/json'}));
  const link=node('a');link.href=url;link.download='anchor-synthetic-comparison.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
});
async function start() {
  const generation=++attempt;clearTimeout(timer);ready=false;downloads?.abort();worker?.terminate();clearResults('Loading Rust WebAssembly…');
  for(const id of ['compare','reset','held']) $(id).disabled=true;
  $('retry').hidden=true;$('retry').disabled=true;$('stop').disabled=false;downloads=new AbortController();
  try {
  if(!examples) {
    const loaded=await Promise.all(['cohort-service-path.fixture','cohort-adequacy-distribution.fixture'].map(async path => {
      const response=await fetch(path,{signal:AbortSignal.any([downloads.signal,AbortSignal.timeout(10000)])});if(!response.ok) throw new Error(`Fixture load failed (${response.status})`);return response.text();
    }));
    if(generation!==attempt)return;examples=loaded;
    for(const [index,id] of ['service-input','adequacy-input'].entries())if(!edited.has(id))$(id).value=examples[index];
  }
  if(generation!==attempt)return;
  worker=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});
  timer=setTimeout(()=>{if(generation===attempt)fail('WebAssembly loading timed out.');},15000);
  worker.onerror=()=>{if(generation===attempt)fail('Unable to start Rust WebAssembly.');};
  worker.onmessage=({data})=>{
    if(generation!==attempt)return;
    if(data.type==='ready') {if(ready)return;clearTimeout(timer);ready=true;for(const id of ['compare','reset','held']) $(id).disabled=false;compare();return;}
    if(data.type==='fatal') {fail(`Unable to load Rust WebAssembly: ${data.message}`);return;}
    if(data.id!==revision) return;
    clearTimeout(timer);
    if(data.type==='error') {clearResults(`Cannot compare: ${data.message}`);return;}
    try {const service=JSON.parse(data.service),adequacy=JSON.parse(data.adequacy);render(service,adequacy);result=data;$('service-native').textContent=data.service;$('adequacy-native').textContent=data.adequacy;status('Comparison ready · computed locally in Rust WebAssembly.');}
    catch {fail('Invalid calculation response.');}
  };
  } catch(error) {if(generation===attempt)fail(`Unable to load examples or start the engine: ${error.message}`);}
}
$('stop').addEventListener('click',()=>fail('Comparison stopped.'));
for(const kind of ['service','adequacy'])$(kind+'-native-download').addEventListener('click',()=>{
  if(!result)return;const url=URL.createObjectURL(new Blob([result[kind]],{type:'application/json'}));
  const link=node('a');link.href=url;link.download='anchor-'+kind+'-native.json';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
});
$('retry').addEventListener('click',start);
start();
