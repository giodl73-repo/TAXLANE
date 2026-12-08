import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
const base='/LIFELINE/';
const refs=()=>JSON.parse(readFileSync('.cache/path-native-results.json','utf8'));
const sourceRefs=()=>JSON.parse(readFileSync('.cache/source-results.json','utf8'));
async function downloaded(page,id='download'){const pending=page.waitForEvent('download');await page.locator('#'+id).click();return readFileSync(await(await pending).path(),'utf8');}
async function compared(page){await expect(page.locator('#status')).toContainText('Compared with the shared Rust core');}

test('editing while the engine initializes cannot cancel its loading deadline',async({page})=>{
 await page.addInitScript(()=>{
  const NativeWorker=window.Worker,nativeTimer=window.setTimeout.bind(window);window.__stallMain=true;let shortened=false;
  window.Worker=class extends NativeWorker{constructor(...args){super(...args);this.__main=new Error().stack.includes('/app.js');}postMessage(data,...args){if(this.__main&&window.__stallMain&&data.type==='init')return;return super.postMessage(data,...args);}};
  window.setTimeout=(fn,ms,...args)=>{if(!shortened&&ms===10000&&new Error().stack.includes('/app.js')){shortened=true;return nativeTimer(fn,1000,...args);}return nativeTimer(fn,ms,...args);};
 });
 await page.goto(base);await expect(page.locator('#status')).toContainText('Loading the local Rust engine');await page.locator('#input').fill(refs()[1].input);
 await expect(page.locator('#error')).toContainText('Engine loading timed out');await expect(page.locator('#run')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();
 await page.evaluate(()=>{window.__stallMain=false;});await page.locator('#retry').click();await compared(page);await expect(page.locator('#input')).toHaveValue(refs()[1].input);expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[1].canonical));
});

test('fixture 503 retry retains edited draft and independent draft download while SNAP stays usable',async({page})=>{
 let fail=true;await page.route('**/LIFELINE/cedar.tsv',r=>fail?r.fulfill({status:503,body:'Unavailable'}):r.continue());
 await page.setViewportSize({width:390,height:844});await page.goto(base);await expect(page.locator('#error')).toContainText('Example download failed (503)');
 await expect(page.locator('#run')).toBeDisabled();await expect(page.locator('#download')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();
 await expect(page.locator('#snap-status')).toContainText('Official comparison ready');await page.locator('#input').fill(refs()[1].input);await expect(page.locator('#status')).toContainText('Retry comparison');
 expect(await downloaded(page,'source-download')).toBe(refs()[1].input);
 fail=false;await page.locator('#retry').focus();await page.keyboard.press('Enter');await compared(page);
 await expect(page.locator('#input')).toHaveValue(refs()[1].input);expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[1].canonical));
 await expect(page.locator('#rights')).toContainText('Held');await expect(page.locator('#cliffs')).toHaveText('0');
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('bounded fixture timeout fails honestly and retry seeds an untouched draft',async({page})=>{
 await page.addInitScript(()=>{
  const nativeFetch=window.fetch.bind(window),nativeTimeout=AbortSignal.timeout.bind(AbortSignal);let pending=true,shorten=true;
  AbortSignal.timeout=ms=>{if(ms===10000&&shorten){shorten=false;return nativeTimeout(50);}return nativeTimeout(ms);};
  window.fetch=(url,options)=>{if(pending&&new URL(url,location.href).pathname.endsWith('/cedar.tsv')){pending=false;return new Promise((resolve,reject)=>{const s=options.signal;if(s.aborted)reject(s.reason);else s.addEventListener('abort',()=>reject(s.reason),{once:true});});}return nativeFetch(url,options);};
 });
 await page.goto(base);await expect(page.locator('#error')).toContainText(/timed out|timeout/i);await expect(page.locator('#run')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();
 await page.locator('#retry').click();await compared(page);await expect(page.locator('#input')).toHaveValue(refs()[0].input);expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[0].canonical));
});

