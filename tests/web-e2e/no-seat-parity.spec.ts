import { test, expect, type Page } from '@playwright/test';
import { writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { startStack, repoRoot } from './support/stack';
import { menuHeading, menuOption, openPlan, approve, waitState } from './support/ui';

const baselineRef = '4b2fc81ba';
const assets = execFileSync('git', ['ls-tree', '-r', '--name-only', baselineRef, 'crates/squad-cli/web'], {cwd:repoRoot, encoding:'utf8'}).trim().split('\n');

test('no-seat full asset baseline: menu, idea, repo, design, custom debate and failed writer DOM parity', async ({page, context}) => {
  const stack = await startStack({mock:{MOCK_FAIL_ALWAYS:'gemini'}});
  const baseline = await context.newPage();
  for (const asset of assets) {
    const file = asset.split('/').pop()!;
    const body = execFileSync('git', ['show', `${baselineRef}:${asset}`], {cwd:repoRoot});
    await baseline.route(`**/assets/${file}`, route => route.fulfill({contentType:file.endsWith('.css')?'text/css':'text/javascript', body}));
  }
  for (const p of [page, baseline]) await p.addInitScript(() => { Date.now = () => 1800000000000; localStorage.setItem('squad-effects','off'); });
  const same = async () => {
    await expect.poll(async () => {
      // The one intended change: the repository screen counts the code as the terminal does.
      const view = async (p: Page) => (await p.locator('#view').innerHTML()).replace(/<dt>Tokens, (at most|about)<\/dt><dd>[^<]*<\/dd>/, '');
      const html = await view(page);
      const old = await view(baseline);
      if(process.env.SQUAD_P6_EVIDENCE) {writeFileSync(process.env.SQUAD_P6_EVIDENCE+'/parity-current.html',html); writeFileSync(process.env.SQUAD_P6_EVIDENCE+'/parity-main.html',old);}
      return old === html;
    }, {message:'entire #view DOM matches main assets byte for byte'}).toBe(true);
  };
  const back = async () => {for (const p of [page,baseline]) await p.keyboard.press('Escape'); await expect(menuHeading(page)).toBeVisible(); await expect(menuHeading(baseline)).toBeVisible();};
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    // The old assets predate the session header: add it to their requests.
    const session = await page.evaluate(() => localStorage.getItem('squad-session')!);
    await baseline.route('**/api/**', route => route.continue({headers: {...route.request().headers(), 'x-squad-session': session}}));
    await baseline.goto(stack.origin); await expect(menuHeading(baseline)).toBeVisible(); await same();
    for(const p of [page,baseline]) await openPlan(p); await same(); await back();
    for(const p of [page,baseline]) await menuOption(p,2).click();
    for(const p of [page,baseline]) await expect(p.locator('#repo-path')).toBeVisible();
    await same(); await back();
    for(const p of [page,baseline]) await menuOption(p,4).click();
    for(const p of [page,baseline]) await expect(p.locator('#design-repo')).toBeVisible();
    await same(); await back();
    for(const p of [page,baseline]) await menuOption(p,6).click();
    for(const p of [page,baseline]) await expect(p.getByText(/models available\. Type to filter/)).toBeVisible();
    for(const p of [page,baseline]) {await p.locator('#dm-a').blur(); await p.locator('#dm-a').focus(); await expect(p.locator('#dm-a-list [role=option]').first()).toBeVisible(); await p.locator('#dm-a').blur(); await expect(p.locator('#dm-a-list')).toBeHidden();}
    await same(); await back();
    await openPlan(page); await page.locator('#idea').fill('Parity failure fixture'); await page.locator('#idea').press('Enter');
    await expect(page.locator('#consent-title')).toBeVisible(); stack.holdStreams(); await approve(page);
    await waitState(page,'ordinary writer failure',(s)=>s.members.some((m:{writer:{status:string}})=>m.writer.status==='failed'));
    await expect(page.locator('.rail-cell[data-st=failed]')).toHaveCount(1);
    await expect(baseline.locator('.rail-cell[data-st=failed]')).toHaveCount(1);
    await same(); stack.releaseStreams();
  } finally {await baseline.close(); await stack.stop();}
});

test('existing comboboxes preserve typed values on Enter and Tab without arrow selection', async ({page}) => {
  const stack = await startStack();
  // Keep a real suggestion present so this fails when refresh auto-selects it.
  await page.route('**/api/repo/complete?*', r => r.fulfill({json:{items:['/different-suggestion/']}}));
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    for(const [option,id] of [[2,'repo-path'],[4,'design-repo']] as const) {
      await menuOption(page,option).click();
      for(const key of ['Tab','Enter']) { const input=page.locator('#'+id); await input.fill('/typed-path'); await expect(page.locator('#'+id+'-list [role=option]')).toHaveCount(1); await input.press(key); await expect(input).toHaveValue('/typed-path'); }
      await page.locator('#'+id).blur(); await page.getByRole('button',{name:/^Back$/}).click(); await expect(menuHeading(page)).toBeVisible();
    }
    await menuOption(page,6).click(); await expect(page.getByText(/models available/)).toBeVisible();
    for(const id of ['dm-a','dm-b','dm-j']) { const input=page.locator('#'+id); const value=await input.inputValue(); await input.blur(); await input.focus(); await expect(page.locator('#'+id+'-list [role=option]').first()).toBeVisible(); await input.press('Tab'); await expect(input).toHaveValue(value); await input.focus(); await input.press('Enter'); await expect(input).toHaveValue(value); }
    await page.route('**/api/repo/files?*', r => r.fulfill({json:{kept:[{path:'typed/path-extra'}]}}));
    await page.evaluate(async () => { const module='/assets/views.js'; const {fitPanel}=await import(module); const panel=fitPanel({swap_to:[],can_trim:true,has_tests:true,tests_cut:0,needed:100,pack_tokens:90,too_small:[{who:'gpt',model:'m',context:1000}]}); document.querySelector('#view')!.replaceChildren(panel.el); });
    await page.getByRole('button',{name:/Limit to some folders/}).click();
    for(const key of ['Tab','Enter']) {await page.locator('#fit-paths').fill('typed/path'); await expect(page.locator('#fit-paths-list [role=option]')).toHaveCount(1); await page.locator('#fit-paths').press(key); await expect(page.locator('#fit-paths')).toHaveValue('typed/path');}
  } finally {await stack.stop();}
});
