import { test, expect } from './support/fixtures';
import { cmd, approve, approveButton, blowItUp, combine, getPlanPrice, openPlan, planToWriters, state, waitState } from './support/ui';

const IDEA = 'A pocket "garden" planner & <b>reminder</b> app: it nags me on rainy days, in ünïcode\nsecond line: keep it offline';

test.describe('Plan My Idea', () => {
  test('end to end: price, Enter guard, approve, writers, combine, Blow it up, finale, copy hand-off', async ({ browserName, app, stack, consoleErrors }) => {
    await openPlan(app);
    await app.locator('#idea').fill(IDEA);

    // Watch for the price screen and press Enter in the same breath: the 700 ms guard must swallow it.
    const early = app.evaluate(() => new Promise<void>((resolve) => {
      const seen = new MutationObserver(() => {
        if (document.getElementById('consent-title')) {
          seen.disconnect();
          document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
          resolve();
        }
      });
      seen.observe(document.body, { childList: true, subtree: true });
    }));
    await app.locator('#idea').press('Enter');
    await early;

    // The price is on screen: total, typical cost, the table, and nothing has been approved.
    await expect(app.locator('#consent-title')).toHaveText('Before anything is spent');
    await expect(app.getByText('Worst-case total, retries included')).toBeVisible();
    await expect(app.getByText('Typical cost, about')).toBeVisible();
    await expect(app.locator('table.prices tbody tr')).not.toHaveCount(0);
    await app.waitForTimeout(1000); // past the guard: still waiting, because the early Enter did nothing
    expect((await state(app)).quote).not.toBeNull();
    expect(stack.requests().length, 'no model call before approval').toBe(0);
    await expect(app.locator('#consent-title')).toBeVisible();

    // Hold the first content chunk until the page renders it: a loaded browser
    // may otherwise observe only the final draft after the short mock finishes.
    stack.holdStreams();
    // Enter on the focused approve button now approves.
    await expect(approveButton(app)).toBeEnabled();
    await expect(approveButton(app)).toBeFocused();
    await app.keyboard.press('Enter');

    // Writers stream: a live panel holds words while its writer is still running.
    try {
      await expect(app.locator('pre.stream[aria-label$="streaming"]').first()).not.toBeEmpty({ timeout: 30_000 });
    } finally {
      stack.releaseStreams();
    }
    await expect(app.locator('.tabs [role=tab]')).toHaveCount(8); // six writers, Ultimate, Blow it up
    await waitState(app, 'writers finished', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    expect(await app.locator('h1.idea').textContent()).toContain('A pocket "garden" planner & <b>reminder</b> app');
    await expect(app.locator('h1.idea b')).toHaveCount(0); // user text is never markup

    await combine(app);
    await expect(app.getByRole('button', { name: /Blow it up, price first/ })).toBeVisible();
    await blowItUp(app);

    // Finale and hand-off.
    await expect(app.getByRole('heading', { name: 'Your plan is ready' })).toBeVisible();
    await expect(app.locator('.finale .lead').first()).toContainText(/\d+ findings?: \d+ accepted, \d+ rejected/);
    // Finale can repaint while the hand-off request is in flight. Capture the
    // ready text in the same retrying assertion that verifies its content.
    let shown = '';
    await expect(async () => {
      shown = (await app.locator('pre[aria-label="The hand-off prompt"]').textContent()) ?? '';
      expect(shown.length).toBeGreaterThan(50);
      expect(shown).toContain('I just made a plan with Squad:');
    }).toPass({ timeout: 20_000 });
    // Record what the page hands to the clipboard (WebKit has no clipboard-read permission), then call through.
    await app.evaluate(() => {
      const w = window as unknown as { __copied: string[] };
      w.__copied = [];
      const real = navigator.clipboard.writeText.bind(navigator.clipboard);
      navigator.clipboard.writeText = (t: string) => { w.__copied.push(t); return real(t); };
    });
    await app.getByRole('button', { name: /^Copy the prompt$/ }).click();
    await expect(app.locator('#toasts')).toContainText('Prompt copied. Paste it into your coding agent.');
    expect(await app.evaluate(() => (window as unknown as { __copied: string[] }).__copied)).toEqual([shown]);
    if (browserName === 'chromium') expect(await app.evaluate(() => navigator.clipboard.readText())).toBe(shown);

    // The text sent to the writers is the text typed (trimmed), byte for byte.
    const typed = IDEA.trim();
    const writerCalls = stack.requests().filter((r) => r.messages.some((m) => typeof m.content === 'string' && m.content.includes(typed)));
    expect(writerCalls.length, 'every writer got the idea as typed').toBeGreaterThanOrEqual(6);
    expect(new Set(writerCalls.map((r) => r.model)).size).toBeGreaterThanOrEqual(6);
    expect(consoleErrors).toEqual([]);

    // A second plan starts with an empty box.
    await app.locator('.finale').getByRole('button', { name: 'New plan' }).click();
    await expect(app.getByRole('heading', { name: 'What do you want to plan?' })).toBeVisible();
    await expect(app.locator('#idea')).toHaveValue('');
  });

  test('cancel at the price keeps the idea; Esc and Back return to the menu', async ({ app, stack }) => {
    await getPlanPrice(app, 'Keep this idea after cancel');
    await app.keyboard.press('Escape'); // Esc on the price screen is "Cancel. Nothing is sent."
    await expect(app.getByRole('heading', { name: 'What do you want to plan?' })).toBeVisible();
    await expect(app.locator('#idea')).toHaveValue('Keep this idea after cancel');
    expect(stack.requests()).toHaveLength(0);

    // Price again and cancel with the button.
    await app.locator('#idea').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible();
    await app.getByRole('button', { name: /Cancel\. Nothing is sent\./ }).click();
    await expect(app.locator('#idea')).toHaveValue('Keep this idea after cancel');

    // Esc from the idea box, then Back from a fresh visit.
    await app.keyboard.press('Escape'); // leaves the textarea
    await app.keyboard.press('Escape');
    await expect(app.getByRole('heading', { name: 'What would you like to do?' })).toBeVisible();
    await app.keyboard.press('1');
    await app.getByRole('button', { name: /^Back/ }).click();
    await expect(app.getByRole('heading', { name: 'What would you like to do?' })).toBeVisible();
    expect(stack.requests()).toHaveLength(0);
  });

  test('an empty idea is refused with words, and a stale price cannot be approved twice', async ({ app, stack }) => {
    await openPlan(app);
    await app.locator('#idea').press('Enter');
    await expect(app.getByText('Type your idea first, then get the price.')).toBeVisible();
    await app.locator('#idea').fill('Double approve');
    await app.locator('#idea').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible();
    const key = (await state(app)).quote.key;
    await approve(app);
    await waitState(app, 'running', (s) => s.members.length > 0);
    // The same key again: the server answers 409 and spends nothing more.
    expect((await cmd(app, { type: 'approve', key })).status).toBe(409);
    await waitState(app, 'writers finished', (s) => s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    const calls = stack.requests().filter((r) => JSON.stringify(r.messages).includes('Double approve')).length;
    expect(calls).toBe(6);
  });

});

test.describe('a writer that fails once', () => {
  test.use({ stackOptions: { mock: { MOCK_FAIL: 'grok' } } });

  test('a failing writer shows the retry, and the run still completes', async ({ app, stack }) => {
    await planToWriters(app, 'Retry me');
    // Squad called Grok again by itself after the 500; the writer's panel says so.
    const grok = stack.requests().filter((r) => r.model.includes('grok'));
    expect(grok.length, 'grok was called twice: the failure and the retry').toBeGreaterThanOrEqual(2);
    await app.getByRole('tab', { name: /^Grok/ }).click();
    await expect(app.locator('.chip.retried')).toHaveText(/retried once/);
    await expect(app.getByRole('button', { name: /Combine into the Ultimate PRD/ })).toBeVisible();
  });
});
