import fs from 'node:fs/promises';
import {test,expect} from '@playwright/test';

test('each budget row exposes scoped evidence and existing satellite tools without changing accounting',async({page})=>{
  await page.goto('/TAXLANE/#evidence-income-security');
  const provenanceLink=page.getByRole('link',{name:'Build provenance',exact:true});
  await expect(provenanceLink).toHaveAttribute('href','provenance.json');
  const provenanceResponse=await page.request.get('/TAXLANE/provenance.json');
  expect(provenanceResponse.ok()).toBe(true);
  const provenance=await provenanceResponse.json();
  expect(provenance.commit).toMatch(/^[0-9a-f]{40}$/);
  expect(provenance.dirty).toBe(false);
  expect(provenance.bindings).toBe('wasm-bindgen 0.2.127');
  expect(provenance.rust).toMatch(/^rustc 1\.95\.0 /);
  expect(provenance.source).toBe('https://github.com/giodl73-repo/TAXLANE');
  await expect(page.locator('#gap')).toHaveText('$1,774.684B');
  await expect(page.locator('#evidence-income-security')).toHaveAttribute('open','');
  await expect(page.locator('.lane-evidence')).toHaveCount(17);
  const transport=page.locator('#evidence-transportation');
  await transport.locator('summary').focus();await page.keyboard.press('Enter');
  await expect(transport).toHaveAttribute('open','');
  await expect(transport.getByRole('link',{name:'Open ROUTE workbench'})).toHaveAttribute('href','https://giodl73-repo.github.io/ROUTE/');
  await expect(transport.getByRole('link',{name:'Open GAUGE workbench'})).toHaveAttribute('href','https://giodl73-repo.github.io/GAUGE/');
  await expect(transport).toContainText('4 ready, 2 blocked and 6 excluded source entries');
  await expect(transport).toContainText('vintage discrepancy remains unresolved');
  await expect(transport).toContainText('Ready does not establish current cache readiness, primary-byte verification or packet regeneration');
  await expect(page.locator('#evidence-environment-energy-natural-resources')).toContainText('120 MW proposed increment is historical-document arithmetic');
  await expect(page.locator('#evidence-environment-energy-natural-resources')).toContainText('first promoted grid finding remains held');
  await expect(transport).toContainText('FY2025');
  await expect(transport).toContainText('hypothetical accounting inputs');
  await expect(transport).toContainText('January–August reporting-carrier arrivals');
  await expect(transport).toContainText('fictional graph is separate');
  await expect(transport).toContainText('twelve source-needed frequency inputs');
  await expect(transport).toContainText('without original timetable custody');
  await expect(transport).toContainText('Frequency does not establish measured span, operating days');
  await expect(transport).toContainText('frozen 2023 Los Angeles loaded and total TEU');
  await expect(transport).toContainText('publisher table/news discrepancy');
  await expect(transport).toContainText('Throughput does not establish capacity, dwell or navigation clearance');
  await expect(page.locator('#evidence-community-regional-development')).toContainText('false strong point-method gate');
  await expect(page.locator('#evidence-community-regional-development')).toContainText('does not verify present-day legal assignments');
  const income=page.locator('#evidence-income-security');
  await expect(income.getByRole('link',{name:'LIFELINE research & evidence'})).toHaveAttribute('href','https://github.com/giodl73-repo/LIFELINE');
  await expect(income.getByRole('link',{name:'Follow the SNAP evidence walkthrough'})).toHaveAttribute('href','https://github.com/giodl73-repo/TAXLANE/blob/main/docs/research/isf-lifeline-snap-intake.md');
  await expect(transport.getByRole('link',{name:'Read the FAA transportation evidence review'})).toHaveAttribute('href','https://github.com/giodl73-repo/TAXLANE/blob/main/docs/research/trn-faa-certificate-intake.md');
  await expect(income).toContainText('cannot be relabeled as savings');
  const retirement=page.locator('#evidence-social-security');await retirement.locator('summary').click();
  await expect(retirement).toContainText('synthetic aggregate');
  await expect(retirement).toContainText('dedicated solvency remain separate');
  const catalogPath = new URL('../../projects/catalog.json', import.meta.url);
  const {projects} = JSON.parse(await fs.readFile(catalogPath, 'utf8'));
  const fiscalLanes = {
    ANCHOR: 'social-security',
    BASTION: 'national-defense',
    COVENANT: 'veterans',
    ENVOY: 'international-affairs',
    LIFELINE: 'income-security',
    TRIBUNAL: 'justice-general-government',
  };
  for (const {id,workbench} of projects) {
    const panel = page.locator(workbench ? `#evidence-${fiscalLanes[id]}` : '.lane-evidence');
    const link = panel.getByRole('link', {
      name: `Open ${id} workbench`,
      exact: true,
      includeHidden: true,
    });
    if (workbench) {
      await expect(link).toHaveAttribute('href',workbench);
    } else {
      await expect(link).toHaveCount(0);
    }
  }
  for (const lane of ['international-affairs','veterans','justice-general-government']) {
    await expect(page.locator(`#evidence-${lane}`)).toContainText('synthetic aggregate');
  }
  for(const [lane,repos] of [['environment-energy-natural-resources',['PYLON','BASIN','DRAIN']],['transportation',['TARMAC','HARBOR']],['community-regional-development',['ZONES']],['education-training-employment-social-services',['SLATE']],['health',['SHIELD']],['medicare',['SHIELD']]]) {
    const panel=page.locator(`#evidence-${lane}`);await panel.evaluate(element=>element.open=true);
    for(const repo of repos) await expect(panel.getByRole('link',{name:`Open ${repo} workbench`})).toHaveAttribute('href',`https://giodl73-repo.github.io/${repo}/`);
  }
  await expect(page.locator('#evidence-justice-general-government')).toContainText('frozen AOUSC national caseflow');
  await expect(page.locator('#evidence-justice-general-government')).toContainText('Cases and criminal defendants stay separate');
  await expect(page.locator('#evidence-income-security')).toContainText('frozen FY2024/FY2025 SNAP national monthly averages');
  await expect(page.locator('#evidence-income-security')).toContainText('Participation is not take-up');
  await expect(page.locator('#evidence-social-security')).toContainText('frozen SSA 2025 Supplement highlights');
  await expect(page.locator('#evidence-social-security')).toContainText('separate from annual 2024 payments');
  await expect(page.locator('#evidence-veterans')).toContainText('frozen FY2025 VBA program obligations');
  await expect(page.locator('#evidence-veterans')).toContainText('not cash outlays or total VA spending');
  await expect(page.locator('#evidence-national-defense')).toContainText('frozen 2025 NATO expenditure estimates');
  await expect(page.locator('#evidence-national-defense')).toContainText('different denominators');
  await expect(page.locator('#evidence-national-defense')).toContainText('not readiness, a target or savings');
  await expect(page.locator('#evidence-international-affairs')).toContainText('frozen FY2024 regional obligations and disbursements');
  await expect(page.locator('#evidence-international-affairs')).toContainText('not unspent balances');
  await expect(page.locator('#evidence-international-affairs')).toContainText('one-dollar source difference');
  await expect(page.locator('#evidence-health')).toContainText('status rows and designation IDs distinct');
  await expect(page.locator('#evidence-health')).toContainText('June 30 quarterly report is separately dated');
  await expect(page.locator('#evidence-medicare')).toContainText('A shortage registry is not Medicare eligibility');
  await expect(page.locator('#evidence-health')).toContainText('18 invalid county-key residuals');
  await expect(page.locator('#evidence-health')).toContainText('county keys overlap');
  await expect(page.locator('#evidence-medicare')).toContainText('county keys do not identify CMS hospitals');
  await expect(page.locator('#evidence-health')).toContainText('policy-excluded values are absent, not zero');
  await expect(page.locator('#evidence-health')).toContainText('NP/PA services are omitted');
  await expect(page.locator('#evidence-medicare')).toContainText('Designation formulas do not establish staffed hospital services');
  const science=page.locator('#evidence-science-space-technology');await science.locator('summary').click();
  await expect(page.locator('#evidence-education-training-employment-social-services')).toContainText('Frozen school-year counts');
  await expect(page.locator('#evidence-education-training-employment-social-services')).toContainText('fictional topology is separate');
  await expect(page.locator('#evidence-environment-energy-natural-resources')).toContainText('frozen Lees Ferry daily discharge');
  await expect(page.locator('#evidence-environment-energy-natural-resources')).toContainText('conveyance graph remains fictional');
  await expect(page.locator('#evidence-environment-energy-natural-resources')).toContainText('January 2022-dollar reported capital needs');
  await expect(page.locator('#evidence-environment-energy-natural-resources')).toContainText('not annual spending or savings');
  await expect(science).toContainText('Domain owner unassigned');
  await page.locator('#evidence-net-interest summary').click();
  await expect(page.locator('#evidence-net-interest')).toContainText('Held fixed');
  await expect(page.locator('#gap')).toHaveText('$1,774.684B');
  await page.setViewportSize({width:390,height:844});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBeTruthy();
});

