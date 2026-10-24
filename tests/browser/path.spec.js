import fs from 'node:fs/promises';
import {test,expect} from '@playwright/test';

test('real WASM reproduces Cedar and exports the Rust result',async({page})=>{
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  const wasm=page.waitForResponse(r=>r.url().endsWith('.wasm'));
  await page.goto('/LIFELINE/');expect((await wasm).status()).toBe(200);
  await expect(page.locator('#largest')).toHaveText('$2,000');
  await expect(page.locator('#cliffs')).toHaveText('1');
  await expect(page.locator('#takeup')).toHaveText('75.00%');
  await expect(page.locator('#rights')).toHaveText('Pass in supplied rows');
  await expect(page.locator('#rows tr')).toHaveCount(5);
  const pending=page.waitForEvent('download');await page.locator('#download').click();
  const result=JSON.parse(await fs.readFile(await (await pending).path(),'utf8'));
  expect(result.rows[3].resources).toBe(36000);expect(result.rows[3].resource_change).toBe(-2000);
  expect(result.analysis.largest_cliff_dollars).toBe(2000);expect(result.rate_change_allowed).toBe(false);
  const provenance=await (await page.request.get('/LIFELINE/provenance.json')).json();expect(provenance.commit).toMatch(/^[0-9a-f]{40}$/);
  expect(errors).toEqual([]);
});

test('own hypothetical edits change resources but preserve separate rights floors',async({page})=>{
  await page.goto('/LIFELINE/');await expect(page.locator('#largest')).toHaveText('$2,000');
  const input=await page.locator('#input').inputValue();
  await page.locator('#input').fill(input.replace('30000\t6000','30000\t10000').replace('true\ttrue','false\ttrue'));
  await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
  await page.locator('#run').focus();await page.keyboard.press('Enter');
  await expect(page.locator('#cliffs')).toHaveText('0');
  await expect(page.locator('#rights')).toContainText('Held');
  await page.locator('#reset').click();await expect(page.locator('#cliffs')).toHaveText('1');
  await expect(page.locator('#rights')).toHaveText('Pass in supplied rows');
});

test('invalid and oversized rows clear stale results and recover',async({page})=>{
  await page.goto('/LIFELINE/');await expect(page.locator('#largest')).toHaveText('$2,000');
  const input=await page.locator('#input').inputValue();
  await page.locator('#input').fill(input.replace('1000\t820','800\t820'));await page.locator('#run').click();
  await expect(page.locator('#error')).toContainText('served households cannot exceed eligible');
  await expect(page.locator('#results')).toBeHidden();await expect(page.locator('#download')).toBeDisabled();
  await page.locator('#input').fill('x'.repeat(65537));await page.locator('#run').click();
  await expect(page.locator('#error')).toContainText('64 KiB');
  await page.locator('#reset').click();await expect(page.locator('#largest')).toHaveText('$2,000');
  await page.setViewportSize({width:390,height:844});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBeTruthy();
});

test('missing WASM gives a research route and a reset can retry',async({page})=>{
  await page.route('**/pkg/lifeline.wasm',route=>route.fulfill({status:503,body:'unavailable'}));
  await page.goto('/LIFELINE/');await expect(page.locator('#error')).toContainText('download failed');
  await expect(page.getByRole('link',{name:'Research & sources'})).toBeVisible();
  await expect(page.locator('#download')).toBeDisabled();
  await page.unroute('**/pkg/lifeline.wasm');await page.locator('#reset').click();
  await expect(page.locator('#largest')).toHaveText('$2,000');
});
