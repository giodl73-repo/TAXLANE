import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
const base='/BASTION/';
const refs=()=>JSON.parse(readFileSync('.cache/native-results.json','utf8'));
const natoRefs=()=>JSON.parse(readFileSync('.cache/nato-native-results.json','utf8'));
async function downloaded(page,id='download'){const pending=page.waitForEvent('download');await page.locator('#'+id).click();return readFileSync(await(await pending).path(),'utf8');}

test('secondary fixture 503 retries by keyboard and retains a held draft rather than reset data',async({page})=>{
 let fail=true;await page.route('**/BASTION/browser-safety.fixture',r=>fail?r.fulfill({status:503,body:'Unavailable'}):r.continue());
 await page.setViewportSize({width:390,height:844});await page.goto(base);await expect(page.locator('#status')).toContainText('Fixture failed (503)');
 await expect(page.locator('#compare')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');
 await page.locator('#editor summary').click();await page.locator('#input').fill(refs()['browser-missing'].input);fail=false;
 await page.locator('#retry').focus();await page.keyboard.press('Enter');await expect(page.locator('#status')).toContainText('Comparison ready');
 await expect(page.locator('#input')).toHaveValue(refs()['browser-missing'].input);expect(await downloaded(page)).toBe(refs()['browser-missing'].canonical);
 await expect(page.locator('.remedy').first()).toContainText('Held / not established');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('WASM retry retains safety draft and expenditure engine recovers independently',async({page})=>{
 await page.route('**/*.wasm',r=>r.abort());await page.goto(base);await expect(page.locator('#status')).toContainText('Unable to load Rust WebAssembly');
 await page.locator('#editor summary').click();await page.locator('#input').fill(refs()['browser-safety'].input);
 await page.unrouteAll({behavior:'wait'});await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Comparison ready');
 expect(await downloaded(page)).toBe(refs()['browser-safety'].canonical);await expect(page.locator('.remedy').first()).toContainText('Yes — held');
 await expect(page.locator('#nato-results')).toBeHidden();await expect(page.locator('#nato-apply')).toBeDisabled();await page.locator('#nato-restart').click();
 await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');expect(await downloaded(page,'nato-download')).toBe(natoRefs()[0].canonical);
});

test('empty draft survives retry and terminated synthetic callbacks cannot restore stale results',async({page})=>{
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__workers=[];window.Worker=class extends NativeWorker{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(typeof data.input==='string'&&data.task!=='nato')this.__synthetic=true;return super.postMessage(data,...args);}};});
 await page.goto(base);await expect(page.locator('#status')).toContainText('Comparison ready');await page.locator('#editor summary').click();await page.locator('#input').fill('');
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__synthetic);window.__oldReply=w.onmessage;window.__oldError=w.onerror;w.onerror(new Event('error'));});
 await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Cannot compare');await expect(page.locator('#input')).toHaveValue('');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'fatal',message:'obsolete worker'}});window.__oldError(new Event('error'));});
 await expect(page.locator('#status')).toContainText('Cannot compare');await expect(page.locator('#compare')).toBeEnabled();await page.locator('#reset').click();await expect(page.locator('#status')).toContainText('Comparison ready');expect(await downloaded(page)).toBe(refs()['readiness-remedies'].canonical);
});

test('expenditure restart preserves none, ignores old callbacks and recovers malformed current output',async({page})=>{
 const requests=[];page.on('request',r=>requests.push(r.url()));
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__workers=[];window.Worker=class extends NativeWorker{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(data.task==='nato'){this.__nato=true;this.__id=data.id;}return super.postMessage(data,...args);}};});
 await page.setViewportSize({width:390,height:844});await page.goto(base);await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');await expect(page.locator('#status')).toContainText('Comparison ready');
 await page.locator('#nato-none').click();await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');await page.locator('#editor summary').click();await page.locator('#input').fill(refs()['browser-missing'].input);
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__nato);window.__oldReply=w.onmessage;window.__oldError=w.onerror;w.onerror(new Event('error'));});await expect(page.locator('#nato-results')).toBeHidden();await expect(page.locator('#nato-download')).toBeDisabled();
 await page.locator('#nato-restart').focus();await page.keyboard.press('Enter');await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'fatal',message:'obsolete expenditure worker'}});window.__oldError(new Event('error'));});
 await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');await expect(page.locator('#nato-peer')).toHaveValue('none');expect(await downloaded(page,'nato-download')).toBe(natoRefs()[5].canonical);
 await page.evaluate(()=>{const w=window.__workers.filter(w=>w.__nato).at(-1);w.onmessage({data:{type:'result',id:w.__id,canonical:'invalid JSON'}});});await expect(page.locator('#nato-status')).toContainText('Cannot display expenditure');await expect(page.locator('#nato-results')).toBeHidden();await expect(page.locator('#nato-download')).toBeDisabled();
 await page.locator('#nato-restart').click();await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');expect(await downloaded(page,'nato-download')).toBe(natoRefs()[5].canonical);
 await expect(page.locator('#input')).toHaveValue(refs()['browser-missing'].input);await expect(page.locator('#results')).toBeHidden();expect(requests.some(url=>new URL(url).pathname.endsWith('.pdf'))).toBe(false);expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('constructor failures stay explicit and both engines recover independently',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__reject=true;window.Worker=class extends NativeWorker{constructor(...args){if(window.__reject)throw Error('Worker construction blocked');super(...args);}};});
 await page.goto(base);await expect(page.locator('#status')).toContainText('Worker construction blocked');await expect(page.locator('#nato-status')).toContainText('Worker construction blocked');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#nato-results')).toBeHidden();
 await expect(page.locator('#download')).toBeDisabled();await expect(page.locator('#nato-download')).toBeDisabled();await page.evaluate(()=>{window.__reject=false;});await page.locator('#nato-restart').click();await expect(page.locator('#nato-status')).toContainText('Expenditure comparison ready');await expect(page.locator('#results')).toBeHidden();
 await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Comparison ready');expect(await downloaded(page)).toBe(refs()['readiness-remedies'].canonical);expect(errors).toEqual([]);
});


test('editing during initialization keeps the loading deadline and retries the preserved native result',async({page})=>{

 await page.addInitScript(()=>{
  const NativeWorker=window.Worker,nativeTimer=window.setTimeout.bind(window);window.__stallMain=true;window.__mainLoading=false;
  window.Worker=class extends NativeWorker{
   constructor(...args){super(...args);this.__main=new Error().stack.includes('/app.js');}
   set onmessage(handler){super.onmessage=event=>{if(this.__main&&window.__stallMain)return;handler(event);};}
  };
  window.setTimeout=(fn,ms,...args)=>{if(window.__stallMain&&ms===15000&&new Error().stack.includes('/app.js')){window.__mainLoading=true;return nativeTimer(fn,2000,...args);}return nativeTimer(fn,ms,...args);};
 });
 await page.goto(base);await page.waitForFunction(()=>window.__mainLoading);await page.locator('#editor summary').click();
 const draft=refs()['browser-missing'].input;await page.locator('#input').fill(draft);

 await expect(page.locator('#status')).toContainText('WebAssembly loading timed out');
 await expect(page.locator('#compare')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__stallMain=false;});await page.locator('#retry').focus();await page.keyboard.press('Enter');
 await expect(page.locator('#status')).toContainText('Comparison ready');
 await expect(page.locator('#input')).toHaveValue(draft);
 expect(await downloaded(page)).toBe(refs()['browser-missing'].canonical);
});
