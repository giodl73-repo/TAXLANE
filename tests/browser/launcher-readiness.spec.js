import {test,expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded readiness follows a downloadable comparison and recovers the current scenario',async({page})=>{
 await page.setViewportSize({width:390,height:844});
 await page.route('**/readiness-test',route=>route.fulfill({
  contentType:'text/html',
  body:`<script>
   window.states=[];
   addEventListener('message',event=>{
    if(event.origin===location.origin&&event.source===document.querySelector('iframe').contentWindow&&
       event.data?.type==='portfolio.workbench.status.v1'&&event.data.project==='TAXLANE'){
     window.states.push({state:event.data.state,downloadable:!event.source.document.querySelector('#download-comparison').disabled});
    }
   });
  </script><iframe title="TAXLANE" src="/TAXLANE/"></iframe>`
 }));
 const wasm='**/*.wasm';
 await page.route(wasm,route=>route.fulfill({status:503,body:'unavailable'}));
 await page.goto('/readiness-test');
 const frame=page.frameLocator('iframe');
 const states=()=>page.evaluate(()=>window.states);
 const failed={state:'error',downloadable:false};
 const ready={state:'ready',downloadable:true};
 await expect.poll(states).toEqual([failed]);
 await page.unroute(wasm);
 await frame.locator('#retry').press('Enter');
 await expect.poll(states).toEqual([failed,ready]);
 const download=async()=>{
  const pending=page.waitForEvent('download');
  await frame.locator('#download-comparison:enabled').press('Enter');
  return readFile(await(await pending).path(),'utf8');
 };
 const initial=await download();
 await frame.locator('#receipts').press('ArrowRight');
 const changed=await download();
 expect(changed).not.toBe(initial);
 await frame.locator('#stop').press('Enter');
 await expect.poll(states).toEqual([failed,ready,failed]);
 await frame.locator('#retry').press('Enter');
 await expect.poll(states).toEqual([failed,ready,failed,ready]);
 await expect(frame.locator('#receipts')).toHaveValue('1');
 expect(await download()).toBe(changed);
 expect(await frame.locator('#raw-json').textContent()).toBe(changed);
});
