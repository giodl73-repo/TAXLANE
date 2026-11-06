import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
const hash=b=>createHash('sha256').update(b).digest('hex');
async function ready(page){await page.goto('/ANCHOR/');await expect(page.locator('#status')).toContainText('Comparison ready');await expect(page.locator('#source-status')).toContainText('Official view ready');}
async function download(page,id){const pending=page.waitForEvent('download');await page.locator('#'+id).click();return readFileSync(await(await pending).path());}

test('exact native exports remain distinct from the original combined and SSA exports',async({page})=>{
 await ready(page);const native=JSON.parse(readFileSync('.cache/native-results.json','utf8')),source=JSON.parse(readFileSync('.cache/source-results.json','utf8'));
 for(const kind of ['service','adequacy']){expect((await download(page,kind+'-native-download')).toString()).toBe(native[kind]);expect(await page.locator('#'+kind+'-native').textContent()).toBe(native[kind]);}
 const pretty=JSON.stringify({synthetic:true,service:JSON.parse(native.service),adequacy:JSON.parse(native.adequacy)},null,2);expect((await download(page,'download')).toString()).toBe(pretty);
 for(const ref of source){await page.locator('#source-view').selectOption(ref.input.split(':')[1]);await expect(page.locator('#source-native-download')).toBeDisabled();await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Official view ready');expect((await download(page,'source-native-download')).toString()).toBe(ref.canonical);expect((await download(page,'source-download')).toString()).toBe(JSON.stringify(JSON.parse(ref.canonical),null,2));}
 await page.locator('#inputs summary').click();await page.locator('#service-input').fill('');for(const id of ['download','service-native-download','adequacy-native-download'])await expect(page.locator('#'+id)).toBeDisabled();
});

test('Stop and keyboard Retry retain paired drafts and leave selected SSA work independent',async({page})=>{
 await ready(page);await page.locator('#inputs summary').click();const draft=(await page.locator('#service-input').inputValue()).replace('current:7000','current:9000');await page.locator('#service-input').fill(draft);await page.locator('#adequacy-input').fill('');
 await page.locator('#stop').focus();await page.keyboard.press('Enter');await expect(page.locator('#status')).toContainText('Comparison stopped');await expect(page.locator('#source-status')).toContainText('Official view ready');
 await page.locator('#retry').focus();await page.keyboard.press('Enter');await expect(page.locator('#status')).toContainText('Cannot compare');await expect(page.locator('#service-input')).toHaveValue(draft);await expect(page.locator('#adequacy-input')).toHaveValue('');
 await page.locator('#source-view').selectOption('payments');await page.locator('#source-run').click();await expect(page.locator('#source-status')).toContainText('Official view ready');await page.locator('#source-stop').click();await expect(page.locator('#source-native-download')).toBeDisabled();await expect(page.locator('#source-results')).toBeHidden();await page.locator('#source-retry').focus();await page.keyboard.press('Enter');await expect(page.locator('#source-status')).toContainText('Official view ready');await expect(page.locator('#source-view')).toHaveValue('payments');await expect(page.locator('#adequacy-input')).toHaveValue('');
});

test('duplicate readiness cannot clear a changed draft or replace the selected result',async({page})=>{
 await page.addInitScript(()=>{const Native=window.Worker;window.__workers=[];window.Worker=class extends Native{constructor(...args){super(...args);window.__workers.push(this);}postMessage(data,...args){if(Object.hasOwn(data,'service'))this.__synthetic=true;if(data.type==='source')this.__source=true;return super.postMessage(data,...args);}};});
 await ready(page);await page.locator('#inputs summary').click();await page.locator('#service-input').fill('');await page.evaluate(()=>{for(const w of window.__workers)w.onmessage({data:{type:'ready'}});});await expect(page.locator('#status')).toContainText('Inputs changed');await expect(page.locator('#download')).toBeDisabled();await expect(page.locator('#source-status')).toContainText('Official view ready');
});

test('all public files bind to one source revision and expose only approved delivery and legal additions',async({page})=>{
 await ready(page);const root='/ANCHOR/',response=await page.request.get(root+'BUILD-MANIFEST.json'),manifest=await response.json();expect(manifest.schema).toBe('anchor.pages-build.v1');expect(manifest.source_release.access).toContain('private');expect(manifest.source_release.files).toHaveLength(7);
 const allowed=['.nojekyll','index.html','app.js','source.js','worker.js','style.css','cohort-service-path.fixture','cohort-adequacy-distribution.fixture','ssa/highlights.html.txt','ssa/custody.json','ssa/SOURCE-NOTICE.txt','ssa/admitted.fixture','LICENSE','THIRD-PARTY-LICENSES.txt','CARGO-NOTICES.txt','COMPONENT-NOTICES.txt','RUST-RUNTIME-NOTICES.html','native-examples.ndjson','provenance.json','build.html',...['anchor_web.js','anchor_web_bg.wasm','anchor_web.d.ts','anchor_web_bg.wasm.d.ts'].map(n=>'pkg/'+n),...['app.js','source.js','worker.js','style.css',...['anchor_web.js','anchor_web_bg.wasm','anchor_web.d.ts','anchor_web_bg.wasm.d.ts'].map(n=>'pkg/'+n)].map(n=>manifest.runtime+'/'+n)];
 expect(manifest.files.map(f=>f.path).sort()).toEqual(allowed.sort());
 for(const file of manifest.files){const r=await page.request.get(root+file.path),b=await r.body();expect(r.ok()).toBe(true);expect(b.length).toBe(file.bytes);expect(hash(b)).toBe(file.sha256);}
 const examples=(await(await page.request.get(root+'native-examples.ndjson')).text()).trimEnd().split('\n').map(JSON.parse);expect(examples).toHaveLength(5);const refs=JSON.parse(readFileSync('.cache/native-results.json','utf8'));for(const kind of ['service','adequacy'])expect(examples.find(e=>e.kind===kind).canonical).toBe(refs[kind]);
 for(const file of ['source.tar.xz','receiver.zip','SOURCE-MANIFEST.json','cargo-inputs/inputs.zip','crates/anchor-web/src/lib.rs'])expect((await page.request.get(root+file)).status()).toBe(404);
});

test('noJS guide labels private full source and checksums without mobile overflow',async({browser,baseURL})=>{
 const context=await browser.newContext({baseURL,javaScriptEnabled:false,viewport:{width:390,height:844}}),page=await context.newPage();try{
 await page.goto('/ANCHOR/build.html');await expect(page.locator('h1')).toContainText('Rebuild');await expect(page.locator('#source-download')).toContainText('private; authorized access required');await expect(page.locator('#receiver-download')).toContainText('private; authorized access required');await expect(page.locator('body')).toContainText('wasm-bindgen 0.2.127');await expect(page.locator('body')).toContainText('361 original files');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 }finally{await context.close();}
});