test('real Rust accounting changes a budget and shares a reproducible scenario',async({page})=>{
  const errors=[];page.on('pageerror',error=>errors.push(error.message));
  const wasm=page.waitForResponse(response=>response.url().endsWith('.wasm'));
  await page.goto('/TAXLANE/');expect((await wasm).status()).toBe(200);
  await expect(page.locator('#gap')).toHaveText('$1,774.684B');
  await expect(page.locator('.lane')).toHaveCount(14);
  await expect(page.locator('#lane-net-interest')).toHaveCount(0);
  await page.locator('#lane-health').focus();
  await page.locator('#lane-health').press('ArrowLeft');
  await expect(page.locator('#delta')).toContainText('less financing');
  await page.locator('#lane-health').evaluate(input=>{input.value='-10';input.dispatchEvent(new Event('input',{bubbles:true}));});
  await expect(page.locator('#gap')).toHaveText('$1,676.833B');
  await expect(page.locator('#changes')).toContainText('Health');
  await page.getByRole('button',{name:'Copy scenario link'}).click();
  const shared=page.url();expect(shared).toContain('scenario=');
  await page.reload();await expect(page.locator('#gap')).toHaveText('$1,676.833B');
  const download=page.waitForEvent('download');
  await page.getByRole('button',{name:'Download scenario'}).click();
  expect((await download).suggestedFilename()).toBe('taxlane-scenario.json');
  await page.getByRole('button',{name:'Reset to baseline'}).click();
  await expect(page.locator('#gap')).toHaveText('$1,774.684B');
  expect(errors).toEqual([]);
});

