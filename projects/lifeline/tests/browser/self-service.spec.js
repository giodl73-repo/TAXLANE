import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
const base='/LIFELINE/';
const pathRefs=()=>JSON.parse(readFileSync('.cache/path-native-results.json','utf8'));
const snapRefs=()=>JSON.parse(readFileSync('.cache/source-results.json','utf8'));
async function download(page,id){const next=page.waitForEvent('download');await page.locator('#'+id).click();const file=await next;return {name:file.suggestedFilename(),text:readFileSync(await file.path(),'utf8')};}
async function ready(page){await page.goto(base);await expect(page.locator('#download-canonical')).toBeEnabled();await expect(page.locator('#source-download-canonical')).toBeEnabled();}
async function track(page){await page.addInitScript(()=>{const Native=window.Worker;window.__workers=[];window.Worker=class extends Native{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(data.type==='evaluate'){this.__id=data.id;this.__kind=data.input.startsWith('snap-source:')?'snap':'path';}return super.postMessage(data,...args);}};});}

test('exact native inspection and downloads preserve both Rust strings and legacy formats',async({page})=>{
 await ready(page);
 for(const [kind,button,raw,expected,name,old]of [['path','download-canonical','raw-path-json',pathRefs()[0].canonical,'lifeline-resource-path-native.json','download'],['snap','source-download-canonical','raw-source-json',snapRefs()[0].canonical,'lifeline-snap-2024-2025-native.json','snap-download']]){
  expect(await page.locator('#'+raw).textContent()).toBe(expected);
  const file=await download(page,button);expect(file.name).toBe(name);expect(file.text).toBe(expected);
  expect((await download(page,old)).text).toBe(JSON.stringify(JSON.parse(expected),null,2));
 }
 await page.locator('#input').fill(pathRefs()[1].input);
 await expect(page.locator('#raw-path')).toBeHidden();await expect(page.locator('#raw-path-json')).toHaveText('');await expect(page.locator('#download-canonical')).toBeDisabled();
 await expect(page.locator('#source-download-canonical')).toBeEnabled();
 await page.locator('#run').click();await expect(page.locator('#download-canonical')).toBeEnabled();expect((await download(page,'download-canonical')).text).toBe(pathRefs()[1].canonical);
});

test('keyboard Stop retires only the household worker and Retry keeps its exact draft',async({page})=>{
 await track(page);await ready(page);await page.locator('#input').fill(pathRefs()[1].input);await page.locator('#run').click();await expect(page.locator('#download-canonical')).toBeEnabled();
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='path');window.__reply=w.onmessage;window.__error=w.onerror;window.__oldId=w.__id;});
 await page.locator('#stop').focus();await page.keyboard.press('Enter');await expect(page.locator('#status')).toContainText('stopped');
 await expect(page.locator('#raw-path-json')).toHaveText('');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download-canonical')).toBeDisabled();
 expect((await download(page,'source-download')).text).toBe(pathRefs()[1].input);await expect(page.locator('#snap-results')).toBeVisible();
 await page.evaluate(()=>{window.__reply({data:{type:'ready'}});window.__reply({data:{type:'result',id:window.__oldId,ok:true,result:{}}});window.__error(new Event('error'));});
 await expect(page.locator('#results')).toBeHidden();await page.locator('#retry').click();await expect(page.locator('#download-canonical')).toBeEnabled();expect((await download(page,'download-canonical')).text).toBe(pathRefs()[1].canonical);
});

test('official Stop retains reverse selections and cannot disturb the household draft',async({page})=>{
 await track(page);await ready(page);await page.locator('#source-start').selectOption('2025');await page.locator('#source-end').selectOption('2024');await page.locator('#source-compare').click();await expect(page.locator('#source-download-canonical')).toBeEnabled();
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='snap');window.__reply=w.onmessage;window.__id=w.__id;});
 await page.locator('#source-stop').focus();await page.keyboard.press('Enter');await expect(page.locator('#snap-status')).toContainText('stopped');await expect(page.locator('#raw-source-json')).toHaveText('');await expect(page.locator('#source-download-canonical')).toBeDisabled();
 await expect(page.locator('#largest')).toHaveText('$2,000');await expect(page.locator('#download-canonical')).toBeEnabled();
 await page.evaluate(()=>window.__reply({data:{type:'ready'}}));await expect(page.locator('#snap-results')).toBeHidden();
 await page.locator('#source-retry').click();await expect(page.locator('#source-download-canonical')).toBeEnabled();expect((await download(page,'source-download-canonical')).text).toBe(snapRefs()[1].canonical);
 await expect(page.locator('#source-start')).toHaveValue('2025');await expect(page.locator('#source-end')).toHaveValue('2024');
});

test('duplicate ready and stale errors cannot calculate or replace unsubmitted input',async({page})=>{
 await track(page);await ready(page);await page.locator('#input').fill(pathRefs()[1].input);
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='path');w.onmessage({data:{type:'ready'}});w.onmessage({data:{type:'error',id:w.__id,error:'obsolete'}});});
 await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#raw-path-json')).toHaveText('');await expect(page.locator('#download-canonical')).toBeDisabled();
 await page.locator('#run').click();await expect(page.locator('#download-canonical')).toBeEnabled();expect((await download(page,'download-canonical')).text).toBe(pathRefs()[1].canonical);
});

