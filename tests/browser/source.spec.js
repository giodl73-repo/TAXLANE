import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const path='/ANCHOR/';
const refs=()=>JSON.parse(readFileSync('.cache/source-results.json','utf8'));
async function ready(page){await page.goto(path);await expect(page.locator('#source-status')).toContainText('Official view ready');}
async function request(page,inputs){return page.evaluate(inputs=>new Promise((resolve,reject)=>{
 const worker=new Worker('./worker.js',{type:'module'}),out=[];const timer=setTimeout(()=>{worker.terminate();reject(Error('timeout'));},10000);
 worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('worker failure'));};
 worker.onmessage=({data})=>{if(data.type==='ready'){worker.postMessage({type:'source',id:0,input:inputs[0]});return;}if(data.type==='fatal'){clearTimeout(timer);worker.terminate();reject(Error(data.message));return;}out.push(data);if(out.length===inputs.length){clearTimeout(timer);worker.terminate();resolve(out);}else worker.postMessage({type:'source',id:out.length,input:inputs[out.length]});};
}),inputs);}

test('three source views have executing WASM/native canonical parity and independent unknowns',async({page})=>{
 await ready(page);const expected=refs(),actual=await request(page,expected.map(r=>r.input));expect(actual.map(r=>r.canonical)).toEqual(expected.map(r=>r.canonical));
 for(const data of actual){const r=JSON.parse(data.canonical);expect(Object.values(r.unobserved)).toEqual(Array(9).fill(null));expect(Object.values(r.authority).every(v=>v===false)).toBe(true);expect(r.native.aggregates.administrative_share_bps).toBe(50);expect(r.source_page_certified).toBe('2026-04-01');expect(r.native.publication_date).toBe('2026-03-30');expect(r.native.evidence_state).toBe('current');expect(r.legacy_metadata_note).toContain('not current-day data');}
});

test('selection clears stale output and exports annual and monthly views without mixing periods',async({page})=>{
 await ready(page);await expect(page.locator('#source-rows tr')).toHaveCount(3);await expect(page.locator('#source-rows')).toContainText('68.5 million');await page.locator('#source-view').selectOption('payments');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#source-rows')).toContainText('$1,471.4 billion');await expect(page.locator('#source-rows')).toContainText('0.50%');await expect(page.locator('#source-meaning')).toContainText('not a published efficiency score');
 const capture=async()=>{const [file]=await Promise.all([page.waitForEvent('download'),page.locator('#source-download').click()]);return JSON.parse(readFileSync(await file.path(),'utf8'));};expect(await capture()).toEqual(JSON.parse(refs()[1].canonical));
 await page.locator('#source-view').selectOption('monthly-benefits');await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#source-rows tr')).toHaveCount(2);await expect(page.locator('#source-rows')).toContainText('$1,975');await expect(page.locator('#source-scope')).toContainText('December 2024');await expect(page.locator('#source-meaning')).toContainText('not full-year averages');expect(await capture()).toEqual(JSON.parse(refs()[2].canonical));
});

test('source query rejects counts people unsafe and oversized input and recovers',async({page})=>{
 await ready(page);const actual=await request(page,['ssa-source:all','ssa-source:payments:0','ssa-source:payments\n','person_name=example','ssa-source:<script>','x'.repeat(65537),'ssa-source:beneficiaries']);expect(actual.slice(0,-1).every(r=>r.type==='error')).toBe(true);expect(actual.at(-1).type).toBe('source-result');
 await page.locator('#source-view').evaluate(el=>{el.add(new Option('invalid','all'));el.value='all';el.dispatchEvent(new Event('change'));});await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Cannot inspect');await expect(page.locator('#source-results')).toBeHidden();await page.locator('#source-view').selectOption('beneficiaries');await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Official view ready');
});

test('raw HTML hash source notice and legacy date boundary are explicit',async({page})=>{
 await ready(page);const custody=await(await page.request.get(path+'ssa/custody.json')).json(),response=await page.request.get(path+'ssa/highlights.html.txt'),raw=await response.body();expect(raw.length).toBe(custody.bytes);expect(createHash('sha256').update(raw).digest('hex')).toBe(custody.sha256);expect(response.headers()['content-type']).toContain('text/plain');expect(custody.legacy_date_verified_as_publication).toBe(false);
 for(const file of ['ssa/admitted.fixture','ssa/SOURCE-NOTICE.txt','LICENSE','THIRD-PARTY-LICENSES.txt','provenance.json','pkg/anchor_web_bg.wasm'])expect((await page.request.get(path+file)).ok()).toBe(true);await expect(page.locator('#ssa-source')).toContainText('not independently established');await expect(page.locator('#ssa-source')).toContainText('not observed');await expect(page.locator('h1')).toHaveCount(1);
});

test('official loading failure disables stale output and restart recovers',async({page})=>{
 await page.route('**/*.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.fulfill({status:503,body:'unavailable'});});await page.goto(path);await expect(page.locator('#source-status')).toContainText('Loading official-source');await expect(page.locator('#source-status')).toContainText('Unable to load official');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-run')).toBeDisabled();await page.unrouteAll({behavior:'wait'});await page.locator('#source-retry').click();await expect(page.locator('#source-status')).toContainText('Official view ready');
});

test('keyboard mobile and separate synthetic facets stay usable',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);await page.locator('#source-view').focus();await page.keyboard.press('Tab');await expect(page.locator('#source-run')).toBeFocused();await page.keyboard.press('Enter');await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#status')).toContainText('Comparison ready');await expect(page.locator('#service-rows tr')).toHaveCount(11);await expect(page.locator('#cohorts tbody tr')).toHaveCount(18);expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);expect(await page.locator('.source-table').evaluate(el=>el.getBoundingClientRect().right<=innerWidth)).toBe(true);expect(errors).toEqual([]);
});
