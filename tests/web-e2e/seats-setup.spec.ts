import { test, expect } from '@playwright/test';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { startStack } from './support/stack';
import { menuHeading, openPlan, waitState } from './support/ui';

function fixture(api = false) {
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
import sys,json,pathlib
args=sys.argv[1:]
with open(${JSON.stringify(path.join(root, 'probes'))},'a') as f: f.write(' '.join(args)+'\\n')
if args==['--version']: print('synthetic-p6'); sys.exit(0)
if args==['--help']: print('--disable-shell --disable-write --contributor-mode'); sys.exit(0)
if args==['usage','--json']: print(json.dumps({'allowance':{'tier':'Muse Code Power Usage'}})); sys.exit(0)
if args==['config','status','--json']: print(json.dumps({'schema_version':1,'sources':[{'source_class':'system_file','plane':'policy','state':'absent'}]})); sys.exit(0)
sys.exit(17)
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
  await pick(page, /muse/);
  await page.getByLabel('Type a path', { exact: true }).fill(bin);
  await page.getByRole('button', { name: 'Confirm path' }).click();
  await expect(page.getByRole('heading', { name: '4. Pick a model' })).toBeVisible();
}

test('Phase 6 case 36: shared draft, health escape, D11, atomic save and live reload', async ({ page }) => {
  const f = fixture();
  const stack = await startStack({ env: { HOME: f.home } });
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin);
    await page.getByLabel('Type a model', { exact: true }).fill('-unsafe');
    await page.getByRole('button', { name: 'Use typed model' }).click();
    await expect(page.getByRole('status')).toContainText('Model must not start with a dash');
    expect(existsSync(f.file)).toBe(false);
    await page.getByLabel('Type a model', { exact: true }).fill('fixture-model');
    await page.getByRole('button', { name: 'Use typed model' }).click();
    await pick(page, /Check the login/);
    await expect(page.getByRole('heading', { name: '6. Save' })).toBeVisible();
    expect(existsSync(f.file)).toBe(false);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('heading', { name: '1. Pick a seat' })).toBeVisible();
    expect(existsSync(f.file)).toBe(false);
    await pick(page, /gemini/); await pick(page, /muse/);
    await page.getByLabel('Type a path', { exact: true }).fill(f.bin);
    await page.getByRole('button', { name: 'Confirm path' }).click();
    await page.getByLabel('Type a model', { exact: true }).fill('fixture-model');
    await page.getByRole('button', { name: 'Use typed model' }).click(); await pick(page, /Check the login/);
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({ path: path.join(process.env.SQUAD_P6_EVIDENCE, 'web-save.png'), fullPage: true });
    await pick(page, /Save \(recommended\)/);
    await expect(page.getByRole('heading', { name: 'Seats saved' })).toBeVisible();
    await expect(page.getByRole('status')).toContainText(f.file);
    const saved = readFileSync(f.file, 'utf8');
    expect(saved).toContain('SQUAD_SEAT_GEMINI="muse"'); expect(saved).toContain('SQUAD_CLI_MUSE_MODEL="fixture-model"');
    expect(saved).toContain('SQUAD_CLI_MUSE_SHA256='); expect(saved).toContain('SQUAD_CLI_MUSE_RUNTIME_SHA256=');
    await pick(page, /Return to Squad/);
    await openPlan(page); await page.locator('#idea').fill('A tiny optional seat plan'); await page.locator('#idea').press('Enter');
    await waitState(page, 'same process uses newly saved unproven fake seat', (s) => (s.seat_recovery || []).length === 1);
    await expect(page.getByRole('region', { name: 'CLI seat recovery' })).toContainText('Unproven');
    // A synthetic version is deliberately not admitted. Explicit fallback still shows a price.
    await page.getByRole('region', { name: 'CLI seat recovery' }).getByRole('button', { name: /OpenRouter/ }).click();
    await expect(page.locator('#consent-title')).toBeVisible();
    await page.getByRole('button', { name: /Approve|Write the PRDs|Start.*\$/ }).first().click();
    await waitState(page, 'fallback writers finish', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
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
    await expect(page.getByRole('status')).toContainText('muse login');
    expect(readFileSync(path.join(f.root, 'probes'), 'utf8')).toBe(before);
    expect(existsSync(f.file)).toBe(false);
    await page.keyboard.press('Escape');
    expect(existsSync(f.file)).toBe(false);
  } finally { await stack.stop(); rmSync(f.root, { recursive: true, force: true }); }
});
