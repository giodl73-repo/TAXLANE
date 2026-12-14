import {test,expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded status follows a downloadable comparison',async({page})=>{
 await page.setViewportSize({width:390,height:844});
 await page.route('**/readiness-test',route=>route.fulfill({
  contentType:'text/html',
  body:`<script>
   window.states=[];
   addEventListener('message',event=>{
    if(event.origin===location.origin&&event.source===document.querySelector('iframe').contentWindow&&
       event.data?.type==='portfolio.workbench.status.v1'&&event.data.project==='TRIBUNAL'){
     window.states.push({state:event.data.state,downloadable:!event.source.document.querySelector('#download').disabled});
    }
   });
  </script><iframe title="TRIBUNAL" src="/TRIBUNAL/"></iframe>`
 }));
 const wasm='**/*.wasm';
 await page.route(wasm,route=>route.fulfill({status:503,body:'unavailable'}));
 await page.goto('/readiness-test');
 const frame=page.frameLocator('iframe');
 const states=()=>page.evaluate(()=>window.states);
 const expected=[{state:'error',downloadable:false},{state:'ready',downloadable:true}];
 await expect.poll(states).toEqual(expected.slice(0,1));
 await page.unroute(wasm);
 await frame.locator('#retry').press('Enter');
 await expect.poll(states).toEqual(expected);
 const download=async()=>{
  const pending=page.waitForEvent('download');
  await frame.locator('#download:enabled').press('Enter');
  return readFile(await(await pending).path(),'utf8');
 };
 const original=await download();
 expect(JSON.parse(original).synthetic).toBe(true);
 await frame.locator('#editor summary').press('Enter');
 await frame.locator('#input').fill('invalid');
 await frame.locator('#compare').press('Enter');
 await expect(frame.locator('#status')).toContainText('Cannot compare:');
 await expect(frame.locator('#download')).toBeDisabled();
 await frame.locator('#reset').press('Enter');
 expect(await download()).toBe(original);
 expect(await states()).toEqual(expected);
});
