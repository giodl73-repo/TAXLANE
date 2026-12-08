import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const path='/TRIBUNAL/';
const refs=()=>JSON.parse(readFileSync('.cache/source-results.json','utf8'));
async function ready(page){await page.goto(path);await expect(page.locator('#source-status')).toContainText('Official segment ready');}
async function request(page,inputs){return page.evaluate(inputs=>new Promise((resolve,reject)=>{
 const worker=new Worker('./worker.js',{type:'module'}),out=[];
 const timer=setTimeout(()=>{worker.terminate();reject(Error('timeout'));},10000);
 worker.onmessage=({data})=>{if(data.type==='ready'){worker.postMessage({type:'evaluate',id:0,input:inputs[0]});return;}if(data.type==='error'&&data.id===undefined){clearTimeout(timer);worker.terminate();reject(Error(data.error));return;}out.push(data.type==='error'?{...data,ok:false}:data);if(out.length===inputs.length){clearTimeout(timer);worker.terminate();resolve(out);}else worker.postMessage({type:'evaluate',id:out.length,input:inputs[out.length]});};
 worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('worker failure'));};worker.postMessage({type:'init'});
}),inputs);}

test('all four official segments have executing WASM/native canonical parity',async({page})=>{
 await ready(page);const expected=refs();const actual=await request(page,expected.map(r=>r.input));
 expect(actual.map(r=>r.canonical)).toEqual(expected.map(r=>r.canonical));
 for(const data of actual){expect(data.result.combined_total).toBeNull();expect(Object.values(data.result.unobserved)).toEqual(Array(9).fill(null));expect(Object.values(data.result.authority).every(x=>x===false)).toBe(true);}
 expect(actual.map(r=>r.result.reconciliation_residual)).toEqual([315,579,-249,-91]);
});

test('changing segment invalidates results; defendant units and negative residual survive download',async({page})=>{
 await ready(page);await page.locator('#source-segment').selectOption('district_criminal_defendants');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();
 await page.locator('#source-compare').click();await expect(page.locator('#source-status')).toContainText('Official segment ready');await expect(page.locator('#source-rows')).toContainText('-249 defendants');await expect(page.locator('#source-qualification')).toContainText('Includes transfers');
 const [download]=await Promise.all([page.waitForEvent('download'),page.locator('#source-download').click()]);const data=JSON.parse(readFileSync(await download.path(),'utf8'));
 expect(data).toEqual(JSON.parse(refs()[2].canonical));expect(data.pending_change).toBe(-3857);expect(data.unit).toBe('defendants');
 await page.locator('#source-segment').selectOption('district_civil');await page.locator('#source-compare').click();await expect(page.locator('#source-rows')).toContainText('+579 cases');
});

test('closed official query rejects edits combined totals and unsafe input and recovers',async({page})=>{
 await ready(page);const actual=await request(page,['aousc-source:all','aousc-source:','aousc-source:appeals\n','aousc-source:appeals:0','aousc-source:<script>','aousc-source:'+ 'x'.repeat(65536),'aousc-source:appeals']);
 expect(actual.slice(0,-1).every(r=>r.ok===false)).toBe(true);expect(actual.at(-1).ok).toBe(true);
 await page.locator('#source-segment').evaluate(el=>{el.add(new Option('invalid','all'));el.value='all';el.dispatchEvent(new Event('change'));});await page.locator('#source-compare').click();await expect(page.locator('#source-status')).toContainText('Cannot inspect');await expect(page.locator('#source-results')).toBeHidden();
 await page.locator('#source-segment').selectOption('appeals');await page.locator('#source-compare').click();await expect(page.locator('#source-status')).toContainText('Official segment ready');
});

test('frozen capture is byte exact and source links remain in project prefix',async({page})=>{
 await ready(page);const custody=await (await page.request.get(path+'aousc/custody.json')).json();const raw=await (await page.request.get(path+'aousc/indicators-2025.html')).body();expect(raw.length).toBe(custody.bytes);expect(createHash('sha256').update(raw).digest('hex')).toBe(custody.sha256);
 for(const file of ['aousc/caseflow.tsv','aousc/custody.json','pkg/tribunal.wasm','provenance.json'])expect((await page.request.get(path+file)).ok()).toBe(true);
 await expect(page.locator('#aousc-source')).toContainText('not observed');await expect(page.locator('#source-qualification')).toContainText('Federal Circuit');await expect(page.locator('h1')).toHaveCount(1);
});

test('official source loading and engine failure disable stale results',async({page})=>{
 await page.route('**/*.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.abort();});await page.goto(path);await expect(page.locator('#source-status')).toContainText('Loading official-source Rust');await expect(page.locator('#source-status')).toContainText('Unable to load official-source Rust');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-compare')).toBeDisabled();await expect(page.locator('#source-download')).toBeDisabled();
});

test('keyboard and mobile preserve both separate workbenches without page overflow',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);await page.locator('#source-segment').focus();await page.keyboard.press('Tab');await expect(page.locator('#source-compare')).toBeFocused();await page.keyboard.press('Enter');await expect(page.locator('#source-status')).toContainText('Official segment ready');await expect(page.locator('#status')).toContainText('Comparison ready');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);expect(await page.locator('#source-results table').evaluate(el=>el.getBoundingClientRect().right<=innerWidth)).toBe(true);expect(errors).toEqual([]);
});
