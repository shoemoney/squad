import { test, expect } from './support/fixtures';
import { approve, getPlanPrice, waitState } from './support/ui';
import type { Page } from '@playwright/test';

// The long waits: a writer's call is open for a while before its first word. The page must show that, from real
// facts (the call is open, the clock, the chunks), and must stay still with reduced motion or Effects off.
const SLOW = { mock: { MOCK_LEAD: '6', MOCK_DELAY: '0.05' } };

const railHash = (page: Page) => page.evaluate(() => {
  const c = document.querySelector('.rail-fx') as HTMLCanvasElement;
  const d = c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data;
  let hsh = 0; let lit = 0;
  for (let i = 3; i < d.length; i += 4 * 5) { hsh = (hsh * 31 + d[i]) | 0; if (d[i]) lit++; }
  return { hsh, lit };
});
const runningForever = (page: Page, scope: string) => page.evaluate((sel) => document.getAnimations().filter((a) => {
  const t = a.effect as KeyframeEffect | null; const el = t && (t.target as Element | null);
  return a.playState === 'running' && el && el.closest && el.closest(sel) && t!.getComputedTiming().iterations === Infinity;
}).length, scope);

async function startWriters(page: Page) {
  await getPlanPrice(page, 'A pocket garden planner');
  await approve(page);
  await expect(page.locator('.rail[data-open="true"] .rail-cell')).toHaveCount(6);
}

test.describe('live effects while calls are in flight', () => {
  test.use({ stackOptions: SLOW });

  test('motion on: cells, squad bar, panel edge and the trace all move while a writer is silent', async ({ app }) => {
    await startWriters(app);
    await expect(app.locator('.rail-cell[data-st="thinking"]').first()).toBeVisible();
    await expect(app.locator('.squadbar .sb-seg[data-st="live"]')).toHaveCount(6);
    await expect(app.locator('#tabpanel[data-alive="true"]')).toBeVisible();
    // the clock ticks (a fact, not a loop) and the canvas is redrawn (the scanner crosses the cells)
    const t0 = await app.locator('.rail-cell').first().locator('.rail-meta').textContent();
    const seen = new Set<number>();
    for (let i = 0; i < 6; i++) { seen.add((await railHash(app)).hsh); await app.waitForTimeout(160); }
    expect(seen.size, 'the trace canvas changes between frames').toBeGreaterThan(2);
    await expect(app.locator('.rail-cell').first().locator('.rail-meta')).not.toHaveText(t0 ?? '', { timeout: 5000 });
    expect(await runningForever(app, '.squadbar')).toBeGreaterThan(0);
    // chunks spike the trace: once words arrive the cell says writing and shows a count
    await expect(app.locator('.rail-cell[data-st="writing"]').first()).toBeVisible({ timeout: 30_000 });
    await expect(app.locator('.rail-cell[data-st="writing"] .rail-meta').first()).toContainText(/\d+(\.\d)?k?$|\d/);
    // when a draft lands the cell turns to landed; the bar segment goes solid
    await waitState(app, 'a writer done', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await expect(app.locator('.rail-cell[data-st="landed"]').first()).toBeVisible();
    await expect(app.locator('.squadbar .sb-seg[data-st="done"]').first()).toBeVisible();
    // a cell is a shortcut to that writer's tab
    await app.locator('.rail-cell').nth(2).click();
    await expect(app.locator('.tabs [role=tab]').nth(2)).toHaveAttribute('aria-selected', 'true');
  });

  test.describe('reduced motion', () => {
    test.use({ stackOptions: SLOW, contextOptions: { reducedMotion: 'reduce' } });
    test('nothing moves, but the counters and state marks still show the work', async ({ app }) => {
      await startWriters(app);
      await expect(app.locator('.rail-cell[data-st="thinking"]').first()).toBeVisible();
      await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
      expect(await runningForever(app, '.rail, .squadbar, #tabpanel, .tabs')).toBe(0);
      await expect.poll(async () => (await railHash(app)).lit, { message: 'the still bars are drawn' }).toBeGreaterThan(0);
      const a = await railHash(app); await app.waitForTimeout(500); const b = await railHash(app);
      expect(a.hsh, 'the canvas is a still bar, not a trace').toBe(b.hsh);
      const t0 = await app.locator('.rail-cell').first().locator('.rail-meta').textContent();
      await expect(app.locator('.rail-cell').first().locator('.rail-meta')).not.toHaveText(t0 ?? '', { timeout: 5000 }); // the clock still counts
      await expect(app.locator('.squadbar .sb-seg[data-st="live"]')).toHaveCount(6);
      const hatched = await app.locator('.squadbar .sb-seg[data-st="live"]').first().evaluate((e) => getComputedStyle(e).backgroundImage);
      expect(hatched).toContain('repeating-linear-gradient'); // live reads differently from done without motion
    });
  });

  test('Effects off turns the motion off, keeps the facts', async ({ app }) => {
    await app.evaluate(() => localStorage.setItem('squad-effects', 'off'));
    await app.reload();
    await expect(app.getByRole('heading', { name: 'What would you like to do?' })).toBeVisible();
    await startWriters(app);
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
    expect(await runningForever(app, '.rail, .squadbar, #tabpanel, .tabs')).toBe(0);
    await expect.poll(async () => (await railHash(app)).lit, { message: 'the still bars are drawn' }).toBeGreaterThan(0);
    const a = await railHash(app); await app.waitForTimeout(500);
    expect((await railHash(app)).hsh).toBe(a.hsh);
    await expect(app.locator('.rail-cell[data-st="thinking"] .rail-meta').first()).toContainText(':');
  });
});
