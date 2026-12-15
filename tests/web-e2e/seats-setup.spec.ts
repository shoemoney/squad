import { test, expect } from '@playwright/test';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { startStack } from './support/stack';
import { menuHeading, openPlan, waitState } from './support/ui';

function fixture(api = false, quota = false, delay = false) {
  const root = mkdtempSync(path.join(tmpdir(), 'squad-p6-seat-'));
  const home = path.join(root, 'home');
  const bin = path.join(root, 'elsewhere', 'fake-muse');
  mkdirSync(path.dirname(bin), { recursive: true });
  mkdirSync(path.join(home, '.config/muse'), { recursive: true });
  // Synthetic login only, confined to this fixture's HOME.
  writeFileSync(path.join(home, '.config/muse/auth.json'), JSON.stringify({ providers: { meta: { mechanism: api ? 'api_key' : 'oauth' } } }));
  writeFileSync(path.join(path.dirname(bin), '.muse-version'), 'fixture');
  writeFileSync(path.join(path.dirname(bin), 'muse-bin-fixture'), 'synthetic payload');
  writeFileSync(bin, `#!/usr/bin/python3
# https://api.meta.ai/muse-launcher.sh
import sys,json,pathlib,re,time
args=sys.argv[1:]
with open(${JSON.stringify(path.join(root, 'probes'))},'a') as f: f.write(' '.join(args)+'\\n')
if args==['--version']: ${delay ? 'time.sleep(8); ' : ''}print('Muse Code 1.4.28 (1.4.28-R10562.1)'); sys.exit(0)
if args==['--help']: print('--disable-shell --disable-write --contributor-mode'); sys.exit(0)
if args==['usage','--json']: print(json.dumps({'allowance':{'tier':'Muse Code Power Usage'}})); sys.exit(0)
if args==['config','status','--json']: print(json.dumps({'schema_version':1,'sources':[{'source_class':'system_file','plane':'policy','state':'absent'}]})); sys.exit(0)
${quota ? "print('This turn stopped because your usage limit was reached.',file=sys.stderr); sys.exit(17)" : ''}
text=pathlib.Path(args[args.index('--prompt-file')+1]).read_text() if '--prompt-file' in args else sys.stdin.read()
nonces=re.findall(r'<<<SQUAD_ANSWER:([0-9a-f]{16})>>>',text)
nonce=nonces[-1]
names=['Product summary','Decisions made','Scope','Users and key scenarios','Functional requirements','Non-functional requirements','Technical design','Phases and milestones','Definition of done','Testing plan','Release and operations','Risks','Ready-to-code checklist']
body='# Browser CLI plan\\n\\n'+'\\n\\n'.join('## '+str(i)+'. '+name+'\\n\\nThe fixture implements this section with a concrete acceptance check and a bounded local test.' for i,name in enumerate(names,1))
answer='<<<SQUAD_ANSWER:'+nonce+'>>>\\n'+body+'\\n<<<END_SQUAD_ANSWER:'+nonce+'>>>'
print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.output.delta','payload':{'text':answer}}))
sys.exit(0)
`);
  chmodSync(bin, 0o700);
  return { root, home, bin, file: path.join(home, '.config/squad/seats.env') };
}
async function pick(page: import('@playwright/test').Page, name: RegExp) {
  await page.getByRole('list', { name: 'CLI seat choices' }).getByRole('button', { name }).click();
}
async function configure(page: import('@playwright/test').Page, bin: string) {
  await page.keyboard.press('Shift+S');
  await expect(page.getByRole('heading', { name: 'Optional CLI seats' })).toBeVisible();
  await pick(page, /Assign seats/);
  await pick(page, /gemini/);
  await expect(page.getByRole('button', { name: /OpenRouter \(recommended\)/ })).toHaveAttribute('data-selected', 'true');
  await expect(page.getByRole('button', { name: /agy.*personal Google.*Workspace unsupported/ })).toBeVisible();
  await expect(page.getByRole('button', { name: /qwen.*not admitted/ })).toBeVisible();
  await page.getByLabel('Type to filter choices', { exact: true }).fill('muse');
  await page.getByLabel('Type to filter choices', { exact: true }).press('Enter');
  await page.getByLabel('Type a path', { exact: true }).fill(bin);
  await page.getByRole('button', { name: 'Confirm path' }).click();
  await pick(page, /Accept.*recommended/);
  await expect(page.getByRole('heading', { name: '4. Pick a model' })).toBeVisible();
}

