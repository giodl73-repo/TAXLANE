import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
async function ready(page){await page.goto('/BASTION/');await expect(page.getByRole('status')).toContainText('Comparison ready');}
async function download(page){const [file]=await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name:'Download results JSON'}).click()]);return JSON.parse(readFileSync(await file.path(),'utf8'));}

test('actual WASM preserves native canonical bytes for reset missing and safety',async({page})=>{
 await ready(page);const refs=Object.values(JSON.parse(readFileSync('.cache/native-results.json','utf8')));
 const actual=await page.evaluate(async refs=>new Promise((resolve,reject)=>{const worker=new Worker('./worker.js',{type:'module'}),output=[];const timer=setTimeout(()=>{worker.terminate();reject(Error('parity timeout'));},10000);worker.onerror=()=>reject(Error('worker failed'));worker.onmessage=({data})=>{if(data.type==='ready')worker.postMessage({id:0,input:refs[0].input});else if(data.type==='result'){output.push(data.canonical);if(output.length===refs.length){clearTimeout(timer);worker.terminate();resolve(output);}else worker.postMessage({id:output.length,input:refs[output.length].input});}else{clearTimeout(timer);worker.terminate();reject(Error(data.message));}};}),refs);
 expect(actual).toEqual(refs.map(ref=>ref.canonical));await expect(page.locator('#facets tr')).toHaveCount(9);
 const result=await download(page);expect(result.baseline.readiness_floor_bps).toBe(6000);expect(result.remedies.map(r=>r.readiness_floor_bps)).toEqual([6000,6500,8000]);expect(result.remedies[0].floor_change_bps).toBe(0);expect(result.remedies[0].bottlenecks).toEqual(['supplier-resilience']);expect(result.comparison_rule).toBe('no-remedy-selected');expect(Object.values(result.authority).every(v=>v===false)).toBe(true);await expect(page.locator('#remedies')).toContainText('Resource index: 130');await expect(page.locator('#remedies')).toContainText('Lead time: 540 days');
});

test('missing and safety regression hold the remedy rather than manufacture a floor',async({page})=>{
 await ready(page);await page.getByRole('button',{name:'Try missing evidence'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');let result=await download(page);expect(result.remedies[0].readiness_floor_bps).toBeNull();expect(result.remedies[0].held_facets).toContain('supplier-resilience');await expect(page.locator('.remedy').first()).toContainText('Held / not established');
 await page.getByRole('button',{name:'Try safety regression'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');result=await download(page);expect(result.remedies[0].readiness_floor_bps).toBeNull();expect(result.remedies[0].safety_regression).toBe(true);await expect(page.locator('.remedy').first()).toContainText('Yes — held');
 await page.getByRole('button',{name:'Reset example'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');expect((await download(page)).remedies[0].readiness_floor_bps).toBe(6000);
});

test('editing an observation executes native rules and stale evidence stays held',async({page})=>{
 await ready(page);await page.locator('#editor summary').click();const original=await page.locator('#input').inputValue();await page.locator('#input').fill(original.replace('remedy.inventory-expansion.asset-availability=current:9200','remedy.inventory-expansion.asset-availability=current:9900'));await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();await page.getByRole('button',{name:'Compare remedies'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');expect((await download(page)).remedies[0].readiness_floor_bps).toBe(6000);
 await page.locator('#input').fill(original.replace('baseline.supplier-resilience=current:6000','baseline.supplier-resilience=stale:6000'));await page.getByRole('button',{name:'Compare remedies'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');expect((await download(page)).baseline.readiness_floor_bps).toBeNull();await expect(page.locator('#baseline')).toContainText('Held / not established');
});

test('invalid unknown identity and oversized input clear stale output and recover',async({page})=>{
 await ready(page);await page.locator('#editor summary').click();const original=await page.locator('#input').inputValue();for(const input of [original+'\nperson_name=example',original.replace('current:9200','current:10001'),original.replace('disaster-relief-support','another-mission'),'x'.repeat(65537)]){await page.locator('#input').fill(input);await expect(page.locator('#results')).toBeHidden();await page.getByRole('button',{name:'Compare remedies'}).click();await expect(page.getByRole('status')).toContainText(input.length>65536?'exceeds 64 KiB':'Cannot compare');await expect(page.locator('#download')).toBeDisabled();}await page.getByRole('button',{name:'Reset example'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');
});

test('loading failure is explicit',async({page})=>{
 await page.route('**/*.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.abort();});await page.goto('/BASTION/');await expect(page.getByRole('status')).toContainText('Loading Rust');await expect(page.getByRole('status')).toContainText('Unable to load Rust WebAssembly');await expect(page.locator('#results')).toBeHidden();
});

test('keyboard mobile source artifact and correct backlink work under prefix',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.setViewportSize({width:390,height:844});await ready(page);expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);await page.locator('#compare').focus();await page.keyboard.press('Tab');await expect(page.locator('#reset')).toBeFocused();await page.keyboard.press('Enter');await expect(page.getByRole('status')).toContainText('Comparison ready');await expect(page.locator('#taxlane')).toHaveAttribute('href','https://giodl73-repo.github.io/TAXLANE/#evidence-national-defense');
 for(const file of ['pkg/bastion_web_bg.wasm','provenance.json','LICENSE','THIRD-PARTY-LICENSES.txt','readiness-remedies.fixture','browser-missing.fixture','browser-safety.fixture'])expect((await page.request.get('/BASTION/'+file)).ok()).toBe(true);expect(errors).toEqual([]);
});