test('WASM retry keeps edits and existing Reset Cedar remains an explicit reset',async({page})=>{
 await page.route('**/pkg/lifeline.wasm',r=>r.fulfill({status:503,body:'Unavailable'}));await page.goto(base);await expect(page.locator('#error')).toContainText('download failed');
 await page.locator('#input').fill(refs()[1].input);await page.unrouteAll({behavior:'wait'});await page.locator('#retry').click();await compared(page);
 expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[1].canonical));await expect(page.locator('#snap-results')).toBeHidden();await expect(page.locator('#source-compare')).toBeDisabled();
 await page.locator('#source-retry').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');expect(JSON.parse(await downloaded(page,'snap-download'))).toEqual(JSON.parse(sourceRefs()[0].canonical));
 await page.locator('#reset').click();await compared(page);await expect(page.locator('#input')).toHaveValue(refs()[0].input);expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[0].canonical));
});

test('empty draft survives retry and terminated callbacks cannot restore stale output',async({page})=>{
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__workers=[];window.Worker=class extends NativeWorker{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(data.type==='evaluate'&&!data.input.startsWith('snap-source:'))this.__synthetic=true;return super.postMessage(data,...args);}};});
 await page.goto(base);await compared(page);await page.locator('#input').fill('');await page.evaluate(()=>{const w=window.__workers.find(w=>w.__synthetic);window.__oldReply=w.onmessage;window.__oldError=w.onerror;w.onerror(new Event('error'));});
 await page.locator('#retry').click();await expect(page.locator('#error')).toBeVisible();await expect(page.locator('#input')).toHaveValue('');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'error',error:'obsolete worker'}});window.__oldError(new Event('error'));});
 await expect(page.locator('#run')).toBeEnabled();await expect(page.locator('#retry')).toBeHidden();await expect(page.locator('#error')).not.toContainText('obsolete worker');
 await page.locator('#reset').click();await compared(page);expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[0].canonical));
});

test('SNAP restart retains reverse years, ignores old callbacks and recovers malformed current output',async({page})=>{
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__workers=[];window.Worker=class extends NativeWorker{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(data.input?.startsWith('snap-source:')){this.__snap=true;this.__id=data.id;}return super.postMessage(data,...args);}};});
 await page.setViewportSize({width:390,height:844});await page.goto(base);await expect(page.locator('#snap-status')).toContainText('Official comparison ready');await compared(page);
 await page.locator('#source-start').selectOption('2025');await page.locator('#source-end').selectOption('2024');await page.locator('#source-compare').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');await page.locator('#input').fill(refs()[1].input);
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__snap);window.__oldReply=w.onmessage;window.__oldError=w.onerror;w.onerror(new Event('error'));});await expect(page.locator('#snap-results')).toBeHidden();await expect(page.locator('#snap-download')).toBeDisabled();
 await page.locator('#source-retry').focus();await page.keyboard.press('Enter');await expect(page.locator('#snap-status')).toContainText('Official comparison ready');
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'error',error:'obsolete SNAP worker'}});window.__oldError(new Event('error'));});
 await expect(page.locator('#source-start')).toHaveValue('2025');await expect(page.locator('#source-end')).toHaveValue('2024');expect(JSON.parse(await downloaded(page,'snap-download'))).toEqual(JSON.parse(sourceRefs()[1].canonical));
 await page.evaluate(()=>{const w=window.__workers.filter(w=>w.__snap).at(-1);w.onmessage({data:{type:'result',ok:true,id:w.__id,result:{}}});});await expect(page.locator('#snap-status')).toContainText('Invalid official calculation response');await expect(page.locator('#snap-results')).toBeHidden();await expect(page.locator('#snap-download')).toBeDisabled();
 await page.locator('#source-retry').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');expect(JSON.parse(await downloaded(page,'snap-download'))).toEqual(JSON.parse(sourceRefs()[1].canonical));await expect(page.locator('#input')).toHaveValue(refs()[1].input);await expect(page.locator('#results')).toBeHidden();
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('constructor failures stay explicit and both engines recover independently',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__reject=true;window.Worker=class extends NativeWorker{constructor(...args){if(window.__reject)throw Error('Worker construction blocked');super(...args);}};});
 await page.goto(base);await expect(page.locator('#error')).toContainText('Worker construction blocked');await expect(page.locator('#snap-status')).toContainText('Worker construction blocked');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#snap-results')).toBeHidden();
 await page.evaluate(()=>{window.__reject=false;});await page.locator('#source-retry').click();await expect(page.locator('#snap-status')).toContainText('Official comparison ready');await expect(page.locator('#results')).toBeHidden();await page.locator('#retry').click();await compared(page);expect(JSON.parse(await downloaded(page))).toEqual(JSON.parse(refs()[0].canonical));expect(errors).toEqual([]);
});
