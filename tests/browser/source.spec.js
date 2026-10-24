import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const path='/LIFELINE/';
const refs=()=>JSON.parse(readFileSync('.cache/source-results.json','utf8'));
async function ready(page){await page.goto(path);await expect(page.locator('#snap-status')).toContainText('Official comparison ready');}
async function request(page,inputs){return page.evaluate(inputs=>new Promise((resolve,reject)=>{
 const worker=new Worker('./worker.js',{type:'module'}),out=[];
 const timer=setTimeout(()=>{worker.terminate();reject(Error('timeout'));},10000);
 worker.onmessage=({data})=>{if(data.type==='ready'){worker.postMessage({type:'evaluate',id:0,input:inputs[0]});return;}if(data.type==='error'&&data.id===undefined){clearTimeout(timer);worker.terminate();reject(Error(data.error));return;}out.push(data.type==='error'?{...data,ok:false}:data);if(out.length===inputs.length){clearTimeout(timer);worker.terminate();resolve(out);}else worker.postMessage({type:'evaluate',id:out.length,input:inputs[out.length]});};
 worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('worker failure'));};worker.postMessage({type:'init'});
}),inputs);}

test('four year pairs match native canonical bytes with directional and same-year changes',async({page})=>{
 await ready(page);const expected=refs(),actual=await request(page,expected.map(r=>r.input));expect(actual.map(r=>r.canonical)).toEqual(expected.map(r=>r.canonical));
 expect(actual.map(r=>r.result.comparison.participation_change_thousands)).toEqual([673,-673,0,0]);expect(actual.map(r=>r.result.comparison.participation_change_bps)).toEqual([161,-158,0,0]);
 for(const {result} of actual){expect(result.source_data_as_of).toBe('2026-07-10');expect(result.subject_to_revision).toBe(true);expect(Object.values(result.not_assessed)).toEqual(Array(9).fill(null));expect(Object.values(result.authority).every(v=>v===false)).toBe(true);}
});

test('selection invalidates stale output and exports reverse and same-year results with source residuals',async({page})=>{
 await ready(page);await expect(page.locator('#source-rows')).toContainText('100,080.80');await expect(page.locator('#source-rows')).toContainText('-0.01');await expect(page.locator('#source-changes')).toContainText('+1.61');
 await page.locator('#source-start').selectOption('2025');await page.locator('#source-end').selectOption('2024');await expect(page.locator('#snap-results')).toBeHidden();await expect(page.locator('#snap-download')).toBeDisabled();await page.locator('#source-compare').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');await expect(page.locator('#source-changes')).toContainText('-1.58');
 const capture=async()=>{const [file]=await Promise.all([page.waitForEvent('download'),page.locator('#snap-download').click()]);return JSON.parse(readFileSync(await file.path(),'utf8'));};expect(await capture()).toEqual(JSON.parse(refs()[1].canonical));
 await page.locator('#source-end').selectOption('2025');await page.locator('#source-compare').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');const same=await capture();expect(same.comparison.total_cost_change_thousand_dollars).toBe(0);expect(same.comparison.average_benefit_change_cents).toBe(0);expect(same.comparison.end_benefit_share_bps).toBe(9336);
});

test('unknown years count edits oversized inputs and unsafe queries fail closed and recover',async({page})=>{
 await ready(page);const actual=await request(page,['snap-source:2026:2025','snap-source:','snap-source:2024:2025\n','snap-source:2024:2025:0','snap-source:<script>','snap-source:'+'x'.repeat(65536),'snap-source:2024:2025']);expect(actual.slice(0,-1).every(r=>!r.ok)).toBe(true);expect(actual.at(-1).ok).toBe(true);
 await page.locator('#source-end').evaluate(el=>{el.add(new Option('invalid','2026'));el.value='2026';el.dispatchEvent(new Event('change'));});await page.locator('#source-compare').click();await expect(page.locator('#snap-status')).toContainText('Cannot compare official years');await expect(page.locator('#snap-results')).toBeHidden();await page.locator('#source-end').selectOption('2025');await page.locator('#source-compare').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');
});

test('original PDF is byte exact and revision monthly annual and other-cost distinctions remain visible',async({page})=>{
 await ready(page);const custody=await(await page.request.get(path+'snap/custody.json')).json(),raw=await(await page.request.get(path+'snap/annualsummary-7.pdf')).body();expect(raw.length).toBe(258647);expect(createHash('sha256').update(raw).digest('hex')).toBe(custody.sha256);expect(custody.sha256).toBe('c5f0903a61e857185b5beb6359974ced4533df3d923f2f1979405ee9be56f9b1');
 for(const file of ['snap/annual.tsv','snap/custody.json','pkg/lifeline.wasm','provenance.json','LICENSE'])expect((await page.request.get(path+file)).ok()).toBe(true);
 for(const phrase of ['subject to revision','nominal dollars','not annual unique people','not a household entitlement','not administration alone','not assessed'])await expect(page.locator('#snap-source')).toContainText(phrase);await expect(page.locator('h1')).toHaveCount(1);
});

test('official WASM failure clears results and restart recovers independently',async({page})=>{
 await page.route('**/pkg/lifeline.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.fulfill({status:503,body:'unavailable'});});await page.goto(path);await expect(page.locator('#snap-status')).toContainText('Loading official-source Rust');await expect(page.locator('#snap-status')).toContainText('download failed');await expect(page.locator('#snap-results')).toBeHidden();await expect(page.locator('#source-compare')).toBeDisabled();await expect(page.locator('#snap-download')).toBeDisabled();await page.unroute('**/pkg/lifeline.wasm');await page.locator('#source-retry').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');
});

test('keyboard and mobile preserve both source values and independent synthetic task',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);await page.locator('#source-start').focus();await page.keyboard.press('Tab');await expect(page.locator('#source-end')).toBeFocused();await page.keyboard.press('Tab');await expect(page.locator('#source-compare')).toBeFocused();await page.keyboard.press('Enter');await expect(page.locator('#snap-status')).toContainText('Official comparison ready');await expect(page.locator('#largest')).toHaveText('$2,000');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);expect(await page.locator('.source-table').first().evaluate(el=>el.getBoundingClientRect().right<=innerWidth)).toBe(true);expect(errors).toEqual([]);
});