test('mobile controls fit and malformed shared input safely returns to baseline',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  await page.goto('/TAXLANE/?scenario=invalid');
  await expect(page.locator('#gap')).toHaveText('$1,774.684B');
  await expect(page.locator('#status')).toContainText('Invalid shared scenario');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBeTruthy();
});

test('failed baseline download offers a readable research route',async({page})=>{
  await page.route('**/baseline.json',route=>route.fulfill({status:503,body:'unavailable'}));
  await page.goto('/TAXLANE/');
  await expect(page.locator('#status')).toContainText('Retry the explorer');
  await expect(page.getByRole('link',{name:'Research & sources'})).toBeVisible();
  await expect(page.locator('#reset')).toBeDisabled();
  await expect(page.locator('#retry')).toBeVisible();
});

test('transit cost equivalents preserve suballocation, source, sharing and cuts',async({page})=>{
 await page.goto('/TAXLANE/');await expect(page.locator('#gap')).toHaveText('$1,774.684B');
 await page.locator('#transit-example').click();await expect(page.locator('#transit-detail')).toContainText('$160.84/hour');
 const expected=await page.locator('#transit-hours').textContent();expect(expected).not.toBe('0 vehicle revenue hours');
 const gap=await page.locator('#gap').textContent();await page.locator('#transit-share').fill('50');await expect(page.locator('#transit-share-value')).toHaveText('50%');await expect(page.locator('#transit-hours')).not.toHaveText(expected);await expect(page.locator('#gap')).toHaveText(gap);
 await page.locator('#share').click();const hours=await page.locator('#transit-hours').textContent();await page.reload();await expect(page.locator('#transit-hours')).toHaveText(hours);
 const pending=page.waitForEvent('download');await page.locator('#download').click();const file=await pending;const json=JSON.parse(await fs.readFile(await file.path(),'utf8'));expect(json.scenario.transit_share_bps).toBe(5000);expect(json.scenario.transit_area).toBe(2);
 await page.locator('#lane-transportation').fill('-10');await expect(page.locator('#transit-hours')).toHaveText('0 vehicle revenue hours');
 await page.locator('#reset').click();await expect(page.locator('#transit-share')).toHaveValue('0');await expect(page.locator('#gap')).toHaveText('$1,774.684B');
});