test('injected current fatal bridge errors retire only their pane while stale fatal errors are ignored',async({page})=>{
 await track(page);await ready(page);
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='path');w.onmessage({data:{type:'error',id:w.__id-1,fatal:true,error:'obsolete injected fatal'}});});
 await expect(page.locator('#download-canonical')).toBeEnabled();
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='path');w.onmessage({data:{type:'error',id:w.__id,fatal:true,error:'current injected fatal'}});});
 await expect(page.locator('#error')).toContainText('Rust worker failed');await expect(page.locator('#download-canonical')).toBeDisabled();await expect(page.locator('#raw-path-json')).toHaveText('');await expect(page.locator('#source-download-canonical')).toBeEnabled();
 await page.locator('#retry').click();await expect(page.locator('#download-canonical')).toBeEnabled();
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='snap');w.onmessage({data:{type:'error',id:w.__id-1,fatal:true,error:'obsolete injected fatal'}});});
 await expect(page.locator('#source-download-canonical')).toBeEnabled();
 await page.evaluate(()=>{const w=window.__workers.find(w=>w.__kind==='snap');w.onmessage({data:{type:'error',id:w.__id,fatal:true,error:'current injected fatal'}});});
 await expect(page.locator('#snap-status')).toContainText('Rust worker failed');await expect(page.locator('#source-download-canonical')).toBeDisabled();await expect(page.locator('#raw-source-json')).toHaveText('');await expect(page.locator('#download-canonical')).toBeEnabled();
 await page.locator('#source-retry').click();await expect(page.locator('#source-download-canonical')).toBeEnabled();expect((await download(page,'source-download-canonical')).text).toBe(snapRefs()[0].canonical);
});

test('bounded calculation failure clears exact exports and Retry preserves inputs in both panes',async({page})=>{
 await page.addInitScript(()=>{const Native=window.Worker,timer=window.setTimeout.bind(window);window.__stall='';window.Worker=class extends Native{postMessage(data,...args){if(data.type==='evaluate'&&window.__stall===(data.input.startsWith('snap-source:')?'snap':'path'))return;return super.postMessage(data,...args);}};window.setTimeout=(fn,ms,...args)=>timer(fn,window.__stall&&ms===10000?100:ms,...args);});
 await ready(page);await page.locator('#input').fill(pathRefs()[1].input);await page.evaluate(()=>window.__stall='path');await page.locator('#run').click();await expect(page.locator('#error')).toContainText('Calculation timed out');await expect(page.locator('#download-canonical')).toBeDisabled();
 await page.evaluate(()=>window.__stall='');await page.locator('#retry').click();await expect(page.locator('#download-canonical')).toBeEnabled();expect((await download(page,'download-canonical')).text).toBe(pathRefs()[1].canonical);
 await page.locator('#source-start').selectOption('2025');await page.locator('#source-end').selectOption('2024');await page.evaluate(()=>window.__stall='snap');await page.locator('#source-compare').click();await expect(page.locator('#snap-status')).toContainText('timed out');await expect(page.locator('#raw-source-json')).toHaveText('');
 await page.evaluate(()=>window.__stall='');await page.locator('#source-retry').click();await expect(page.locator('#source-download-canonical')).toBeEnabled();expect((await download(page,'source-download-canonical')).text).toBe(snapRefs()[1].canonical);
});

test('no-JavaScript guide distinguishes public runtime from authenticated complete source',async({browser,baseURL})=>{
 const context=await browser.newContext({baseURL,javaScriptEnabled:false,viewport:{width:390,height:844}});const page=await context.newPage();
 try{await page.goto(base+'build.html');const manifest=await(await page.request.get(base+'BUILD-MANIFEST.json')).json();expect(manifest.schema).toBe('lifeline.pages-build.v1');expect(manifest.source_release.access).toContain('private');
  await expect(page.locator('#private-source-release')).toHaveAttribute('href',`https://github.com/giodl73-repo/LIFELINE/releases/tag/source-${manifest.commit}`);
  await expect(page.locator('#private-source-release')).toContainText('authorized access');await expect(page.locator('main')).toContainText('without installation');
  await expect(page.locator('#source-download')).toHaveAttribute('href',manifest.source_release.base_url+'source.tar.xz');await expect(page.locator('#source-download')).toContainText('authorized access');
  await expect(page.locator('#receiver-download')).toHaveAttribute('href',manifest.source_release.base_url+'receiver.zip');await expect(page.locator('#receiver-download')).toContainText('authorized access');
  expect(manifest.files.every(f=>!/(source\.tar|receiver\.zip|\.whl|SOURCE-MANIFEST|\/src\/|research\/)/.test(f.path))).toBe(true);
  for(const name of ['LICENSE','PYTHON-NOTICES.txt','COMPONENT-NOTICES.txt','RUST-RUNTIME-NOTICES.html'])expect((await page.request.get(base+name)).ok()).toBe(true);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 }finally{await context.close();}
});

test('actual worker matches all five published native examples from the versioned runtime',async({page})=>{
 await ready(page);const actual=await page.evaluate(async()=>{const manifest=await(await fetch('BUILD-MANIFEST.json')).json();const rows=(await(await fetch('native-examples.ndjson')).text()).trim().split('\n').map(JSON.parse);return await new Promise((resolve,reject)=>{const worker=new Worker(manifest.runtime+'/worker.js',{type:'module'});const results=[];let index=0;const timer=setTimeout(()=>{worker.terminate();reject(Error('Example deadline'));},10000);worker.onerror=()=>reject(Error('Worker failure'));worker.onmessage=({data})=>{if(data.type==='ready'){worker.postMessage({type:'evaluate',id:index,input:rows[index].input});return;}if(!data.ok||data.id!==index){clearTimeout(timer);worker.terminate();reject(Error('Invalid native response'));return;}results.push({native:rows[index].canonical,wasm:data.canonical});if(++index===rows.length){clearTimeout(timer);worker.terminate();resolve(results);}else worker.postMessage({type:'evaluate',id:index,input:rows[index].input});};worker.postMessage({type:'init'});});});expect(actual).toHaveLength(5);for(const row of actual)expect(row.wasm).toBe(row.native);
});
