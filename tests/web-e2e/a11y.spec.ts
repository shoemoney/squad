import { test, expect } from './support/fixtures';
import {
  approve, battleNumbers, blowItUp, combine, contrastMin, escapeToMenu, finishOverlayCheck, fullPlan, getPlanPrice, menuHeading, menuOption,
  noHorizontalOverflow, planToWriters, startOverlayCheck, state, waitState,
} from './support/ui';

test.describe('keyboard', () => {
  test('digits pick options on the menu and on the price screen; Esc goes back', async ({ app, stack }) => {
    await expect(menuOption(app, 1)).toBeFocused();
    await app.keyboard.press('3');
    await expect(app.getByRole('heading', { name: 'Which repository should the squad review?' })).toBeVisible();
    await escapeToMenu(app);
    for (const [key, title] of [['5', 'Pick a fight'], ['6', 'Choose the models and the rounds'], ['7', 'Open a saved plan or debate'], ['4', 'Which page should the squad review?'], ['1', 'What do you want to plan?']]) {
      await escapeToMenu(app);
      await app.keyboard.press(key);
      await expect(app.getByRole('heading', { name: title })).toBeVisible();
    }
    await app.locator('#idea').fill('Digits all the way');
    await app.locator('#idea').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible();
    await app.waitForTimeout(800); // past the key guard
    await app.keyboard.press('2'); // option 2 is Cancel
    await expect(app.locator('#consent-title')).toHaveCount(0);
    expect(stack.requests()).toHaveLength(0);
    await app.locator('#idea').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible();
    await app.waitForTimeout(800);
    await app.keyboard.press('1'); // option 1 approves
    await waitState(app, 'writers started', (s) => s.members.length > 0 && s.quote === null);
  });

  test('the ? key opens the shortcut list and Esc closes it', async ({ app }) => {
    await app.keyboard.press('?');
    await expect(app.getByRole('dialog')).toContainText('Keyboard shortcuts');
    await app.keyboard.press('Escape');
    await expect(app.getByRole('dialog')).toHaveCount(0);
  });
});

for (const vp of [{ width: 390, height: 844 }, { width: 1440, height: 900 }]) {
  test.describe(`viewport ${vp.width}x${vp.height}`, () => {
    test.use({ viewport: vp });

    test('no screen of a whole plan run scrolls sideways', async ({ app }) => {
      await noHorizontalOverflow(app);
      await menuOption(app, 1).click();
      await noHorizontalOverflow(app);
      await app.locator('#idea').fill('A very long unbroken word: ' + 'supercalifragilistic'.repeat(8) + ' and then some more words to wrap');
      await app.locator('#idea').press('Enter');
      await expect(app.locator('#consent-title')).toBeVisible();
      await noHorizontalOverflow(app);
      await approve(app);
      await waitState(app, 'writers', (s) => s.members.length > 0);
      await noHorizontalOverflow(app);
      await waitState(app, 'writers done', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
      await noHorizontalOverflow(app);
      await combine(app);
      await noHorizontalOverflow(app);
      await blowItUp(app);
      await expect(app.getByRole('heading', { name: 'Your plan is ready' })).toBeVisible();
      await noHorizontalOverflow(app);
      await app.getByRole('tab', { name: /^Blow it up/ }).click();
      await noHorizontalOverflow(app);
      await app.getByRole('tab', { name: /^Ultimate/ }).click();
      await noHorizontalOverflow(app);
    });

    test('menu, saved, debate and keyboard-shortcut screens fit too', async ({ app }) => {
      await app.keyboard.press('?');
      await noHorizontalOverflow(app);
      await app.keyboard.press('Escape');
      for (const [n, title] of [[7, 'Open a saved plan or debate'], [5, 'Pick a fight'], [6, 'Choose the models and the rounds'], [3, 'Which repository should the squad review?'], [4, 'Which page should the squad review?']] as const) {
        await menuOption(app, n).click();
        await expect(app.getByRole('heading', { name: title })).toBeVisible();
        await noHorizontalOverflow(app);
        await escapeToMenu(app);
      }
    });
  });
}

test.describe('effects and reduced motion', () => {
  test('the Effects toggle turns motion off and on, and the choice is kept across a reload', async ({ app }) => {
    const toggle = app.locator('#fx-toggle');
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'full');
    await expect(toggle).toHaveText('Effects: on (turn off)');
    await toggle.click();
    await expect(toggle).toHaveText('Effects: off (turn on)');
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
    await app.reload();
    await expect(menuHeading(app)).toBeVisible();
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
    await app.locator('#fx-toggle').click();
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'full');
  });

  test.describe('system asks for less motion', () => {
    test.use({ stackOptions: { mock: { MOCK_DELAY: '0.02' } }, contextOptions: { reducedMotion: 'reduce' } });

    test('no sparks are drawn, the Effects toggle says why it is idle, and every status still shows as text', async ({ app }) => {
      await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
      const toggle = app.locator('#fx-toggle');
      await expect(toggle).toHaveText('Effects: calm (your system asks for less motion)');
      await expect(toggle).toHaveAttribute('aria-disabled', 'true');
      await toggle.click({ force: true }).catch(() => {});
      await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');

      await planToWriters(app, 'Calm run');
      await combine(app);
      await startOverlayCheck(app);
      await blowItUp(app);
      const check = await finishOverlayCheck(app);
      expect(check.activeSamples, 'no spark was ever drawn').toBe(0);
      expect(check.overlaps).toEqual([]);
      // The fight still reports in words and numbers.
      const { lanes, finale } = await battleNumbers(app);
      expect(lanes.length).toBeGreaterThanOrEqual(5);
      expect(finale).toMatch(/\d+ findings?: \d+ accepted/);
      await expect(app.getByRole('tab', { name: /^Ultimate done/ })).toBeVisible(); // the status is words, not only a colour
      await expect(app.getByRole('tab', { name: /^Blow it up done/ })).toBeVisible();
      // No animation is left running on the page.
      const running = await app.evaluate(() => document.getAnimations().filter((a) => a.playState === 'running' && a.effect && (a.effect as KeyframeEffect).getTiming().iterations === Infinity).length);
      expect(running, 'endless animations running under reduced motion').toBe(0);
    });
  });
});

