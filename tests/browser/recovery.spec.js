import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
const path='/ENVOY/';
const refs=()=>JSON.parse(readFileSync('.cache/native-results.json','utf8'));
async function exported(page){const pending=page.waitForEvent('download');await page.locator('#download').click();return JSON.parse(readFileSync(await(await pending).path(),'utf8'));}

test('retry a failed example download by keyboard without losing an edited draft',async({page})=>{
 let fail=true;
 await page.route('**/ENVOY/example.tsv',route=>fail?route.fulfill({status:503,body:'Unavailable'}):route.continue());
 await page.setViewportSize({width:390,height:844});await page.goto(path);
 await expect(page.locator('#status')).toContainText('Example download failed (503)');
 await expect(page.locator('#compare')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();
 await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await page.locator('#editor summary').click();await page.locator('#input').fill(refs()[2].input);fail=false;
 await page.locator('#retry').focus();await page.keyboard.press('Enter');
 await expect(page.locator('#status')).toContainText('Comparison ready');await expect(page.locator('#retry')).toBeHidden();
 await expect(page.locator('#input')).toHaveValue(refs()[2].input);
 expect((await exported(page)).current).toEqual(JSON.parse(refs()[2].canonical));
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('regional restart retains empty historical selection and ignores old errors and replies',async({page})=>{
 await page.addInitScript(()=>{
  const NativeWorker=window.Worker;window.__regionalWorkers=[];
  window.Worker=class extends NativeWorker{
   constructor(...args){super(...args);window.__regionalWorkers.push(this);}
   postMessage(data,...args){if(data.input?.startsWith('regional-source:'))this.__regional=true;return super.postMessage(data,...args);}
  };
 });
 await page.setViewportSize({width:390,height:844});await page.goto(path);
 await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await expect(page.locator('#status')).toContainText('Comparison ready');
 await page.locator('#regional-vintage').selectOption('historical');
 await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await page.locator('#regional-empty').click();await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await page.locator('#editor summary').click();await page.locator('#input').fill(refs()[2].input);
 await page.evaluate(()=>{const w=window.__regionalWorkers.find(w=>w.__regional);window.__oldRegionalReply=w.onmessage;window.__oldRegionalError=w.onerror;w.onerror(new Event('error'));});
 await expect(page.locator('#regional-results')).toBeHidden();await expect(page.locator('#regional-download')).toBeDisabled();
 await page.locator('#regional-restart').focus();await page.keyboard.press('Enter');
 await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await page.evaluate(()=>{window.__oldRegionalReply({data:{type:'ready'}});window.__oldRegionalReply({data:{type:'error',error:'obsolete regional error'}});window.__oldRegionalError(new Event('error'));});
 await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await expect(page.locator('#regional-vintage')).toHaveValue('historical');
 await expect(page.locator('#regional-choices input:checked')).toHaveCount(0);
 const pending=page.waitForEvent('download');await page.locator('#regional-download').click();
 expect(JSON.parse(readFileSync(await(await pending).path(),'utf8'))).toEqual(JSON.parse(JSON.parse(readFileSync('.cache/regional-native-results.json','utf8'))[3].canonical));
 await expect(page.locator('#input')).toHaveValue(refs()[2].input);await expect(page.locator('#results')).toBeHidden();
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('worker construction failures remain explicit and both workbenches can recover',async({page})=>{
 const errors=[];page.on('pageerror',error=>errors.push(error.message));
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__rejectWorkers=true;window.Worker=class extends NativeWorker{constructor(...args){if(window.__rejectWorkers)throw Error('Worker construction blocked');super(...args);}};});
 await page.goto(path);await expect(page.locator('#status')).toContainText('Worker construction blocked');
 await expect(page.locator('#regional-status')).toContainText('Worker construction blocked');
 await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#regional-results')).toBeHidden();
 await expect(page.locator('#download')).toBeDisabled();await expect(page.locator('#regional-download')).toBeDisabled();
 await expect(page.locator('#retry')).toBeVisible();await expect(page.locator('#regional-restart')).toBeEnabled();
 await page.evaluate(()=>{window.__rejectWorkers=false;});await page.locator('#regional-restart').click();
 await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 await expect(page.locator('#results')).toBeHidden();await page.locator('#retry').click();
 await expect(page.locator('#status')).toContainText('Comparison ready');
 expect((await exported(page)).current).toEqual(JSON.parse(refs()[0].canonical));expect(errors).toEqual([]);
});

test('retry an unavailable WASM engine in place using the same edited Rust result',async({page})=>{
 await page.route('**/*.wasm',route=>route.abort());await page.goto(path);
 await expect(page.locator('#status')).toContainText('Unable to load Rust WebAssembly');
 await expect(page.locator('#download')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();
 await page.locator('#editor summary').click();await page.locator('#input').fill(refs()[2].input);
 await page.unrouteAll({behavior:'wait'});await page.locator('#retry').click();
 await expect(page.locator('#status')).toContainText('Comparison ready');
 expect((await exported(page)).current).toEqual(JSON.parse(refs()[2].canonical));
 // Retrying the synthetic comparison does not silently restart its independent source explorer.
 await expect(page.locator('#regional-results')).toBeHidden();await expect(page.locator('#regional-apply')).toBeDisabled();
 await page.locator('#regional-restart').click();await expect(page.locator('#regional-status')).toContainText('Regional selection ready');
 const pending=page.waitForEvent('download');await page.locator('#regional-download').click();
 const source=JSON.parse(readFileSync(await(await pending).path(),'utf8'));
 const sourceRefs=JSON.parse(readFileSync('.cache/regional-native-results.json','utf8'));
 expect(source).toEqual(JSON.parse(sourceRefs[4].canonical));
});

test('retry preserves an empty draft and ignores replies from the terminated worker',async({page})=>{
 await page.addInitScript(()=>{
  const NativeWorker=window.Worker;window.__recoveryWorkers=[];
  window.Worker=class extends NativeWorker{
   constructor(...args){super(...args);window.__recoveryWorkers.push(this);}
   postMessage(data,...args){if(data.baseline!==undefined)this.__synthetic=true;return super.postMessage(data,...args);}
  };
 });
 await page.goto(path);await expect(page.locator('#status')).toContainText('Comparison ready');
 await page.locator('#editor summary').click();await page.locator('#input').fill('');
 await page.evaluate(()=>{const w=window.__recoveryWorkers.find(w=>w.__synthetic);window.__oldReply=w.onmessage;w.onerror(new Event('error'));});
 await expect(page.locator('#status')).toContainText('Unable to start Rust WebAssembly');
 await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Cannot compare');
 await expect(page.locator('#input')).toHaveValue('');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'error',error:'obsolete worker error'}});});
 await expect(page.locator('#status')).toContainText('Cannot compare');await expect(page.locator('#compare')).toBeEnabled();
 await page.locator('#reset').click();await expect(page.locator('#status')).toContainText('Comparison ready');
 expect((await exported(page)).current).toEqual(JSON.parse(refs()[0].canonical));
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
 await page.goto(path);await page.waitForFunction(()=>window.__mainLoading);await page.locator('#editor summary').click();
 const draft=refs()[2].input;await page.locator('#input').fill(draft);

 await expect(page.locator('#status')).toContainText('WebAssembly loading timed out');
 await expect(page.locator('#compare')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__stallMain=false;});await page.locator('#retry').focus();await page.keyboard.press('Enter');
 await expect(page.locator('#status')).toContainText('Comparison ready');
 await expect(page.locator('#input')).toHaveValue(draft);
 expect((await exported(page)).current).toEqual(JSON.parse(refs()[2].canonical));
});