test('Phase 6 case 36: shared draft, health escape, D11, atomic save and live reload', async ({ page }) => {
  const f = fixture();
  const stack = await startStack({ env: { HOME: f.home } });
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin);
    await page.keyboard.press('Escape'); await page.keyboard.press('Escape');
    const unsafe = path.join(stack.work, 'fake-in-project');
    writeFileSync(unsafe, '#!/bin/sh\nprintf "must not execute\\n"\n'); chmodSync(unsafe, 0o700);
    await page.getByLabel('Type a path', { exact: true }).fill(unsafe);
    await page.getByRole('button', { name: 'Confirm path' }).click();
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText('git root');
    expect(existsSync(f.file)).toBe(false);
    await page.getByLabel('Type a path', { exact: true }).fill(f.bin.slice(0, -2));
    await page.getByRole('option', { name: f.bin, exact: true }).click();
    await page.getByRole('button', { name: 'Confirm path' }).click();
    await pick(page, /Accept.*recommended/);
    await expect(page.getByRole('heading', { name: '4. Pick a model' })).toBeVisible();
    await page.getByLabel('Type a model', { exact: true }).fill('-unsafe');
    await page.getByRole('button', { name: 'Use typed model' }).click();
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText('Model must not start with a dash');
    expect(existsSync(f.file)).toBe(false);
    await page.getByLabel('Type a model', { exact: true }).fill('fixture-model');
    await page.getByRole('button', { name: 'Use typed model' }).click();
    await pick(page, /Check the login/);
    await expect(page.getByRole('heading', { name: '6. Save' })).toBeVisible();
    expect(existsSync(f.file)).toBe(false);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('heading', { name: '5. Check the login' })).toBeVisible();
    expect(existsSync(f.file)).toBe(false);
    await pick(page, /Check the login/);
    await expect(page.getByRole('heading', { name: '6. Save' })).toBeVisible();
    await page.mouse.move(0, 0);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-save.png'), fullPage: true });
    const shadowFile = stack.envFile;
    mkdirSync(path.dirname(shadowFile), {recursive:true});
    const shadow = 'export SQUAD_SEAT_GEMINI=openrouter # fixture line to remove\n';
    const shadowSource = readFileSync(shadowFile, 'utf8') + shadow;
    writeFileSync(shadowFile, shadowSource);
    await pick(page, /Save \(recommended\)/);
    await expect(page.getByRole('button', { name: /Show me the line to remove \(recommended\)/ })).toHaveAttribute('data-selected', 'true');
    await pick(page, /Show me the line to remove/);
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText(shadow.trim());
    await page.mouse.move(0, 0);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-shadow.png'), fullPage: true });
    await pick(page, /Keep it/); await pick(page, /Save \(recommended\)/);
    await expect(page.getByRole('heading', { name: 'Seats saved' })).toBeVisible();
    expect(readFileSync(shadowFile, 'utf8')).toBe(shadowSource);
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText(f.file);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-saved.png'), fullPage: true });
    const saved = readFileSync(f.file, 'utf8');
    expect(saved).toContain('SQUAD_SEAT_GEMINI="muse"'); expect(saved).toContain('SQUAD_CLI_MUSE_MODEL="fixture-model"');
    expect(saved).toContain('SQUAD_CLI_MUSE_SHA256='); expect(saved).toContain('SQUAD_CLI_MUSE_RUNTIME_SHA256=');
    await pick(page, /Return to Squad/);
    await expect(menuHeading(page)).toBeVisible();
    await openPlan(page); await page.locator('#idea').fill('A tiny optional seat plan'); await page.locator('#idea').press('Enter');
    await expect(page.locator('#consent-title')).toBeVisible();
    await expect(page.locator('#view')).toContainText('plan quota');
    await page.getByRole('button', { name: /Approve this price and start/ }).click();
    await waitState(page, 'browser assigned CLI finishes without restart', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    expect(readFileSync(path.join(f.root, 'probes'), 'utf8')).toContain('--model fixture-model');
    expect(stack.requests().filter((r) => r.model.includes('gemini')).length).toBe(0);
    expect(stack.requests()).toHaveLength(5); // Six writers: exactly five OpenRouter calls, no seat repair/fallback.
    await expect(page.locator('#tabpanel')).toContainText('Browser CLI plan');
    await page.mouse.move(0, 0);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-finished.png'), fullPage: true });
    expect(readFileSync(f.file, 'utf8')).toBe(saved);
  } finally { await stack.stop(); rmSync(f.root, { recursive: true, force: true }); }
});

test('Phase 6 case 37: API billing offers sign-in command without running login', async ({ page }) => {
  const f = fixture(true); const stack = await startStack({ env: { HOME: f.home } });
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin); await pick(page, /CLI default/); await pick(page, /Check the login/);
    await expect(page.getByRole('button', { name: /Sign in with your plan.*recommended/ })).toHaveAttribute('data-selected', 'true');
    const before = readFileSync(path.join(f.root, 'probes'), 'utf8');
    await pick(page, /Sign in with your plan/);
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText('muse login');
    expect(readFileSync(path.join(f.root, 'probes'), 'utf8')).toBe(before);
    expect(existsSync(f.file)).toBe(false);
    writeFileSync(path.join(f.home, '.config/muse/auth.json'), JSON.stringify({providers:{meta:{mechanism:'oauth'}}}));
    await pick(page, /Check again/);
    await expect(page.getByRole('heading', {name:'6. Save'})).toBeVisible();
    await expect(page.getByRole('region', {name:'CLI seats walkthrough'})).toContainText('Signed in with a plan');
    await page.keyboard.press('Shift+S');
    await expect(page.getByRole('heading', {name:'6. Save'})).toBeVisible();
    await pick(page, /Save \(recommended\)/);
    await expect(page.getByRole('heading', {name:'Seats saved'})).toBeVisible();
    expect(existsSync(f.file)).toBe(true);
  } finally { await stack.stop(); rmSync(f.root, { recursive: true, force: true }); }
});