test.describe('overlay and contrast self-checks', () => {
  test.use({ stackOptions: { mock: { MOCK_DELAY: '0.02' } } });

  test('during a combine and Blow it up no overlay crosses text and sparks do appear (overlay-check), and contrast stays at 4.5 or better on every screen (contrast-check)', async ({ app }) => {
    const seen: { screen: string; min: number | null }[] = [];
    const contrast = async (screen: string) => {
      const c = await contrastMin(app);
      seen.push({ screen, min: c.min });
      expect(c.min, `${screen}: ${JSON.stringify(c.worst.slice(0, 2))}`).toBeGreaterThanOrEqual(4.5);
    };
    await contrast('menu');
    await menuOption(app, 1).click();
    await contrast('idea');
    await app.locator('#idea').fill('Check the contrast and the overlays');
    await app.locator('#idea').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible();
    await contrast('price');
    await approve(app);
    await waitState(app, 'writers running', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'running'));
    await contrast('writers streaming');
    await waitState(app, 'writers done', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await contrast('writers done');

    await startOverlayCheck(app);
    await app.getByRole('button', { name: /Combine into the Ultimate PRD/ }).click();
    await approve(app);
    await waitState(app, 'combine done', (s) => s.combine.status === 'done');
    await contrast('combine done');
    await blowItUp(app);
    await expect(app.getByRole('heading', { name: 'Your plan is ready' })).toBeVisible();
    const check = await finishOverlayCheck(app);
    expect(check.samples).toBeGreaterThan(10);
    expect(check.overlaps, 'overlays over text').toEqual([]);
    expect(check.canvasOverlaps, 'sparks over text').toEqual([]);
    expect(check.activeSamples, 'sparks were drawn at some point: a pass with none proves nothing').toBeGreaterThan(0);
    await contrast('finale');
    await app.getByRole('tab', { name: /^Blow it up/ }).click();
    await contrast('battle');
    expect(seen.length).toBeGreaterThanOrEqual(8);
  });

  test('every theme in the picker keeps text at 4.5 or better', async ({ app }) => {
    await contrastMin(app); // installs the check
    const all = await app.evaluate(() => (window as unknown as { squadContrast: { allThemes(ms: number): Promise<Record<string, { min: number | null; worst: unknown }>> } }).squadContrast.allThemes(200));
    expect(Object.keys(all).length).toBeGreaterThanOrEqual(18);
    for (const [theme, r] of Object.entries(all)) expect(r.min, `${theme}: ${JSON.stringify(r.worst)}`).toBeGreaterThanOrEqual(4.5);
  });
});
