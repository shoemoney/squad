import { test, expect } from '@playwright/test';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { createHash } from 'node:crypto';
import { startStack } from './support/stack';
import { menuHeading, openPlan, waitState, planToWriters, combine, approve } from './support/ui';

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
if 'You are Debater A' in text: body='A argues for tabs with explicit editor settings.'\nif 'You are Debater B' in text: body='B argues for spaces with stable alignment.'\nif 'WINNER: A or B or TIE' in text: body='WINNER: B\\nROUND 1: A=7 B=8\\nSTRONGEST_A: Easy navigation.\\nSTRONGEST_B: Stable formatting.\\nWOULD_CHANGE: Editor evidence.\\nREASON: Spaces preserve alignment.'
answer='<<<SQUAD_ANSWER:'+nonce+'>>>\\n'+body+'\\n<<<END_SQUAD_ANSWER:'+nonce+'>>>'
print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.output.delta','payload':{'text':answer}}))
print(json.dumps({'schema_version':1,'payload_schema_version':1,'payload_type':'run.terminal.completed','payload':{'terminal':'completed'}}))
sys.exit(0)
`);
  chmodSync(bin, 0o700);
  return { root, home, bin, file: path.join(home, '.config/squad/seats.env') };
}
async function pick(page: import('@playwright/test').Page, name: RegExp) {
  await page.getByRole('list', { name: 'CLI seat choices' }).getByRole('button', { name }).click();
}
async function configure(page: import('@playwright/test').Page, bin: string, seat = 'gemini') {
  await page.keyboard.press('Shift+S');
  await expect(page.getByRole('heading', { name: 'Optional CLI seats' })).toBeVisible();
  if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-first-home.png'),fullPage:true});
  const hasSavedSeats = existsSync(path.join(path.dirname(path.dirname(bin)), 'home/.config/squad/seats.env'));
  await pick(page, hasSavedSeats ? /^Review current seats \(recommended\)$/ : /^Assign seats$/);
  if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-seats.png'),fullPage:true});
  await pick(page, new RegExp(seat));
  await expect(page.getByRole('button', { name: /OpenRouter \(recommended\)/ })).toHaveAttribute('data-selected', 'true');
  if(seat==='gemini') await expect(page.getByRole('button', { name: /agy.*personal Google.*Workspace unsupported/ })).toBeVisible();
  await expect(page.getByRole('region', { name: 'CLI seats walkthrough' })).toContainText('qwen — not available');
  await expect(page.getByRole('button', { name: /qwen/ })).toHaveCount(0);
  if (/Leader|Debat|Judge/.test(seat)) await expect(page.getByRole('button', { name: /codex/ })).toHaveCount(0);
  if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-backends.png'),fullPage:true});
  await page.getByLabel('Type to filter choices', { exact: true }).fill('muse');
  await page.getByLabel('Type to filter choices', { exact: true }).press('Enter');
  await page.getByLabel('Type a path', { exact: true }).fill(bin);
  await page.getByRole('button', { name: 'Confirm path' }).click();
  if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-interpreter.png'),fullPage:true});
  await pick(page, /Accept.*recommended/);
  await expect(page.getByRole('heading', { name: '4. Pick a model' })).toBeVisible();
}

test('shared draft, atomic save and live reload reject an unqualified Muse digest', async ({ page }) => {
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
    await expect(page.getByLabel('Type a path', {exact:true})).toHaveValue(unsafe);
    await page.getByLabel('Type a path', { exact: true }).fill(f.bin.slice(0, -2));
    await page.getByRole('option', { name: f.bin, exact: true }).click();
    await page.getByRole('button', { name: 'Confirm path' }).click();
    await pick(page, /Accept.*recommended/);
    await expect(page.getByRole('heading', { name: '4. Pick a model' })).toBeVisible();
    await page.getByLabel('Type a model', { exact: true }).fill('-unsafe');
    await page.getByRole('button', { name: 'Use typed model' }).click();
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText('Model must not start with a dash');
    expect(existsSync(f.file)).toBe(false);
    await expect(page.getByLabel('Type a model', {exact:true})).toHaveValue('-unsafe');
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
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-shadow-first.png'),fullPage:true});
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
    const recovery = page.getByRole('region', { name: 'CLI seat recovery' });
    await expect(recovery).toContainText('Muse admission failed: launcher digest, runtime digest, interpreter digest differ from the qualified record');
    await expect(page.locator('#consent-title')).toHaveCount(0);
    expect(readFileSync(path.join(f.root, 'probes'), 'utf8')).not.toContain('--model fixture-model');
    expect(stack.requests()).toHaveLength(0);
    const paid = recovery.getByRole('button', { name: /OpenRouter.*price shown next.*recommended/ });
    await expect(paid).toHaveAttribute('data-selected', 'true');
    await expect(recovery.getByRole('button', {name: /^Back$/})).toBeVisible();
    await paid.click();
    await expect(page.locator('#consent-title')).toBeVisible();
    await approve(page);
    await waitState(page, 'explicit OpenRouter recovery completes all writers', (state) => state.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    expect(stack.requests()).toHaveLength(6);
    expect(stack.requests().filter((r) => r.model.includes('gemini')).length).toBe(1);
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


test('unqualified Muse digest stops before a quota command and offers priced recovery', async ({ page }) => {
  const f = fixture(false, true); const stack = await startStack({ env: { HOME: f.home } });
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin);
    await page.getByLabel('Type a model', { exact: true }).fill('fixture-qa');
    await page.getByRole('button', { name: 'Use typed model' }).click(); await pick(page, /Check the login/);
    await expect(page.getByRole('heading', { name: '6. Save' })).toBeVisible(); await pick(page, /Save \(recommended\)/);
    await pick(page, /Return to Squad/); await expect(menuHeading(page)).toBeVisible();
    await openPlan(page);
    await page.locator('#idea').fill('A tiny plan to exercise pin recovery'); await page.locator('#idea').press('Enter');
    const recovery = page.getByRole('region', { name: 'CLI seat recovery' });
    await expect(recovery).toContainText('Muse admission failed: launcher digest, runtime digest, interpreter digest differ from the qualified record');
    await expect(page.locator('#consent-title')).toHaveCount(0);
    await expect(recovery.getByRole('button', {name: /Retry/})).toHaveCount(0);
    await expect(recovery.getByRole('button', {name: /^Back$/})).toBeVisible();
    const paid = recovery.getByRole('button', {name: /OpenRouter.*price shown next.*recommended/});
    await expect(paid).toHaveAttribute('data-selected', 'true');
    expect(readFileSync(path.join(f.root, 'probes'), 'utf8')).not.toContain('--model fixture-qa');
    expect(stack.requests()).toHaveLength(0);
    await expect(recovery).not.toContainText('This turn stopped because your usage limit was reached.');
    await paid.click(); await expect(page.locator('#consent-title')).toBeVisible();
    await approve(page);
    await waitState(page, 'explicit fallback completes the writer run', (state) => state.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    expect(stack.requests()).toHaveLength(6);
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
    const claude = path.join(path.dirname(f.bin), 'fake-claude');
    writeFileSync(claude, readFileSync(f.bin,'utf8').replace('Muse Code 1.4.28 (1.4.28-R10562.1)', '2.1.346 (Claude Code)')); chmodSync(claude,0o700);
    await page.getByLabel('Type a path', {exact:true}).fill(claude);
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


test('seat Enter submits typed exact sibling path, directory prefix, model and explicit arrow completion', async ({page}) => {
 const f=fixture(); const stack=await startStack({env:{HOME:f.home}});
 try {
  writeFileSync(f.bin+'-old',readFileSync(f.bin)); chmodSync(f.bin+'-old',0o700);
  await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
  await page.keyboard.press('Shift+S'); await pick(page,/Assign seats/); await pick(page,/gemini/); await pick(page,/muse/);
  const input=()=>page.getByLabel('Type a path',{exact:true});
  await input().fill(path.dirname(f.bin)+'/'); await expect(page.locator('#seat-input-list [role=option]').first()).toBeVisible(); await input().press('Enter');
  await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('regular executable file');
  await expect(input()).toHaveValue(path.dirname(f.bin)+'/'); // A directory must be rejected, never silently replaced by its child.
  await input().fill(f.bin); await expect(page.getByRole('option',{name:f.bin+'-old',exact:true})).toBeVisible(); await input().press('Enter');
  await expect(page.getByRole('heading',{name:'3. Confirm the interpreter'})).toBeVisible();
  await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).not.toContainText('fake-muse-old');
  await pick(page,/Accept.*recommended/);
  const model=()=>page.getByLabel('Type a model',{exact:true});
  await model().fill('muse-wonder-1.0'); await model().press('Enter'); await expect(page.getByRole('heading',{name:'5. Check the login'})).toBeVisible();
  await page.keyboard.press('Escape'); await model().fill('muse-w'); await expect(page.getByRole('option',{name:'muse-wonder-1.0',exact:true})).toBeVisible();
  await model().press('ArrowDown'); await model().press('Enter'); await pick(page,/Check the login/);
  await expect(page.getByRole('heading',{name:'6. Save'})).toBeVisible(); await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('muse model: muse-wonder-1.0');
  expect(existsSync(f.file)).toBe(false);
 } finally {await stack.stop(); rmSync(f.root,{recursive:true,force:true});}
});

test('disable all seats saves and reloads writer, leader and debate roles; Back keeps file intact', async ({page}) => {
 const f=fixture(); mkdirSync(path.dirname(f.file),{recursive:true});
 const saved='SQUAD_SEAT_GEMINI=muse\nSQUAD_LEADER_SEAT=muse\nSQUAD_DEBATE_SEAT_A=muse\nSQUAD_DEBATE_SEAT_B=muse\nSQUAD_DEBATE_SEAT_JUDGE=muse\n'; writeFileSync(f.file,saved);
 const stack=await startStack({env:{HOME:f.home}});
 try {
  await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible(); await page.keyboard.press('Shift+S');
  await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('Debater A');
  if(process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-current-seats.png'),fullPage:true});
  await pick(page,/Disable all/); const choices=page.getByRole('list',{name:'CLI seat choices'});
  await expect(choices.getByRole('button',{name:/Back/})).toHaveCount(1);
  await expect(choices.getByRole('button',{name:/Back.*recommended/})).toHaveAttribute('data-selected','true');
  await page.mouse.move(0,0); await choices.getByRole('button',{name:/Back/}).focus();
  if(process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-disable-confirm.png'),fullPage:true});
  await page.keyboard.press('Escape'); expect(readFileSync(f.file,'utf8')).toBe(saved);
  await pick(page,/Disable all/); await pick(page,/Disable listed CLI seats and Save/); await expect(page.getByRole('heading',{name:'Seats saved'})).toBeVisible();
  const text=readFileSync(f.file,'utf8'); for(const key of ['SQUAD_SEAT_GEMINI','SQUAD_LEADER_SEAT','SQUAD_DEBATE_SEAT_A','SQUAD_DEBATE_SEAT_B','SQUAD_DEBATE_SEAT_JUDGE']) expect(text).toContain(key+'="openrouter"');
  await pick(page,/Return to Squad/); await expect(menuHeading(page)).toBeVisible(); await page.keyboard.press('Shift+S'); await expect(page.getByRole('button',{name:/Keep every seat on OpenRouter.*recommended/})).toHaveAttribute('data-selected','true');
 } finally {await stack.stop(); rmSync(f.root,{recursive:true,force:true});}
});

test('configured off seats can be reviewed and disabled with a clear next-launch explanation', async ({page}) => {
 const stack=await startStack({env:{SQUAD_SEAT_GEMINI:'muse',SQUAD_SEATS_OFF:'1'}});
 try { await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible(); await page.keyboard.press('Shift+S');
 await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('off for this launch'); await pick(page,/Review current seats/); await expect(page.getByRole('heading',{name:'1. Pick a seat'})).toBeVisible();
 } finally {await stack.stop();}
});


for(const phase of ['combine','ruling']) test(`case 34: web ${phase} leader list has priced OpenRouter, no leave-out, and Back`, async ({page}) => {
 const f=fixture(false,true); const stack=await startStack({env:{HOME:f.home}});
 try {
  await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
  await planToWriters(page,'A tiny leader recovery plan');
  if(phase==='ruling') await combine(page);
  await configure(page,f.bin,'Squad Leader'); await pick(page,/CLI default/); await pick(page,/Check the login/);
  await expect(page.getByRole('heading',{name:'6. Save'})).toBeVisible(); await pick(page,/Save \(recommended\)/); await pick(page,/Return to Squad/);
  const next=page.getByRole('button',{name:phase==='ruling'?/Blow it up, price first/:/Combine into the Ultimate PRD/});
  await expect(next).toBeVisible(); await next.click(); await expect(page.locator('#consent-title')).toHaveCount(0);
  await waitState(page,'leader recovery list',(s)=>(s.seat_recovery||[]).some((p:{seat:string})=>p.seat==='leader'));
  const region=page.getByRole('region',{name:'CLI seat recovery'});
  await expect(region.getByRole('button',{name:/Leave this seat out/})).toHaveCount(0);
  await expect(region.getByRole('button').first()).toContainText(/OpenRouter/); await expect(region.getByRole('button').first()).toContainText(/price shown next/); await expect(region.getByRole('button').first()).toContainText(/recommended/);
  await expect(region.getByRole('button').first()).toHaveAttribute('data-selected','true'); await expect(region.getByRole('button',{name:/Back/})).toBeVisible();
  await expect(region).toContainText('Muse admission failed: launcher digest, runtime digest, interpreter digest differ from the qualified record');
  expect(readFileSync(path.join(f.root,'probes'),'utf8')).not.toContain('--prompt-file');
  await region.getByRole('button').first().click(); await expect(page.locator('#consent-title')).toBeVisible();
 } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

test('unadmitted version stops at path before help or health and never offers impossible login', async ({page}) => {
 const f=fixture();writeFileSync(f.bin,readFileSync(f.bin,'utf8').replace('Muse Code 1.4.28 (1.4.28-R10562.1)','Muse Code 0.0.1'));
 const stack=await startStack({env:{HOME:f.home}});
 try {await page.goto(stack.url);await expect(menuHeading(page)).toBeVisible();await page.keyboard.press('Shift+S');await pick(page,/Assign seats/);await pick(page,/gemini/);await pick(page,/muse/);
 await page.getByLabel('Type a path',{exact:true}).fill(f.bin);await page.getByLabel('Type a path',{exact:true}).press('Enter');await expect(page.getByRole('heading',{name:'3. Install an admitted version'})).toBeVisible();
 await expect(page.getByRole('button',{name:/OpenRouter.*recommended/})).toHaveAttribute('data-selected','true');await expect(page.getByRole('button',{name:/Check the login/})).toHaveCount(0);expect(readFileSync(path.join(f.root,'probes'),'utf8').trim()).toBe('--version');expect(existsSync(f.file)).toBe(false);
 }finally{await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

test('logged-out health recommends checking again after sign-in, not API billing', async ({page}) => {
 const f=fixture();writeFileSync(path.join(f.home,'.config/muse/auth.json'),JSON.stringify({providers:{meta:{mechanism:'missing'}}}));
 const stack=await startStack({env:{HOME:f.home}});
 try {await page.goto(stack.url);await expect(menuHeading(page)).toBeVisible();await configure(page,f.bin);await pick(page,/CLI default/);await pick(page,/Check the login/);
 await expect(page.getByRole('button',{name:/Check again \(after you sign in\).*recommended/})).toHaveAttribute('data-selected','true');
 await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).not.toContainText('API billing detected');expect(existsSync(f.file)).toBe(false);
 }finally{await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

test('unrelated revision events preserve the in-progress path input node and text', async ({page}) => {
 const stack=await startStack();
 const choices=()=>page.getByRole('list',{name:'CLI seat choices'});
 try {
  await page.goto(stack.url); await expect(page.getByRole('heading',{name:'What would you like to do?'})).toBeVisible();
  await page.keyboard.press('Shift+S'); await choices().getByRole('button',{name:/Assign seats/}).click();
  await choices().getByRole('button',{name:/gemini/}).click(); await choices().getByRole('button',{name:/muse/}).click();
  const input=page.getByLabel('Type a path',{exact:true}); await input.fill('/a/custom/in-progress/path');
  await input.evaluate((el)=>el.setAttribute('data-preserved-proof','present'));
  await page.evaluate(async () => { const coreModule = '/assets/core.js'; const core = await import(coreModule); core.store.state.revision += 1; core.emit('event', {name:'sync', data:{}}); await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))); });
  await expect(input).toHaveValue('/a/custom/in-progress/path');
  await expect(input).toHaveAttribute('data-preserved-proof','present');
 } finally {await stack.stop();}
});


test('identical Save failures and invalid models always redraw the real walkthrough', async ({page}) => {
  const f = fixture(); const stack = await startStack({env:{HOME:f.home}});
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page, f.bin);
    for (let i=0;i<2;i++) {
      await page.getByLabel('Type a model',{exact:true}).fill('-bad');
      await page.getByRole('button',{name:'Use typed model'}).click();
      await expect(page.getByRole('region',{name:'CLI seats walkthrough'}).getByRole('status')).toContainText('Model must not start');
      await expect(page.getByRole('button',{name:/CLI default.*recommended/})).toBeVisible();
      await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).not.toContainText('Waiting for the engine');
    }
    await page.getByLabel('Type a model',{exact:true}).fill('muse-w');
    await expect(page.getByRole('option',{name:'muse-wonder-1.0',exact:true})).toHaveAttribute('aria-selected','false');
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-model-typed.png'),fullPage:true});
    await page.getByLabel('Type a model',{exact:true}).press('Enter'); await pick(page,/Check the login/);
    await expect(page.getByRole('heading',{name:'6. Save'})).toBeVisible();
    await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('muse model: muse-w');
    // An existing directory makes atomic rename fail deterministically on every Save.
    mkdirSync(f.file,{recursive:true});
    for(let i=0;i<2;i++) {
      await pick(page,/Save \(recommended\)/);
      await expect(page.getByRole('region',{name:'CLI seats walkthrough'}).getByRole('status')).toContainText('Cannot save');
      await expect(page.getByRole('button',{name:/Save.*recommended/})).toBeVisible();
      await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).not.toContainText('Waiting for the engine');
    }
  } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

test('unmatched seat filter stays put and debate seats are assignable', async ({page}) => {
  const f=fixture(); mkdirSync(path.dirname(f.file),{recursive:true}); writeFileSync(f.file,'SQUAD_DEBATE_SEAT_A=muse\n');
  const stack=await startStack({env:{HOME:f.home}});
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible(); await page.keyboard.press('Shift+S'); await pick(page,/Review current seats/);
    await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('Debate A, B and Judge');
    await expect(page.getByRole('list',{name:'CLI seat choices'}).getByRole('button',{name:/Debater/})).toHaveCount(2);
    const input=page.getByLabel('Type to filter choices',{exact:true}); await input.fill('zz-no-seat'); await input.press('Enter');
    await expect(page.getByRole('heading',{name:'1. Pick a seat'})).toBeVisible(); await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('No match; Esc goes back');
    await page.keyboard.press('Escape'); await expect(page.getByRole('heading',{name:'Optional CLI seats'})).toBeVisible();
  } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

test('remote web refuses setup, save, shadow and host path completion', async ({browser}) => {
  const stack=await startStack({all:true});
  const context=await browser.newContext({ignoreHTTPSErrors:true});
  const page=await context.newPage();
  try {
    await page.goto(stack.url);
    await page.locator('#token').fill(stack.token);
    await page.getByRole('button',{name:'Sign in',exact:true}).click();
    await expect(menuHeading(page)).toBeVisible(); await page.keyboard.press('Shift+S');
    await expect(page.locator('#toasts')).toContainText('Seat setup is only available on the machine running Squad');
    const result=await page.evaluate(async () => {
      const name='/assets/core.js'; const core=await import(name);
      const errors=[];
      for(const action of [{type:'seats_reload'},{type:'seats_configure',command:{action:'choose',value:'show'}}]) {
        try {await core.act(action,{quiet:true});} catch(e) {errors.push((e as Error).message);}
      }
      const completion=await core.api('/api/seats/complete?q=/');
      return {errors,completion};
    });
    expect(result.errors).toHaveLength(2); for(const error of result.errors) expect(error).toContain('Seat setup is only available on the machine running Squad');
    expect(result.completion.paths).toEqual([]); await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toHaveCount(0);
  } finally {await context.close();await stack.stop();}
});

test('capture path found, missing, install and Unsupported states', async ({page}) => {
  const f=fixture(); const stack=await startStack({env:{HOME:f.home,PATH:path.dirname(f.bin)+':/usr/bin:/bin'}});
  // The candidate name is muse; the payload and launcher digests stay local.
  const muse=path.join(path.dirname(f.bin),'muse'); writeFileSync(muse,readFileSync(f.bin)); chmodSync(muse,0o700);
  const capture=async(name:string)=>{if(process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,name+'.png'),fullPage:true});};
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible(); await page.keyboard.press('Shift+S'); await pick(page,/Assign seats/); await pick(page,/gemini/); await pick(page,/muse/);
    await expect(page.getByRole('button',{name:/Confirm.*muse.*recommended/})).toBeVisible(); await capture('web-path-found');
    await page.keyboard.press('Escape'); await pick(page,/claude/); await expect(page.getByRole('button',{name:/Not found/})).toBeVisible(); await capture('web-path-missing');
    await pick(page,/Not found/); await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toContainText('Install the qualified Linux native Claude Code'); await capture('web-install');
    await page.keyboard.press('Escape'); await pick(page,/muse/);
    writeFileSync(f.bin,readFileSync(f.bin,'utf8').replace('Muse Code 1.4.28 (1.4.28-R10562.1)','Muse Code 0.0.1'));
    await page.getByLabel('Type a path',{exact:true}).fill(f.bin); await page.getByRole('button',{name:'Confirm path'}).click();
    await expect(page.getByRole('heading',{name:'3. Install an admitted version'})).toBeVisible(); await capture('web-unsupported');
    await pick(page,/OpenRouter.*recommended/); await page.keyboard.press('Escape'); await expect(page.getByRole('heading',{name:'2. Pick a CLI'})).toBeVisible(); await page.keyboard.press('Escape'); await expect(page.getByRole('heading',{name:'1. Pick a seat'})).toBeVisible();
  } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

async function debateCommand(page: import('@playwright/test').Page, action: Record<string, unknown>) {
  return page.evaluate(async (action) => {
    const name = '/assets/core.js'; const { act } = await import(name);
    return act(action);
  }, action);
}
async function saveDebateSeat(page: import('@playwright/test').Page, bin: string, seat: string) {
  await configure(page, bin, seat);
  await pick(page, /CLI default/); await pick(page, /Check the login/);
  await pick(page, /Save \(recommended\)/); await pick(page, /Return to Squad/);
  await expect(page.getByRole('region',{name:'CLI seats walkthrough'})).toHaveCount(0);
  await expect(menuHeading(page)).toBeVisible();
}
const debateModels = { a:'~google/gemini-neon-latest', b:'~openai/gpt-sol-latest', judge:'~anthropic/claude-opus-latest' };

test('Phase 7b: assign A B judge, save a one-round CLI log, zero OpenRouter turns', async ({page}) => {
  const f=fixture(); const stack=await startStack({env:{HOME:f.home,SQUAD_TEST_ADMISSION:testAdmission(f)}});
  try {
    await page.goto(stack.url);await expect(menuHeading(page)).toBeVisible();
    for (const seat of ['Debater A','Debater B','Debate judge']) await saveDebateSeat(page,f.bin,seat);
    const saved=readFileSync(f.file,'utf8');
    for (const role of ['A','B','JUDGE']) expect(saved).toContain(`SQUAD_DEBATE_SEAT_${role}="muse"`);
    await debateCommand(page,{type:'debate_prepare',prompt:'Tabs or spaces?',rounds:1,...debateModels});
    await expect(page.locator('#consent-title')).toBeVisible();
    await expect(page.locator('#view')).toContainText('3 seats on your plans');
    await approve(page);
    await waitState(page,'CLI debate saved-log ready',(s)=>s.debate.status==='finished');
    expect(stack.requests()).toHaveLength(0);
    const result = await debateCommand(page,{type:'debate_save'}) as {saved:string[]};
    expect(result.saved.some((p)=>p.endsWith('debate-log.md'))).toBe(true);
    const log=result.saved.find((p)=>p.endsWith('debate-log.md'))!;
    expect(readFileSync(log,'utf8')).toContain('## Round 1');
    expect(readFileSync(log,'utf8')).toMatch(/### Debater A[^]*A argues for tabs with explicit editor settings\./);
    expect(readFileSync(log,'utf8')).toMatch(/### Debater B[^]*B argues for spaces with stable alignment\./);
    expect(readFileSync(log,'utf8').split('\n').find((l)=>l.startsWith('- Judge:'))).toContain('cli:muse');
    await expect(page.locator('.run-head')).toContainText('Judge: Muse (Meta plan)');
    await expect(page.locator('#view')).not.toContainText("The judge's answer could not be read");
    await expect(page.locator('#view')).not.toContainText('Cli:muse');
    if(process.env.SQUAD_P7B_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P7B_EVIDENCE,'web-cli-debate-finished.png'),fullPage:true});
  } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

for (const [seat,role,model] of [['Debater A','A',debateModels.a],['Debater B','B',debateModels.b],['Debate judge','Judge',debateModels.judge],['Squad Leader','Summary','~anthropic/claude-fable-latest']] as const) {
  test(`Phase 7b case 34/38: ${role} quota row, recheck and priced picked-model fallback`,async ({page})=>{
    const f=fixture(false,true);const stack=await startStack({env:{HOME:f.home,SQUAD_TEST_ADMISSION:testAdmission(f)}});
    try {
      await page.goto(stack.url);await expect(menuHeading(page)).toBeVisible();await saveDebateSeat(page,f.bin,seat);
      await debateCommand(page,{type:'debate_prepare',prompt:'Tabs or spaces?',rounds:1,...debateModels});
      await expect(page.locator('#consent-title')).toBeVisible();await approve(page);
      if(role==='Summary') {
        await waitState(page,'debate before summary',(s)=>s.debate.status==='finished');
        await debateCommand(page,{type:'debate_summary'});await expect(page.locator('#consent-title')).toBeVisible();await approve(page);
      }
      const label=role==='Summary'?'The summary failed':`${role==='Judge'?'Judge':`Debater ${role}`} seat problem`;
      await expect(page.getByRole('heading',{name:label,exact:true})).toBeVisible();
      const list=page.getByRole('list',{name:label,exact:true});
      await expect(list.getByRole('button').first()).toHaveAttribute('data-selected','true');
      await expect(list).not.toContainText('Leave this seat out');
      const before=stack.requests().filter((r)=>r.model===model).length;
      if(role!=='Summary') expect(before).toBe(0);
      const probes=()=>readFileSync(path.join(f.root,'probes'),'utf8').split('\n').filter((l)=>l.startsWith('exec ')).length;
      const n=probes();await list.getByRole('button',{name:/Check again/}).click();
      await expect.poll(probes).toBe(n+1);
      // The subprocess can start before the browser removes the old overlay.
      // Wait for the new recovery question; a duplicate click during the handoff is rejected.
      await waitState(page,'rechecked seat awaits its own choice',(s)=>!!s.debate.recovery && !s.debate.recovery_pending);
      await expect(page.getByRole('heading',{name:label,exact:true})).toBeVisible();
      expect(stack.requests().filter((r)=>r.model===model)).toHaveLength(before);
      if(process.env.SQUAD_P7B_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P7B_EVIDENCE,`web-${role.toLowerCase()}-quota.png`),fullPage:true});
      if(role==='A') await page.keyboard.down('1');
      else await page.getByRole('list',{name:label,exact:true}).getByRole('button').first().click();
      await expect(page.getByRole('button',{name:/Approve OpenRouter price and continue/})).toBeVisible();
      if(role==='A') {
        await page.keyboard.down('1');
        await page.waitForTimeout(800);
        await page.keyboard.down('1');
        expect(stack.requests().filter((r)=>r.model===model)).toHaveLength(before);
        await page.keyboard.up('1');
      }
      await expect(page.locator('#view')).toContainText(model);
      expect(stack.requests().filter((r)=>r.model===model)).toHaveLength(before);
      if(role==='A') await page.keyboard.press('1');
      else await page.getByRole('button',{name:/Approve OpenRouter price and continue/}).click();
      await waitState(page,'consented role finishes',(s)=>role==='Summary'?s.debate.summary.status==='done':s.debate.status==='finished');
      expect(stack.requests().filter((r)=>r.model===model)).toHaveLength(before+1);
      if(role==='Judge') {
        await expect(page.locator('.run-head')).toContainText('Judge: anthropic/claude-opus-latest');
        await expect(page.locator('.run-head')).not.toContainText('Judge: Muse');
      }
    } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
  });
}

test('routed summary consent survives late failure snapshots', async ({page}) => {
  const f=fixture(false,true); const stack=await startStack({env:{HOME:f.home,SQUAD_TEST_ADMISSION:testAdmission(f)}});
  const release: (()=>void)[]=[];
  let hold=true;
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await saveDebateSeat(page,f.bin,'Squad Leader');
    await debateCommand(page,{type:'debate_prepare',prompt:'Tabs or spaces?',rounds:1,...debateModels});
    await expect(page.locator('#consent-title')).toBeVisible(); await approve(page);
    await waitState(page,'completed debate before summary',(s)=>s.debate.status==='finished');
    await debateCommand(page,{type:'debate_summary'});
    await expect(page.locator('#consent-title')).toBeVisible(); await approve(page);
    const list=page.getByRole('list',{name:'The summary failed',exact:true});
    await expect(list).toBeVisible();
    await page.route('**/api/state',async route=>{
      const response=await route.fetch(); const body=await response.json();
      if(hold && body.debate.recovery?.decisions?.[0]==='fallback') await new Promise<void>(resolve=>release.push(resolve));
      await route.fulfill({response,json:body});
    });
    await list.getByRole('button',{name:'Check again',exact:true}).click();
    // Both background readers capture the failure before the recovery choice.
    // Holding all matching snapshots guarantees the sync reader participates.
    await expect.poll(()=>release.length,{timeout:5000}).toBeGreaterThanOrEqual(2);
    await list.getByRole('button').first().click();
    const consent=page.getByRole('button',{name:/Approve OpenRouter price and continue/});
    await expect(consent).toBeVisible();
    await page.evaluate(async()=>{
      const name='/assets/core.js';const {on}=await import(name);
      (window as any).__debateSyncs=0;
      on((kind:string,data:any)=>{if(kind==='event' && data.name==='sync') (window as any).__debateSyncs++;});
    });
    hold=false; release.splice(0).forEach(done=>done());
    await expect.poll(()=>page.evaluate(()=>(window as any).__debateSyncs)).toBeGreaterThan(0);
    const decisions=await page.evaluate(async()=>{const name='/assets/core.js';const {store}=await import(name);return store.state.debate.recovery.decisions;});
    expect(decisions).toEqual(['consent','back','stop']);
    await expect(consent).toBeVisible();
    expect(stack.requests().filter(r=>r.model==='~anthropic/claude-fable-latest')).toHaveLength(0);
    await consent.click();
    await waitState(page,'summary completes after current consent',(s)=>s.debate.summary.status==='done');
    expect(stack.requests().filter(r=>r.model==='~anthropic/claude-fable-latest')).toHaveLength(1);
  } finally {hold=false;release.splice(0).forEach(done=>done());await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

function testAdmission(f: ReturnType<typeof fixture>) {
  const sha = (file: string) => createHash('sha256').update(readFileSync(file)).digest('hex');
  const h = createHash('sha256').update('squad-runtime-v2');
  for (const name of ['.muse-version', 'muse-bin-fixture']) {
    const size = Buffer.alloc(8); size.writeBigUInt64LE(BigInt(Buffer.byteLength(name)));
    h.update(size).update(name).update(sha(path.join(path.dirname(f.bin),name)));
  }
  return JSON.stringify({platform:process.platform==='darwin'?'macos':'linux', binding:`Muse Code 1.4.28 (1.4.28-R10562.1):${sha(f.bin)}:${h.digest('hex')}:${sha('/usr/bin/python3')}`});
}

test('Phase 6 case 36: shared draft, health escape, D11, atomic save and live reload', async ({ page }) => {
  const f = fixture();
  const stack = await startStack({ env: { HOME: f.home, SQUAD_TEST_ADMISSION:testAdmission(f) } });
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
    await expect(page.getByLabel('Type a path', {exact:true})).toHaveValue(unsafe);
    await page.getByLabel('Type a path', { exact: true }).fill(f.bin.slice(0, -2));
    await page.getByRole('option', { name: f.bin, exact: true }).click();
    await page.getByRole('button', { name: 'Confirm path' }).click();
    await pick(page, /Accept.*recommended/);
    await expect(page.getByRole('heading', { name: '4. Pick a model' })).toBeVisible();
    await page.getByLabel('Type a model', { exact: true }).fill('-unsafe');
    await page.getByRole('button', { name: 'Use typed model' }).click();
    await expect(page.getByRole('region', { name: 'CLI seats walkthrough' }).getByRole('status')).toContainText('Model must not start with a dash');
    expect(existsSync(f.file)).toBe(false);
    await expect(page.getByLabel('Type a model', {exact:true})).toHaveValue('-unsafe');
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
    if (process.env.SQUAD_P6_EVIDENCE) await page.screenshot({path:path.join(process.env.SQUAD_P6_EVIDENCE,'web-shadow-first.png'),fullPage:true});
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


test('Phase 6 web seat run exposes plan quota recovery and priced fallback', async ({ page }) => {
  const f = fixture(false, true); let stack = await startStack({ env: { HOME: f.home, SQUAD_TEST_ADMISSION:testAdmission(f) } });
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
    await expect(page.getByRole('button',{name:/Retry/})).toHaveCount(0);
    await expect(page.locator('#tabpanel')).toContainText('muse · fixture-qa');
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



for(const phase of ['combine','ruling']) test(`admitted case 34: web ${phase} leader list has priced OpenRouter, no leave-out, and Back`, async ({page}) => {
 const f=fixture(false,true); const stack=await startStack({env:{HOME:f.home,SQUAD_TEST_ADMISSION:testAdmission(f)}});
 try {
  await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
  await planToWriters(page,'A tiny leader recovery plan');
  if(phase==='ruling') await combine(page);
  await configure(page,f.bin,'Squad Leader'); await pick(page,/CLI default/); await pick(page,/Check the login/);
  await expect(page.getByRole('heading',{name:'6. Save'})).toBeVisible(); await pick(page,/Save \(recommended\)/); await pick(page,/Return to Squad/);
  const next=page.getByRole('button',{name:phase==='ruling'?/Blow it up, price first/:/Combine into the Ultimate PRD/});
  await expect(next).toBeVisible(); await next.click(); await expect(page.locator('#consent-title')).toBeVisible(); await approve(page);
  await waitState(page,'leader recovery list',(s)=>(s.seat_recovery||[]).some((p:{seat:string})=>p.seat==='leader'));
  const region=page.getByRole('region',{name:'CLI seat recovery'});
  await expect(region.getByRole('button',{name:/Leave this seat out/})).toHaveCount(0);
  await expect(region.getByRole('button').first()).toContainText(/OpenRouter/); await expect(region.getByRole('button').first()).toContainText(/price shown next/); await expect(region.getByRole('button').first()).toContainText(/recommended/);
  await expect(region.getByRole('button').first()).toHaveAttribute('data-selected','true'); await expect(region.getByRole('button',{name:/Back/})).toBeVisible();
 } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

test('saved admitted test seat dispatches after restarting the web process', async ({ page }) => {
  const f=fixture(); let stack=await startStack({env:{HOME:f.home,SQUAD_TEST_ADMISSION:testAdmission(f)}});
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await configure(page,f.bin); await page.getByLabel('Type a model',{exact:true}).fill('saved-fixture');
    await page.getByRole('button',{name:'Use typed model'}).click(); await pick(page,/Check the login/); await pick(page,/Save \(recommended\)/);
    await expect(page.getByRole('heading',{name:'Seats saved'})).toBeVisible();
    const saved=readFileSync(f.file,'utf8'); await stack.stop();
    stack=await startStack({env:{HOME:f.home,SQUAD_TEST_ADMISSION:testAdmission(f)}});
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await openPlan(page); await page.locator('#idea').fill('A plan from a saved CLI seat'); await page.locator('#idea').press('Enter');
    expect(stack.requests()).toHaveLength(0); await approve(page);
    await waitState(page,'saved CLI seat finishes after process restart',s=>s.members.every((m:{writer:{status:string}})=>m.writer.status==='done'));
    expect(readFileSync(path.join(f.root,'probes'),'utf8')).toContain('--model saved-fixture');
    expect(stack.requests()).toHaveLength(5); expect(readFileSync(f.file,'utf8')).toBe(saved);
  } finally {await stack.stop();rmSync(f.root,{recursive:true,force:true});}
});

/** A Muse writer seat too small for the repository, and the Code Review repository screen open on it. */
async function toRepoScreen(page: import('@playwright/test').Page, stack: Awaited<ReturnType<typeof startStack>>, f: ReturnType<typeof fixture>) {
  writeFileSync(path.join(stack.work, 'src/big.rs'), '// a long comment line that makes this file far too large\n'.repeat(2000));
  await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
  await configure(page, f.bin); await pick(page, /CLI default/); await pick(page, /Check the login/);
  await pick(page, /Save \(recommended\)/); await pick(page, /Return to Squad/); await expect(menuHeading(page)).toBeVisible();
  await page.getByRole('list', { name: 'Start menu' }).getByRole('button', { name: /Code Review/ }).click();
  await page.locator('#repo-path').fill(stack.work);
}

test('a review too big for the plan seat offers the terminal folders box, with sizes and fits', async ({ page }) => {
  const f = fixture();
  const stack = await startStack({ env: { HOME: f.home, SQUAD_TEST_ADMISSION: testAdmission(f), SQUAD_CLI_MUSE_MAX_PROMPT_TOKENS: '12000' } });
  const shot = async (name: string) => {
    const dir = process.env.SQUAD_N34_EVIDENCE;
    if (!dir) return;
    for (const [size, width, height] of [['wide', 1280, 900], ['phone', 390, 844]] as const) {
      await page.setViewportSize({ width, height });
      await page.screenshot({ path: path.join(dir, `${name}-${size}.png`), fullPage: true });
    }
    await page.setViewportSize({ width: 1280, height: 900 });
  };
  try {
    await toRepoScreen(page, stack, f);
    // The start screen counts the code as the terminal does, not at its ceiling.
    const stats = page.locator('.scan dl');
    await expect(stats).toContainText('Tokens, about');
    await expect(stats).not.toContainText('at most');
    await expect(stats.locator('dd').last()).toHaveText(/^\d+(\.\d)?k$/);
    const counted = await stats.locator('dd').last().textContent();
    await shot('start');
    await page.getByRole('button', { name: /Read this repo/ }).click();
    const region = page.getByRole('region', { name: 'CLI seat recovery' });
    const limit = region.getByRole('button', { name: /Limit to some folders or files \(type-ahead\) \(recommended\)/ });
    await expect(limit).toBeVisible();
    await shot('recovery');
    await limit.click();
    await expect(page.getByRole('heading', { name: 'The code is too big for your plans' })).toBeVisible();
    // One number for one folder: the run screen counts it as the start screen did.
    await expect(page.locator('.packline')).toContainText(`about ${counted} tokens`);
    await expect(page.locator('#view')).toContainText(`This code is about ${counted} tokens.`);
    await expect(page.locator('#view')).toContainText(/seat takes up to about .* per run\./);
    const box = page.locator('#fit-paths');
    // Picking a folder shows what is inside it, not the list it was picked from.
    await box.fill('sr');
    await page.getByRole('option', { name: /^src\/ / }).click();
    await expect(box).toHaveValue('src/');
    await expect(page.getByRole('option', { name: /src\/lib\.rs .* fits$/ })).toBeVisible();
    await box.press('Escape');
    await box.press('ArrowDown');
    await expect(page.getByRole('option', { name: /src\/lib\.rs/ })).toBeVisible();
    await expect(page.getByRole('option', { name: /^src\/ / })).toHaveCount(0);
    await box.fill('src/');
    await expect(page.getByRole('option', { name: /src\/lib\.rs .* fits$/ })).toBeVisible();
    await expect(page.getByRole('option', { name: /src\/big\.rs/ })).not.toContainText('fits');
    await box.fill('src/big.rs');
    await expect(page.locator('#fit-line')).toContainText('too big for');
    // The first press on a choice called too big only says so; the second takes it anyway.
    const use = page.getByRole('button', { name: 'Use only these (recommended)' });
    await use.click();
    await expect(page.locator('#fit-line')).toContainText('press the button again');
    await use.click();
    // Refused again: the box comes back with what was typed.
    await expect(region).toContainText('This plan takes about');
    await expect(page.getByRole('heading', { name: 'The code is too big for your plans' })).toBeVisible();
    await shot('refused-again');
    // One file alone, so the choice is named for that.
    await region.getByRole('button', { name: /Choose other files \(type-ahead\)/ }).click();
    await expect(box).toHaveValue('src/big.rs');
    await box.fill('src/l');
    await shot('folders');
    await page.getByRole('option', { name: /src\/lib\.rs/ }).click();
    await expect(box).toHaveValue('src/lib.rs');
    await expect(page.locator('#fit-line')).toContainText('fits your plans.');
    // The list is closed, so the word that explains it is gone too.
    await expect(page.getByText('fits = small enough by itself')).toBeHidden();
    await box.focus();
    await expect(page.locator('#fit-line')).toContainText('fits your plans.');
    await page.getByRole('button', { name: 'Use only these (recommended)' }).click();
    await expect(page.locator('#consent-title')).toBeVisible();
    expect(stack.requests()).toHaveLength(0);
    // Nor did the plan seat get a prompt: only version, help, usage and settings were asked.
    const prompted = () => readFileSync(path.join(f.root, 'probes'), 'utf8').split('\n')
      .filter((call) => call && !['--version', '--help', 'usage --json', 'config status --json'].includes(call));
    expect(prompted()).toEqual([]);
    await approve(page);
    await expect.poll(() => prompted().length).toBeGreaterThan(0);
  } finally { await stack.stop(); rmSync(f.root, { recursive: true, force: true }); }
});

test('the folders box asks once per pause, names only what it shows, and closes when the server leaves it', async ({ page }) => {
  const f = fixture();
  const stack = await startStack({ env: { HOME: f.home, SQUAD_TEST_ADMISSION: testAdmission(f), SQUAD_CLI_MUSE_MAX_PROMPT_TOKENS: '12000' } });
  try {
    const failures: string[] = [];
    page.on('pageerror', (e) => failures.push(e.message));
    await toRepoScreen(page, stack, f);
    await page.getByRole('button', { name: /Read this repo/ }).click();
    await page.getByRole('button', { name: /Limit to some folders or files/ }).click();
    const box = page.locator('#fit-paths');
    await expect(page.locator('#fit-paths-list [role=option]').first()).toBeVisible();

    const asked: string[] = [];
    page.on('request', (r) => { if (r.url().includes('/api/repo/paths')) asked.push(r.url()); });
    await box.pressSequentially('src/lib', { delay: 15 });
    await expect(page.getByRole('option', { name: /src\/lib\.rs/ })).toBeVisible();
    expect(asked).toHaveLength(1);

    // Thirteen rows, and only the one that is not shown fits.
    const rows = Array.from({ length: 13 }, (_, i) => ({ path: `part-${i}`, size: '1 KB', fits: i === 12 }));
    await page.route('**/api/repo/paths?*', (r) => r.fulfill({ json: { rows, line: null } }));
    await box.fill('part');
    await expect(page.locator('#fit-paths-list [role=option]')).toHaveCount(12);
    await expect(page.getByText('fits = small enough by itself')).toBeHidden();

    // While the next answer is on its way, the last verdict is gone; a failed one says so.
    await page.unroute('**/api/repo/paths?*');
    await box.fill('src/lib.rs');
    await expect(page.locator('#fit-line')).toContainText('fits your plans.');
    let fail = () => {};
    const held = new Promise<void>((done) => { fail = done; });
    await page.route('**/api/repo/paths?*', async (r) => { await held; await r.abort(); });
    await box.fill('src/big.rs');
    await expect(page.locator('#fit-line')).toHaveText('');
    fail();
    await expect(page.locator('#fit-line')).toContainText('could not check this choice');
    await page.unroute('**/api/repo/paths?*');
    await page.route('**/api/repo/paths?*', (r) => r.fulfill({ json: { rows, line: null } }));
    await box.fill('part');
    await expect(page.locator('#fit-paths-list [role=option]')).toHaveCount(12);

    // The list fails right after a pick: nothing is left unhandled.
    await page.unroute('**/api/repo/paths?*');
    await page.route('**/api/repo/paths?*', (r) => r.abort());
    const failed = page.waitForEvent('requestfailed');
    await page.locator('#fit-paths-list [role=option]').first().click();
    await failed;

    // Another tab chooses the folders while the cursor is still in this box.
    await box.focus();
    await page.evaluate(async () => {
      const module = '/assets/core.js';
      const { act } = await import(module);
      await act({ type: 'fit_paths', paths: ['src/lib.rs'] });
    });
    await expect(page.locator('#consent-title')).toBeVisible();
    await expect(box).toHaveCount(0);
    expect(failures).toEqual([]);
  } finally { await stack.stop(); rmSync(f.root, { recursive: true, force: true }); }
});

test('a price on plans still lists a free OpenRouter writer', async ({ page }) => {
  const stack = await startStack();
  try {
    await page.goto(stack.url); await expect(menuHeading(page)).toBeVisible();
    await page.evaluate(async () => {
      const module = '/assets/views.js';
      const { consentPanel } = await import(module);
      const panel = consentPanel({
        scope: 'run', kind: 'members', key: 'k', title: 'Before the reviews are spent', total: 'free', free: true,
        money: 'Free: $0 on OpenRouter. 2 seats on your plans; uses plan quota.',
        lines: [
          { label: 'kimi', model: 'vendor/kimi:free', micros: 0, usd: '$0.00' },
          { label: 'Squad Leader', model: 'claude plan', micros: 0, usd: '$0.00' },
        ],
        contingent: [{ label: 'kimi', model: 'vendor/kimi:free', micros: 0, usd: '$0.00' }],
        skipped: [], notes: [],
      });
      document.querySelector('#view')!.replaceChildren(panel.el);
    });
    await expect(page.locator('table.prices')).toContainText('vendor/kimi:free');
    await expect(page.locator('table.prices')).not.toContainText('repairs');
    await expect(page.locator('table.prices')).not.toContainText('claude plan');
  } finally { await stack.stop(); }
});
