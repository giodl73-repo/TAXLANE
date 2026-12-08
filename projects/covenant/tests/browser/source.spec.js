import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const path='/COVENANT/';
const refs=()=>JSON.parse(readFileSync('.cache/source-results.json','utf8'));
async function ready(page){await page.goto(path);await expect(page.locator('#source-status')).toContainText('Official composition ready');}
async function request(page,inputs){return page.evaluate(inputs=>new Promise((resolve,reject)=>{
 const worker=new Worker('./worker.js',{type:'module'}),out=[];const timer=setTimeout(()=>{worker.terminate();reject(Error('timeout'));},10000);
 worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('worker failure'));};worker.onmessage=({data})=>{if(data.type==='ready'){worker.postMessage({type:'evaluate',id:0,input:inputs[0]});return;}if(data.type==='error'&&data.id===undefined){clearTimeout(timer);worker.terminate();reject(Error(data.error));return;}out.push(data.type==='error'?{...data,ok:false}:data);if(out.length===inputs.length){clearTimeout(timer);worker.terminate();resolve(out);}else worker.postMessage({type:'evaluate',id:out.length,input:inputs[out.length]});};worker.postMessage({type:'init'});
}),inputs);}

test('full single subset and empty source selections match executing WASM/native canonical bytes',async({page})=>{
 await ready(page);const expected=refs(),actual=await request(page,expected.map(r=>r.input));expect(actual.map(r=>r.canonical)).toEqual(expected.map(r=>r.canonical));expect(actual.map(r=>r.result.selection.obligations_millions)).toEqual([225541,199720,14188,0]);
 for(const {result} of actual){expect(result.selection.obligations_millions+result.selection.unselected_obligations_millions).toBe(225541);expect(result.source_baseline.reconciliation_difference_millions).toBe(0);expect(Object.values(result.unobserved)).toEqual(Array(9).fill(null));expect(Object.values(result.authority).every(v=>v===false)).toBe(true);expect(result.cash_outlays).toBe(false);}
 expect(actual[2].result.selection.share_bps).toBe(629);expect(actual[3].result.selection.empty).toBe(true);
});

test('checkbox edits clear stale output and presets reconcile complementary selections and empty state',async({page})=>{
 await ready(page);expect(await page.evaluate(()=>{const el=document.getElementById('source-compensation');el.checked=false;el.dispatchEvent(new Event('change'));return document.getElementById('source-results').hidden&&document.getElementById('source-download').disabled;})).toBe(true);await expect(page.locator('#source-selected')).toHaveText('$25.821B');
 const capture=async()=>{const [file]=await Promise.all([page.waitForEvent('download'),page.locator('#source-download').click()]);return JSON.parse(readFileSync(await file.path(),'utf8'));};const other=await capture();expect(other.selection.programs).toBe(5);expect(other.selection.share_bps).toBe(1144);
 await page.locator('#source-comp-only').click();await expect(page.locator('#source-selected')).toHaveText('$199.720B');const comp=await capture();expect(comp.selection.obligations_millions+other.selection.obligations_millions).toBe(225541);expect(comp.selection.share_bps+other.selection.share_bps).toBe(9999);
 await page.locator('#source-none').click();await expect(page.locator('#source-empty')).toBeVisible();const empty=await capture();expect(empty.selection.empty).toBe(true);expect(empty.source_baseline.published_total_obligations_millions).toBe(225541);await expect(page.locator('#source-total')).toHaveText('$225.541B');await page.locator('#source-all').click();await expect(page.locator('#source-selected')).toHaveText('$225.541B');await expect(page.locator('#source-empty')).toBeHidden();
});

test('unknown duplicate unsafe and oversized queries fail closed and recover',async({page})=>{
 await ready(page);const actual=await request(page,['abr-source:all','abr-source:compensation,compensation','abr-source:insurance:0','abr-source:<script>','abr-source:compensation\n','abr-source:'+'x'.repeat(65536),'abr-source:insurance']);expect(actual.slice(0,-1).every(r=>!r.ok)).toBe(true);expect(actual.at(-1).ok).toBe(true);
 await page.locator('#source-compensation').evaluate(el=>{el.value='unknown';el.dispatchEvent(new Event('change'));});await expect(page.locator('#source-status')).toContainText('Cannot reconcile');await expect(page.locator('#source-results')).toBeHidden();await page.locator('#source-compensation').evaluate(el=>{el.value='compensation';});await page.locator('#source-all').click();await expect(page.locator('#source-status')).toContainText('Official composition ready');
});

test('preview hash full-report source link and obligation footnotes retain exact custody',async({page})=>{
 await ready(page);const custody=await(await page.request.get(path+'abr/custody.json')).json(),preview=await(await page.request.get(path+'abr/page-7.png')).body(),provenance=await(await page.request.get(path+'provenance.json')).json();expect(createHash('sha256').update(preview).digest('hex')).toBe(custody.preview_sha256);expect(custody.sha256).toBe('7f841236b5a2d7c3bee890b8b04fcda3ce14a880b0d019e90c3a0f4e303d7a46');expect(custody.bytes).toBe(12611091);await expect(page.locator('#source-original')).toHaveAttribute('href',`https://giodl73-repo.github.io/COVENANT/abr/2025-abr-${custody.sha256.slice(0,12)}.pdf`);
 for(const file of ['abr/programs.tsv','abr/SOURCE-NOTICE.txt','LICENSE','pkg/covenant.wasm'])expect((await page.request.get(path+file)).ok()).toBe(true);const original=await page.request.get(path+`abr/2025-abr-${custody.sha256.slice(0,12)}.pdf`);expect(original.status()).toBe(200);const body=await original.body();expect(body.length).toBe(custody.bytes);expect(createHash('sha256').update(body).digest('hex')).toBe(custody.sha256);
 for(const phrase of ['not cash payments','changed from outlays to obligations in 2023','VI&I','NADL','not observed here'])await expect(page.locator('#abr-source')).toContainText(phrase);await expect(page.locator('#source-rows tr')).toHaveCount(6);await expect(page.locator('h1')).toHaveCount(1);
});

test('official loading failure disables stale output and restart recovers',async({page})=>{
 await page.route('**/*.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.fulfill({status:503,body:'unavailable'});});await page.goto(path);await expect(page.locator('#source-status')).toContainText('Loading official-source');await expect(page.locator('#source-status')).toContainText('Unable to load official');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-all')).toBeDisabled();await page.unrouteAll({behavior:'wait'});await page.locator('#source-retry').click();await expect(page.locator('#source-status')).toContainText('Official composition ready');
});

test('keyboard mobile values and independent synthetic continuity stay usable',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);await page.locator('#source-compensation').focus();await page.keyboard.press('Tab');await expect(page.locator('#source-pension_and_burial')).toBeFocused();await page.locator('#source-other').focus();await page.keyboard.press('Enter');await expect(page.locator('#source-selected')).toHaveText('$25.821B');await expect(page.locator('#status')).toContainText('Comparison ready');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);expect(await page.locator('.source-table').evaluate(el=>el.getBoundingClientRect().right<=innerWidth)).toBe(true);expect(errors).toEqual([]);
});
