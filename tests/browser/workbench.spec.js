import {test,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';

async function ready(page) {
  await page.goto('/ANCHOR/');
  await expect(page.getByRole('status')).toContainText('Comparison ready');
}

test('executing WASM returns byte-identical native JSON for both fixtures',async({page})=>{
  await ready(page);
  const expected=JSON.parse(readFileSync('.cache/native-results.json','utf8'));
  const actual=await page.evaluate(async()=>{
    const [service,adequacy]=await Promise.all(['cohort-service-path.fixture','cohort-adequacy-distribution.fixture'].map(path=>fetch(path).then(r=>r.text())));
    return new Promise((resolve,reject)=>{
      const worker=new Worker('./worker.js',{type:'module'});
      const timer=setTimeout(()=>{worker.terminate();reject(new Error('parity worker timeout'));},10000);
      worker.onerror=()=>{clearTimeout(timer);worker.terminate();reject(new Error('parity worker failed'));};
      worker.onmessage=({data})=>{
        if(data.type==='ready') worker.postMessage({id:1,service,adequacy});
        else {clearTimeout(timer);worker.terminate();data.type==='result'?resolve({service:data.service,adequacy:data.adequacy}):reject(new Error(data.message));}
      };
    });
  });
  expect(actual).toEqual(expected);
  await expect(page.locator('#service-rows tr')).toHaveCount(11);
  await expect(page.locator('#distribution-rows tr')).toHaveCount(6);
  await expect(page.locator('#cohorts tbody tr')).toHaveCount(18);
  await expect(page.locator('#service-summary')).toContainText('9 facets improved');
  await expect(page.locator('#adequacy-summary')).toContainText('0 adequacy observations changed');
});

test('held/null evidence stays visible, download retains it, edits clear stale results',async({page})=>{
  await ready(page);
  await page.getByRole('button',{name:'Try missing evidence'}).click();
  await expect(page.getByRole('status')).toContainText('Comparison ready');
  await expect(page.locator('#service-rows')).toContainText('No observation');
  await expect(page.locator('#service-rows')).toContainText('Evidence: stale');
  await expect(page.locator('#distribution-rows tr').first()).toContainText('25,000');
  const [download]=await Promise.all([page.waitForEvent('download'),page.getByRole('button',{name:'Download results JSON'}).click()]);
  const json=JSON.parse(readFileSync(await download.path(),'utf8'));
  expect(json.service.baseline.facets.find(f=>f.id==='disability-accommodation').observed).toBeNull();
  expect(json.adequacy.facet_distribution[0].held_population).toBe(25000);
  await page.locator('#inputs summary').click();
  await page.locator('#service-input').fill('person_name=Example');
  await expect(page.locator('#results')).toBeHidden();
  await expect(page.locator('#download')).toBeDisabled();
  await page.getByRole('button',{name:'Compare examples'}).click();
  await expect(page.getByRole('status')).toContainText('Cannot compare');
  await page.getByRole('button',{name:'Reset examples'}).click();
  await expect(page.getByRole('status')).toContainText('Comparison ready');
});

test('service-only adequacy changes and oversized input fail without old results',async({page})=>{
  await ready(page);
  await page.locator('#inputs summary').click();
  const original=await page.locator('#adequacy-input').inputValue();
  await page.locator('#adequacy-input').fill(original.replace('service_only.poverty-protection=current:8500','service_only.poverty-protection=current:9000'));
  await page.getByRole('button',{name:'Compare examples'}).click();
  await expect(page.getByRole('status')).toContainText('service-only comparator changed adequacy');
  await expect(page.locator('#results')).toBeHidden();
  await page.locator('#adequacy-input').fill('x'.repeat(65537));
  await page.getByRole('button',{name:'Compare examples'}).click();
  await expect(page.getByRole('status')).toContainText('exceeds 64 KiB');
});

test('valid edited service evidence changes Rust results while adequacy stays separate',async({page})=>{
  await ready(page);
  await page.locator('#inputs summary').click();
  const original=await page.locator('#service-input').inputValue();
  await page.locator('#service-input').fill(original.replace('baseline.disability.accommodation_bps=current:7000','baseline.disability.accommodation_bps=current:9000'));
  await page.getByRole('button',{name:'Compare examples'}).click();
  await expect(page.getByRole('status')).toContainText('Comparison ready');
  await expect(page.locator('#service-summary')).toContainText('8 facets improved');
  await expect(page.locator('#adequacy-summary')).toContainText('0 adequacy observations changed');
});

test('loading and worker failure are explicit',async({page})=>{
  await page.route('**/*.wasm',async route=>{await new Promise(resolve=>setTimeout(resolve,400));await route.abort();});
  await page.goto('/ANCHOR/');
  await expect(page.getByRole('status')).toContainText('Loading Rust');
  await expect(page.getByRole('status')).toContainText('Unable to load Rust WebAssembly');
  await expect(page.locator('#results')).toBeHidden();
  await expect(page.locator('#compare')).toBeDisabled();
});

test('keyboard, narrow screen, source and artifact links under project prefix',async({page})=>{
  const errors=[];page.on('pageerror',error=>errors.push(error.message));
  await page.setViewportSize({width:390,height:844});
  await ready(page);
  await page.locator('#compare').focus();await page.keyboard.press('Tab');await expect(page.locator('#reset')).toBeFocused();await page.keyboard.press('Enter');
  await expect(page.getByRole('status')).toContainText('Comparison ready');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  for(const path of ['pkg/anchor_web_bg.wasm','provenance.json','LICENSE','THIRD-PARTY-LICENSES.txt','cohort-service-path.fixture','cohort-adequacy-distribution.fixture']) {
    expect((await page.request.get(`/ANCHOR/${path}`)).ok()).toBe(true);
  }
  await expect(page.getByRole('link',{name:'Source',exact:true})).toHaveAttribute('href','https://github.com/giodl73-repo/ANCHOR');
  expect(errors).toEqual([]);
});
