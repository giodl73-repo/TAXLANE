import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
const path='/ANCHOR/';
const service=()=>readFileSync('fixtures/synthetic/cohort-service-path.fixture','utf8');
const adequacy=()=>readFileSync('fixtures/synthetic/cohort-adequacy-distribution.fixture','utf8');
const editedService=()=>service().replace('baseline.disability.accommodation_bps=current:7000','baseline.disability.accommodation_bps=current:9000');
const native=()=>JSON.parse(readFileSync('.cache/native-results.json','utf8'));
async function exported(page,id='download'){const pending=page.waitForEvent('download');await page.locator('#'+id).click();return JSON.parse(readFileSync(await(await pending).path(),'utf8'));}

for(const field of ['service','adequacy'])test(`fixture retry preserves the ${field} draft and seeds only the untouched companion`,async({page})=>{
 let fail=true;await page.route('**/ANCHOR/cohort-service-path.fixture',r=>fail?r.fulfill({status:503,body:'Unavailable'}):r.continue());
 await page.setViewportSize({width:390,height:844});await page.goto(path);
 await expect(page.locator('#status')).toContainText('Fixture load failed (503)');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#compare')).toBeDisabled();
 await expect(page.locator('#source-status')).toContainText('Official view ready');
 await page.locator('#inputs summary').click();const draft=field==='service'?editedService():adequacy().trimEnd();await page.locator('#'+field+'-input').fill(draft);
 fail=false;await page.locator('#retry').focus();await page.keyboard.press('Enter');await expect(page.locator('#status')).toContainText('Comparison ready');
 await expect(page.locator('#'+field+'-input')).toHaveValue(draft);
 await expect(page.locator('#'+(field==='service'?'adequacy':'service')+'-input')).toHaveValue(field==='service'?adequacy():service());
 const result=await exported(page);expect(result.adequacy).toEqual(JSON.parse(native().adequacy));
 if(field==='service'){expect(result.service.baseline.facets.find(f=>f.id==='disability-accommodation').observed).toBe(9000);await expect(page.locator('#service-summary')).toContainText('8 facets improved');}
 else expect(result.service).toEqual(JSON.parse(native().service));
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('WASM failure retries preserve both drafts and leave SSA restart independent',async({page})=>{
 await page.route('**/*.wasm',r=>r.abort());await page.goto(path);await expect(page.locator('#status')).toContainText('Unable to load Rust WebAssembly');
 await page.locator('#inputs summary').click();await page.locator('#service-input').fill(editedService());await page.locator('#adequacy-input').fill(adequacy().trimEnd());
 await page.unrouteAll({behavior:'wait'});await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Comparison ready');
 await expect(page.locator('#service-input')).toHaveValue(editedService());await expect(page.locator('#adequacy-input')).toHaveValue(adequacy().trimEnd());
 expect((await exported(page)).adequacy).toEqual(JSON.parse(native().adequacy));await expect(page.locator('#service-summary')).toContainText('8 facets improved');
 await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-run')).toBeDisabled();
 await page.locator('#source-retry').click();await expect(page.locator('#source-status')).toContainText('Official view ready');
 expect(await exported(page,'source-download')).toEqual(JSON.parse(JSON.parse(readFileSync('.cache/source-results.json','utf8'))[0].canonical));
});

test('empty paired drafts survive retry and terminated synthetic callbacks cannot overwrite them',async({page})=>{
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__workers=[];window.Worker=class extends NativeWorker{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(Object.hasOwn(data,'service'))this.__synthetic=true;return super.postMessage(data,...args);}};});
 await page.goto(path);await expect(page.locator('#status')).toContainText('Comparison ready');await page.locator('#inputs summary').click();
 await page.locator('#service-input').fill('');await page.locator('#adequacy-input').fill('');
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__synthetic);window.__oldReply=w.onmessage;window.__oldError=w.onerror;w.onerror(new Event('error'));});
 await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Cannot compare');
 await expect(page.locator('#service-input')).toHaveValue('');await expect(page.locator('#adequacy-input')).toHaveValue('');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'fatal',message:'obsolete worker'}});window.__oldError(new Event('error'));});
 await expect(page.locator('#status')).toContainText('Cannot compare');await expect(page.locator('#compare')).toBeEnabled();
 await page.locator('#reset').click();await expect(page.locator('#status')).toContainText('Comparison ready');const result=await exported(page);expect(result.service).toEqual(JSON.parse(native().service));expect(result.adequacy).toEqual(JSON.parse(native().adequacy));
});

