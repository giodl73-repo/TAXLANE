import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import config from '../../web/config.js';
const path=`/${config.brand}/`;
async function ready(page){await page.goto(path);await expect(page.getByRole('status')).toContainText('Comparison ready');}

test('actual WASM matches native canonical bytes for reset, adverse and edited inputs',async({page})=>{
 await ready(page);const refs=JSON.parse(readFileSync('.cache/native-results.json','utf8'));
 const actual=await page.evaluate(async({refs})=>new Promise((resolve,reject)=>{
  const worker=new Worker('./worker.js',{type:'module'});const output=[];
  const timer=setTimeout(()=>{worker.terminate();reject(Error('parity timeout'));},10000);
  worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(Error('parity worker failed'));};
  worker.onmessage=({data})=>{if(data.type==='ready')worker.postMessage({type:'evaluate',id:0,input:refs[0].input});else if(data.ok){output.push(data.canonical);if(output.length===refs.length){clearTimeout(timer);worker.terminate();resolve(output);}else worker.postMessage({type:'evaluate',id:output.length,input:refs[output.length].input});}else{clearTimeout(timer);worker.terminate();reject(Error(data.error));}};
  worker.postMessage({type:'init'});
 }),{refs});expect(actual).toEqual(refs.map(ref=>ref.canonical));
 await expect(page.locator('#metric-rows tr')).toHaveCount(config.metrics.length);
 const baseline=JSON.parse(refs[0].canonical);await expect(page.locator('#input-rows tr')).toHaveCount(baseline.rows.length);
});

test('adverse constraints and valid edits remain separate; downloads and reset work',async({page})=>{
 await ready(page);await page.getByRole('button',{name:'Try adverse constraint'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');
 await expect(page.locator('#metric-rows')).toContainText('Changed from reset example');
 const [download]=await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name:'Download results JSON'}).click()]);
 const result=JSON.parse(readFileSync(await download.path(),'utf8'));expect(result.synthetic).toBe(true);expect(result.current.authority.individual_decision).toBe(false);expect(result.current.analysis).not.toEqual(result.baseline.analysis);
 await page.locator('#editor summary').click();const refs=JSON.parse(readFileSync('.cache/native-results.json','utf8'));await page.locator('#input').fill(refs[2].input);
 await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();await page.getByRole('button',{name:'Compare example'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');await expect(page.locator('#metric-rows')).toContainText('Changed from reset example');
 await page.getByRole('button',{name:'Reset example'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');await expect(page.locator('#metric-rows')).not.toContainText('Changed from reset example');
});

test('invalid, missing, zero and oversized evidence fail closed and recover',async({page})=>{
 await ready(page);await page.locator('#editor summary').click();
 for(const input of ['person_name=Example','x'.repeat(65537)]){await page.locator('#input').fill(input);await page.getByRole('button',{name:'Compare example'}).click();await expect(page.getByRole('status')).toContainText(input.length>65536?'exceeds 64 KiB':'Cannot compare');await expect(page.locator('#results')).toBeHidden();}
 const refs=JSON.parse(readFileSync('.cache/native-results.json','utf8'));const lines=refs[0].input.split('\n');const row=lines.find(line=>line&&!line.startsWith('#')&&!line.includes(config.name==='covenant'?'stage\t':config.name==='envoy'?'portfolio\t':'segment\t'));
 const fields=row.split('\t');fields[1]='missing';await page.locator('#input').fill(refs[0].input.replace(row,fields.join('\t')));await page.getByRole('button',{name:'Compare example'}).click();await expect(page.getByRole('status')).toContainText('Cannot compare');
 const zero=lines.map(line=>{if(!line||line.startsWith('#')||line.startsWith('stage\t')||line.startsWith('portfolio\t')||line.startsWith('segment\t'))return line;const fields=line.split('\t');fields[1]='0';if(config.name!=='tribunal')fields[2]='0';return fields.join('\t');}).join('\n');
 await page.locator('#input').fill(zero);await page.getByRole('button',{name:'Compare example'}).click();await expect(page.getByRole('status')).toContainText('Cannot compare');
 await page.getByRole('button',{name:'Reset example'}).click();await expect(page.getByRole('status')).toContainText('Comparison ready');
});

test('loading and WASM failure are explicit',async({page})=>{
 await page.route('**/*.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.abort();});await page.goto(path);await expect(page.getByRole('status')).toContainText('Loading Rust');await expect(page.getByRole('status')).toContainText('Unable to load Rust WebAssembly');await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#compare')).toBeDisabled();
});

test('keyboard, mobile and all artifact links work under the project prefix',async({page})=>{
 const errors=[];page.on('pageerror',error=>errors.push(error.message));await page.setViewportSize({width:390,height:844});await ready(page);await page.locator('#compare').focus();await page.keyboard.press('Tab');await expect(page.locator('#reset')).toBeFocused();await page.keyboard.press('Enter');await expect(page.getByRole('status')).toContainText('Comparison ready');expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 for(const file of [`pkg/${config.name}.wasm`,'example.tsv','adverse.tsv','LICENSE','provenance.json'])expect((await page.request.get(path+file)).ok()).toBe(true);
 await expect(page.locator('#taxlane')).toHaveAttribute('href',`https://giodl73-repo.github.io/TAXLANE/#evidence-${config.lane}`);expect(errors).toEqual([]);
});
