import { expect, type Page, type Locator } from '@playwright/test';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { repoRoot } from './stack';

// eslint-disable-next-line @typescript-eslint/no-explicit-any
export type State = any;

/** The server's view of the run: what the page itself is drawn from. */
export async function state(page: Page): Promise<State> {
  return page.evaluate(async () => (await fetch('/api/state', { credentials: 'same-origin' })).json());
}

/** Waits (polling the server state, not sleeping) until `pred` holds. */
export async function waitState(page: Page, what: string, pred: (s: State) => boolean, timeout = 90_000) {
  await expect.poll(async () => pred(await state(page)), { message: what, timeout, intervals: [100, 200, 400] }).toBe(true);
}

export const menuOption = (page: Page, n: number): Locator => page.getByRole('list', { name: 'Start menu' }).getByRole('button').nth(n - 1);

/** The one primary choice on a price screen. */
export const approveButton = (page: Page) => page.getByRole('button', { name: /^\d?\s*(Approve this price|Approve and ask me first|Start and ask me first|Start, free|Call it again)/ });

export async function openPlan(page: Page) {
  await page.keyboard.press('1');
  await expect(page.getByRole('heading', { name: 'What do you want to plan?' })).toBeVisible();
}

/** Types an idea, gets the price, and waits for the price screen. */
export async function getPlanPrice(page: Page, idea: string) {
  await openPlan(page);
  await page.locator('#idea').fill(idea);
  await page.locator('#idea').press('Enter');
  await expect(page.locator('#consent-title')).toBeVisible();
}

export async function approve(page: Page) {
  await approveButton(page).click();
}

/** Plan My Idea from the menu to "every writer is in". */
export async function planToWriters(page: Page, idea: string) {
  await getPlanPrice(page, idea);
  await approve(page);
  await waitState(page, 'every writer finished', (s) => s.members.length > 0 && s.members.every((m: State) => ['done', 'failed', 'skipped'].includes(m.writer.status)));
}

export async function combine(page: Page) {
  await page.getByRole('button', { name: /Combine into the Ultimate PRD/ }).click();
  await expect(page.locator('#consent-title')).toHaveText('Before the combine is spent');
  await approve(page);
  await waitState(page, 'combine done', (s) => s.combine.status === 'done');
}

export async function blowItUp(page: Page) {
  await page.getByRole('button', { name: /Blow it up, price first/ }).click();
  await expect(page.locator('#consent-title')).toHaveText('Before Blow it up is spent');
  await approve(page);
  await waitState(page, 'blow it up done', (s) => s.blow.rule.status === 'done');
}

/** Everything in the page's own contrast check, in the theme now showing. Needs scripts/dev/contrast-check.js. */
export async function installChecks(page: Page) {
  const read = (f: string) => readFileSync(path.join(repoRoot, 'scripts/dev', f), 'utf8');
  await page.evaluate(read('contrast-check.js'));
}

export async function contrastMin(page: Page): Promise<{ min: number | null; worst: unknown[] }> {
  if ((await page.evaluate(() => typeof (window as unknown as { squadContrast?: unknown }).squadContrast)) === 'undefined') await installChecks(page);
  // Entrance fades and milestone cards read as pale text while they move: let every finite animation end first.
  await expect.poll(() => page.evaluate(() => document.getAnimations().filter((a) => a.playState === 'running' && Number.isFinite(a.effect?.getComputedTiming().endTime as number)).length),
    { message: 'animations settle', timeout: 15_000 }).toBe(0);
  return page.evaluate(() => (window as unknown as { squadContrast(): { min: number | null; worst: unknown[] } }).squadContrast());
}

export async function startOverlayCheck(page: Page, seconds = 600) {
  const src = readFileSync(path.join(repoRoot, 'scripts/dev/overlay-check.js'), 'utf8');
  await page.evaluate((s) => { (window as unknown as { __overlaySeconds: number }).__overlaySeconds = s; }, seconds);
  await page.evaluate(src);
}

export async function finishOverlayCheck(page: Page): Promise<{ samples: number; activeSamples: number; overlaps: string[]; canvasOverlaps: string[] }> {
  return page.evaluate(() => (window as unknown as { __overlayFinish(): never }).__overlayFinish());
}

export async function noHorizontalOverflow(page: Page) {
  const wide = await page.evaluate(() => {
    const d = document.documentElement;
    return { scroll: d.scrollWidth, client: d.clientWidth, body: document.body.scrollWidth };
  });
  expect(wide.scroll, `page is ${wide.scroll}px wide in a ${wide.client}px window`).toBeLessThanOrEqual(wide.client);
  expect(wide.body).toBeLessThanOrEqual(wide.client);
}

/** Sends an action the way the page does (with the session's CSRF value) and returns the HTTP status and body. */
export async function cmd(page: Page, action: Record<string, unknown>): Promise<{ status: number; body: State }> {
  return page.evaluate(async (a) => {
    const csrf = (await (await fetch('/api/session', { credentials: 'same-origin' })).json()).csrf;
    const r = await fetch('/api/cmd', { method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/json', 'X-Squad-Session': csrf }, body: JSON.stringify({ request_id: 'e2e-' + Math.random().toString(36).slice(2), action: a }) });
    let body = null;
    try { body = await r.json(); } catch { /* none */ }
    return { status: r.status, body };
  }, action);
}

export const menuHeading = (page: Page) => page.getByRole('heading', { name: 'What would you like to do?' });

/** Plan My Idea all the way to the finale. */
export async function fullPlan(page: Page, idea: string) {
  await planToWriters(page, idea);
  await combine(page);
  await blowItUp(page);
  await expect(page.getByRole('heading', { name: 'Your plan is ready' })).toBeVisible();
}

/** The numbers the Blow it up fight shows: hits per attacker lane, and the finale's sentence. */
export async function battleNumbers(page: Page) {
  await page.getByRole('tab', { name: /^Blow it up/ }).click();
  const lanes = await page.locator('.lane').evaluateAll((els) => els.map((e) => ({
    who: e.querySelector('strong')?.textContent ?? '',
    hits: e.querySelector('.lane-hits')?.textContent ?? '',
  })));
  const finale = (await page.locator('.finale .lead').first().textContent()) ?? '';
  return { lanes, finale };
}

/** Esc until the start menu shows: a screen may need one press to close a list and another to go back. */
export async function escapeToMenu(page: Page) {
  for (let i = 0; i < 4; i++) {
    if (await menuHeading(page).isVisible()) return;
    await page.keyboard.press('Escape');
    await page.waitForTimeout(150);
  }
  await expect(menuHeading(page)).toBeVisible();
}