test('SSA restart preserves selected payments view and ignores obsolete callbacks without touching drafts',async({page})=>{
 await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__workers=[];window.Worker=class extends NativeWorker{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(data.type==='source'){this.__official=true;this.__sourceId=data.id;}return super.postMessage(data,...args);}};});
 await page.setViewportSize({width:390,height:844});await page.goto(path);await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#status')).toContainText('Comparison ready');
 await page.locator('#source-view').selectOption('payments');await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Official view ready');
 await page.locator('#inputs summary').click();await page.locator('#service-input').fill(editedService());await page.locator('#adequacy-input').fill('');
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__official);window.__oldReply=w.onmessage;window.__oldError=w.onerror;w.onerror(new Event('error'));});
 await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();await page.locator('#source-retry').focus();await page.keyboard.press('Enter');await expect(page.locator('#source-status')).toContainText('Official view ready');
 await page.evaluate(()=>{window.__oldReply({data:{type:'ready'}});window.__oldReply({data:{type:'fatal',message:'obsolete official worker'}});window.__oldError(new Event('error'));});
 await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#source-view')).toHaveValue('payments');
 expect(await exported(page,'source-download')).toEqual(JSON.parse(JSON.parse(readFileSync('.cache/source-results.json','utf8'))[1].canonical));
 await page.evaluate(()=>{const w=window.__workers.filter(w=>w.__official).at(-1);w.onmessage({data:{type:'source-result',id:w.__sourceId,canonical:'invalid JSON'}});});
 await expect(page.locator('#source-status')).toContainText('Invalid official calculation response');await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#source-download')).toBeDisabled();
 await page.locator('#source-retry').click();await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#source-view')).toHaveValue('payments');
 expect(await exported(page,'source-download')).toEqual(JSON.parse(JSON.parse(readFileSync('.cache/source-results.json','utf8'))[1].canonical));
 await expect(page.locator('#service-input')).toHaveValue(editedService());await expect(page.locator('#adequacy-input')).toHaveValue('');await expect(page.locator('#results')).toBeHidden();
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
});

test('constructor failures stay explicit and both workbenches recover independently',async({page})=>{
 const errors=[];page.on('pageerror',error=>errors.push(error.message));await page.addInitScript(()=>{const NativeWorker=window.Worker;window.__reject=true;window.Worker=class extends NativeWorker{constructor(...args){if(window.__reject)throw Error('Worker construction blocked');super(...args);}};});
 await page.goto(path);await expect(page.locator('#status')).toContainText('Worker construction blocked');await expect(page.locator('#source-status')).toContainText('Worker construction blocked');
 await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#source-results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();await expect(page.locator('#source-download')).toBeDisabled();
 await page.evaluate(()=>{window.__reject=false;});await page.locator('#source-retry').click();await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#results')).toBeHidden();
 await page.locator('#retry').click();await expect(page.locator('#status')).toContainText('Comparison ready');const result=await exported(page);expect(result.service).toEqual(JSON.parse(native().service));expect(result.adequacy).toEqual(JSON.parse(native().adequacy));expect(errors).toEqual([]);
});


for(const field of ['service','adequacy'])test(`editing ${field} during initialization keeps the loading deadline and retries native results`,async({page})=>{

 await page.addInitScript(()=>{
  const NativeWorker=window.Worker,nativeTimer=window.setTimeout.bind(window);window.__stallMain=true;window.__mainLoading=false;
  window.Worker=class extends NativeWorker{
   constructor(...args){super(...args);this.__main=new Error().stack.includes('/app.js');}
   set onmessage(handler){super.onmessage=event=>{if(this.__main&&window.__stallMain)return;handler(event);};}
  };
  window.setTimeout=(fn,ms,...args)=>{if(window.__stallMain&&ms===15000&&new Error().stack.includes('/app.js')){window.__mainLoading=true;return nativeTimer(fn,2000,...args);}return nativeTimer(fn,ms,...args);};
 });
 await page.goto(path);await page.waitForFunction(()=>window.__mainLoading);await page.locator('#inputs summary').click();
 const draft=(field==='service'?service():adequacy()).trimEnd();await page.locator('#'+field+'-input').fill(draft);

 await expect(page.locator('#status')).toContainText('WebAssembly loading timed out');
 await expect(page.locator('#compare')).toBeDisabled();await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
 await page.evaluate(()=>{window.__stallMain=false;});await page.locator('#retry').focus();await page.keyboard.press('Enter');
 await expect(page.locator('#status')).toContainText('Comparison ready');
 await expect(page.locator('#'+field+'-input')).toHaveValue(draft);const result=await exported(page);expect(result.service).toEqual(JSON.parse(native().service));expect(result.adequacy).toEqual(JSON.parse(native().adequacy));
});
