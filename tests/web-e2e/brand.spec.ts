import { test, expect } from './support/fixtures';
import { startStack } from './support/stack';
import { menuHeading, noHorizontalOverflow } from './support/ui';

test('the brand mark is the crew svg, not the letter S', async ({ app }) => {
  const mark = app.locator('.brand .mark');
  await expect(mark.locator('svg')).toHaveCount(1);
  await expect(mark).toHaveText('');
  await expect(mark).toHaveAttribute('aria-hidden', 'true');
  expect(await mark.locator('svg circle').count()).toBeGreaterThanOrEqual(4);
  const box = await mark.locator('svg').boundingBox();
  expect(box!.width).toBeGreaterThan(20);
  const icon = await app.locator('link[rel="icon"]').getAttribute('href');
  expect(icon).toContain('data:image/svg+xml');
  expect(decodeURIComponent(icon!)).toContain('#4A9EF5');
});

test('signing in again reloads the page so new scripts load, and cannot loop', async ({ browser }) => {
  const stack = await startStack({ all: true });
  try {
    const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
    const page = await ctx.newPage();
    let loads = 0;
    page.on('load', () => { loads += 1; });
    await page.goto(stack.url);
    await page.locator('#token').fill(stack.token);
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(menuHeading(page)).toBeVisible();
    // The server "restarted": the session is gone, the tab still holds the old scripts.
    await page.evaluate(() => sessionStorage.clear());
    await page.reload();
    await expect(page.getByRole('heading', { name: 'Sign in to Squad' })).toBeVisible();
    await page.evaluate(() => { (window as unknown as { __old: boolean }).__old = true; });
    const before = loads;
    await page.locator('#token').fill(stack.token);
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(menuHeading(page)).toBeVisible();
    expect(await page.evaluate(() => (window as unknown as { __old?: boolean }).__old), 'the page was reloaded').toBeUndefined();
    expect(loads).toBe(before + 1);
    // Wrong token: no reload, an error.
    await page.evaluate(() => sessionStorage.clear());
    await page.reload();
    await page.locator('#token').fill('x'.repeat(40));
    await page.getByRole('button', { name: 'Sign in' }).click();
    await expect(page.locator('#login-error')).toContainText('not valid');
    await page.waitForTimeout(500);
  } finally { await stack.stop(); }
});

for (const width of [360, 390]) {
  for (const yolo of [false, true]) {
    test.describe(`phone ${width}px, YOLO ${yolo ? 'on' : 'off'}`, () => {
      test.use({ viewport: { width, height: 844 }, stackOptions: { args: yolo ? ['-y'] : [], env: { SQUAD_DAILY_MAX_USD: '150' } } });
      test('the whole budget amount is readable and clear of the YOLO switch', async ({ app }) => {
        const num = app.locator('.budget-num');
        await expect(num).toContainText('$');
        const r = await app.evaluate(() => {
          const rect = (s: string) => document.querySelector(s)!.getBoundingClientRect();
          const n = document.querySelector('.budget-num') as HTMLElement;
          const b = rect('#budget'); const y = rect('#yolo-box'); const t = rect('.theme-box');
          return { numRight: n.getBoundingClientRect().left + n.scrollWidth, budgetRight: b.right, yoloLeft: y.left, yoloRight: y.right, themeLeft: t.left, themeRight: t.right, vw: window.innerWidth };
        });
        expect(r.numRight, 'amount fits its box').toBeLessThanOrEqual(r.budgetRight + 0.5);
        expect(r.budgetRight, 'budget clear of YOLO').toBeLessThanOrEqual(r.yoloLeft + 0.5);
        expect(r.yoloRight).toBeLessThanOrEqual(r.themeLeft + 0.5);
        expect(r.themeRight).toBeLessThanOrEqual(r.vw);
        await noHorizontalOverflow(app);
      });
    });
  }
}
