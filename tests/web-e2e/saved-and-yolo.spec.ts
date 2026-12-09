import { test, expect } from './support/fixtures';
import { approveButton, battleNumbers, fullPlan, getPlanPrice, menuHeading, menuOption, state, waitState } from './support/ui';

test.describe('saved runs', () => {
  test('a saved plan reopens with the same battle numbers, and its documents read', async ({ app }) => {
    await fullPlan(app, 'Saved plan with a fight');
    const before = await battleNumbers(app);
    expect(before.lanes.length).toBeGreaterThanOrEqual(5);
    expect(before.finale).toMatch(/\d+ findings?: \d+ accepted, \d+ rejected/);
    const s = await state(app);
    expect(s.blow.tally.found, 'the finale counts every finding the lanes counted').toBe(
      before.lanes.reduce((n: number, l: { hits: string }) => n + (Number(l.hits) || 0), 0));

    await app.locator('.finale').getByRole('button', { name: 'New plan' }).click();
    await app.keyboard.press('Escape');
    await app.keyboard.press('Escape');
    await expect(menuHeading(app)).toBeVisible();
    await menuOption(app, 7).click();
    await expect(app.getByRole('heading', { name: 'Open a saved plan or debate' })).toBeVisible();
    await app.locator('#saved-filter').fill('fight');
    const row = app.locator('#saved-list .row-btn').first();
    await expect(row).toContainText('saved-plan-with-a-fight');
    await expect(row).toContainText('6 writer PRDs');
    await expect(row).toContainText('Ultimate yes');
    await row.click();

    await expect(app.getByText('Opened from disk')).toBeVisible();
    await waitState(app, 'opened', (st) => st.blow.rule.status === 'done' && st.combine.status === 'done');
    const after = await battleNumbers(app);
    expect(after.lanes).toEqual(before.lanes);
    expect(after.finale).toBe(before.finale);

    // The reader opens a saved document and Esc closes it.
    await app.getByRole('button', { name: /^Read v2|^Read the Ultimate/ }).first().click();
    await expect(app.locator('.doc, .reader').first()).toBeVisible();
    await app.keyboard.press('Escape');
    await expect(app.getByRole('tab', { name: /^Blow it up/ })).toBeVisible();
  });

  test('an empty Saved list says so and offers a way on', async ({ app }) => {
    await menuOption(app, 7).click();
    await expect(app.getByText('No saved plans or debates yet')).toBeVisible();
    await app.keyboard.press('1');
    await expect(app.getByRole('heading', { name: 'What do you want to plan?' })).toBeVisible();
  });
});

test.describe('YOLO', () => {
  test.use({ stackOptions: { args: ['-y'] } });

  test('squad -y starts with YOLO on, skips the price screens and leaves .env alone', async ({ app, stack }) => {
    await expect(app.locator('#yolo-switch')).toHaveAttribute('aria-checked', 'true');
    await app.keyboard.press('1');
    await app.locator('#idea').fill('YOLO skips the price');
    // Any price screen, at any point of the run, would set this flag.
    await app.evaluate(() => {
      (window as unknown as { __sawPrice: boolean }).__sawPrice = false;
      new MutationObserver(() => { if (document.getElementById('consent-title')) (window as unknown as { __sawPrice: boolean }).__sawPrice = true; })
        .observe(document.body, { childList: true, subtree: true });
    });
    await app.locator('#idea').press('Enter');
    await expect(app.locator('.chip.running', { hasText: 'YOLO is approving prices for this run' })).toBeVisible();
    // YOLO also approves the combine and Blow it up: the whole run goes through on its own.
    await waitState(app, 'finished', (s) => s.blow.rule.status === 'done');
    await expect(app.getByRole('heading', { name: 'Your plan is ready' })).toBeVisible();
    expect(await app.evaluate(() => (window as unknown as { __sawPrice: boolean }).__sawPrice), 'no price screen appeared').toBe(false);
    expect((await state(app)).quote).toBeNull();
    expect(stack.sentText().some((t) => t.includes('YOLO skips the price'))).toBe(true);
    const { existsSync } = await import('node:fs');
    expect(existsSync(`${stack.work}/.env`), 'squad wrote no .env').toBe(false);
  });
});

test.describe('YOLO from the switch', () => {
  test('the switch and the Y key toggle it; a price screen appears again when it is off', async ({ app }) => {
    const sw = app.locator('#yolo-switch');
    await expect(sw).toHaveAttribute('aria-checked', 'false');
    await app.keyboard.press('Shift+Y');
    await expect(sw).toHaveAttribute('aria-checked', 'true');
    await sw.click();
    await expect(sw).toHaveAttribute('aria-checked', 'false');
    await getPlanPrice(app, 'Price again');
    await expect(approveButton(app)).toBeVisible();
  });
});

test.describe('daily cap', () => {
  test.use({ stackOptions: { env: { SQUAD_DAILY_MAX_USD: '0.05' } } });

  test('a price above what is left today carries the cap warning', async ({ app }) => {
    await getPlanPrice(app, 'Expensive idea');
    await expect(app.locator('.cap-line')).toContainText('This can stop at your $0.05 daily cap');
  });
});

test.describe('daily cap, roomy', () => {
  test('no warning when the worst case fits under the cap', async ({ app }) => {
    await getPlanPrice(app, 'Cheap enough');
    await expect(app.locator('.cap-line')).toHaveCount(0);
  });
});

test.describe('YOLO with a small daily cap', () => {
  test.use({ stackOptions: { args: ['-y'], env: { SQUAD_DAILY_MAX_USD: '0.05' } } });

  test('YOLO does not get past the cap: the run is held and nothing is sent', async ({ app, stack }) => {
    await app.keyboard.press('1');
    await app.locator('#idea').fill('YOLO against a tiny cap');
    await app.locator('#idea').press('Enter');
    await expect(app.locator('.notice')).toContainText('YOLO stopped. This would pass your daily cap');
    await expect(app.locator('.notice')).toContainText('Nothing was sent.');
    expect(stack.requests()).toHaveLength(0);
    expect((await state(app)).quote).toBeNull();
  });
});