test('Phase 6 web seat run exposes plan quota recovery and priced fallback', async ({ page }) => {
  const f = fixture(false, true); let stack = await startStack({ env: { HOME: f.home } });
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin);
    await page.getByLabel('Type a model', { exact: true }).fill('fixture-qa');
    await page.getByRole('button', { name: 'Use typed model' }).click(); await pick(page, /Check the login/);
    await expect(page.getByRole('heading', { name: '6. Save' })).toBeVisible(); await pick(page, /Save \(recommended\)/);
    await pick(page, /Return to Squad/); await expect(menuHeading(page)).toBeVisible();
    await openPlan(page);
    await page.locator('#idea').fill('A tiny plan to exercise quota recovery'); await page.locator('#idea').press('Enter');
    await expect(page.locator('#consent-title')).toBeVisible();
    await expect(page.locator('#view')).toContainText('plan quota');
    await page.getByRole('button', { name: /Approve this price and start/ }).click();
    await waitState(page, 'quota failure has recovery options', (s) => (s.seat_recovery || []).some((p: { detail: string }) => /quota|usage limit/i.test(p.detail)));
    const recovery = page.getByRole('region', { name: 'CLI seat recovery' });
    await expect(recovery).toContainText(/quota|usage limit/i);
    await expect(page.locator('[aria-label="Next steps"]')).toHaveCount(0);
    await expect(page.locator('.opt[data-selected=true]:visible')).toHaveCount(1);
    await expect(page.getByText('This turn stopped because your usage limit was reached.', {exact:true})).toHaveCount(1);
    await expect(page.locator('#toasts')).not.toContainText('This turn stopped because your usage limit was reached.');
    expect(readFileSync(path.join(f.root, 'probes'), 'utf8')).toContain('--model fixture-qa');
    await page.mouse.move(0, 0);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-quota.png'), fullPage: true });
    await recovery.getByRole('button', { name: /OpenRouter/ }).click();
    await expect(page.locator('#consent-title')).toBeVisible();
    await page.getByRole('button', { name: /Approve this price and call it again/ }).click();
    await waitState(page, 'quota fallback completes the writer run', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await page.mouse.move(0, 0);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-quota-finished.png'), fullPage: true });
  } finally { await stack.stop(); rmSync(f.root, { recursive: true, force: true }); }
});


test('Phase 6 keyboard filtering selects leader, Claude and exact known model', async ({ page }) => {
  const f = fixture(); const stack = await startStack({ env: { HOME: f.home } });
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await page.keyboard.press('Shift+S'); await pick(page, /Assign seats/);
    await page.getByLabel('Type to filter choices', {exact:true}).fill('leader');
    await page.getByLabel('Type to filter choices', {exact:true}).press('Enter');
    await expect(page.getByRole('heading', {name:'2. Pick a CLI'})).toBeVisible();
    await page.getByLabel('Type to filter choices', {exact:true}).fill('clau');
    await page.getByLabel('Type to filter choices', {exact:true}).press('Enter');
    await expect(page.getByRole('heading', {name:'3. Confirm the path'})).toBeVisible();
    await page.getByLabel('Type a path', {exact:true}).fill(f.bin);
    await page.getByRole('button', {name:'Confirm path'}).click();
    await pick(page, /Accept.*recommended/);
    await page.getByLabel('Type a model', {exact:true}).fill('sonnet');
    await page.getByLabel('Type a model', {exact:true}).press('Enter');
    await expect(page.getByRole('heading', {name:'5. Check the login'})).toBeVisible();
    for (let i = 0; i < 7; i++) await page.keyboard.press('Escape');
    await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin);
    await page.getByLabel('Type a model', {exact:true}).fill('muse-wonder-1.0');
    await page.getByLabel('Type a model', {exact:true}).press('Enter');
    await expect(page.getByRole('heading', {name:'5. Check the login'})).toBeVisible();
    expect(existsSync(f.file)).toBe(false);
  } finally { await stack.stop(); rmSync(f.root, {recursive:true, force:true}); }
});

test('Phase 6 web Back cancels a waiting probe and keeps disk unchanged', async ({ page }) => {
  const f = fixture(false, false, true); const stack = await startStack({env:{HOME:f.home}});
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await page.keyboard.press('Shift+S'); await pick(page, /Assign seats/); await pick(page, /gemini/); await pick(page, /muse/);
    await page.getByLabel('Type a path', {exact:true}).fill(f.bin);
    await page.getByRole('button', {name:'Confirm path'}).click();
    await expect(page.getByRole('region', {name:'CLI seats walkthrough'})).toContainText('Back cancels');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('heading', {name:'2. Pick a CLI'})).toBeVisible({timeout:5000});
    expect(existsSync(f.file)).toBe(false);
  } finally { await stack.stop(); rmSync(f.root, {recursive:true, force:true}); }
});
