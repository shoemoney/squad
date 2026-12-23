// Ask me first: the questions between the price and the combine. Needs the server side of the feature.
import type { Page } from '@playwright/test';
import { test, expect } from './support/fixtures';
import type { Stack } from './support/stack';
import { approve, noHorizontalOverflow, planToWriters, state, waitState, type State } from './support/ui';

const Q1 = 'Should it work without an account?';
const Q2 = 'Who can change a shared plot?';

/** Every writer in, then the price screen that covers the questions. */
async function toPrice(app: Page) {
  await planToWriters(app, 'A pocket garden planner I share with my neighbours');
  await app.getByRole('button', { name: /Combine into the Ultimate PRD/ }).click();
  await expect(app.locator('#consent-title')).toHaveText('Before the combine is spent');
  await expect(app.getByRole('button', { name: /Approve and ask me first \(recommended\)/ })).toBeVisible();
  await expect(app.getByText('asks you up to 5 questions')).toBeVisible();
}

async function toQuestions(app: Page) {
  await toPrice(app);
  await approve(app);
  await expect(app.getByRole('group', { name: Q1 })).toBeVisible();
}

const combined = (app: Page) => waitState(app, 'combine done', (s) => s.combine.status === 'done');
const askCalls = (stack: Stack) => stack.sentText().filter((t) => t.includes('most important disagreements'));
const decided = (stack: Stack) => stack.sentText().filter((t) => t.includes('USER DECISIONS (final):'));
const next = (app: Page) => app.locator('#ask-next').click();
const send = (app: Page) => app.getByRole('button', { name: /Combine with these answers/ }).click();

test.describe('ask me first', () => {
  test.use({ stackOptions: { ask: true } });

  test('approve, answer each question, review, combine', async ({ app, stack, consoleErrors }) => {
    await toQuestions(app);
    await expect(app.getByRole('heading', { name: 'Question 1 of 2' })).toBeVisible();
    await expect(app.getByRole('radio', { name: 'No account (recommended)' })).toBeChecked();
    await expect(app.getByRole('radio', { name: 'No account (recommended)' })).toBeFocused();
    await expect(app.getByText('Chosen by 4 of 6 writers')).toBeVisible();
    await app.getByRole('radio', { name: 'Optional account' }).check();
    await next(app);
    await expect(app.locator('.ask img')).toHaveCount(0); // model text is never markup
    await app.getByRole('radio', { name: 'Let the Squad Leader decide' }).check();
    await next(app);
    await expect(app.getByRole('heading', { name: 'Check your answers' })).toBeVisible();
    await app.getByRole('button', { name: 'Change the answer to question 2' }).click();
    await app.getByRole('radio', { name: 'Each neighbour owns beds' }).check();
    await next(app); // "Back to the review"
    await send(app);
    await combined(app);
    const sent = decided(stack).join('\n');
    expect(sent).toContain('Decided: Optional account.');
    expect(sent).toContain('Decided: Each neighbour owns beds.');
    expect((await state(app)).ask.status).toBe('decided');
    expect(consoleErrors).toEqual([]);
  });

  test('a typed answer reaches the combine, and an empty one is refused', async ({ app, stack }) => {
    await toQuestions(app);
    await app.getByRole('radio', { name: 'Something else' }).check();
    await next(app);
    await expect(app.getByText('Type your answer, or pick another choice.')).toBeVisible();
    const box = app.getByRole('textbox', { name: 'Your answer' });
    await expect(box).toHaveAttribute('maxlength', '300');
    await box.fill('Only on my own phone and my partner’s');
    await next(app);
    await next(app);
    await send(app);
    await combined(app);
    expect(decided(stack).join('\n')).toContain('Only on my own phone and my partner’s (in the user\'s own words)');
  });

  test('skipping the questions prices the combine alone', async ({ app, stack }) => {
    await toPrice(app);
    await app.getByRole('button', { name: /Skip the questions, just combine/ }).click();
    await expect(app.getByText('asks you up to 5 questions')).toHaveCount(0);
    await approve(app);
    await combined(app);
    expect(askCalls(stack)).toHaveLength(0);
    expect(decided(stack)).toHaveLength(0);
  });

  test('use all recommended answers goes to the review', async ({ app, stack }) => {
    await toQuestions(app);
    await app.getByRole('button', { name: /Use all recommended answers/ }).click();
    await expect(app.getByRole('heading', { name: 'Check your answers' })).toBeVisible();
    await send(app);
    await combined(app);
    const sent = decided(stack).join('\n');
    expect(sent).toContain('Decided: No account.');
    expect(sent).toContain('Decided: Everyone on the plot.');
  });

  test('reading a draft or reloading while waiting loses nothing', async ({ app }) => {
    await toQuestions(app);
    await app.getByRole('radio', { name: 'Something else' }).check();
    await app.getByRole('textbox', { name: 'Your answer' }).fill('Keep this');
    await next(app);
    await app.getByRole('tab', { name: /^Gemini/ }).click();
    await app.getByRole('button', { name: /Answer the questions/ }).click();
    await expect(app.getByRole('group', { name: Q2 })).toBeVisible();
    await app.reload();
    await expect(app.getByRole('group', { name: Q2 })).toBeVisible();
    await app.getByRole('button', { name: /^Back/ }).click();
    await expect(app.getByRole('textbox', { name: 'Your answer' })).toHaveValue('Keep this');
  });

  test('cancel drops the combine and says what was charged', async ({ app, stack }) => {
    await toQuestions(app);
    await app.getByRole('button', { name: 'Cancel the combine' }).click();
    await expect(app.getByText('Cancelled before the combine. Only the question call was charged.').first()).toBeVisible();
    await expect(app.locator('.ask')).toHaveCount(0);
    expect(decided(stack)).toHaveLength(0);
  });

  test('the run total keeps the question call after a cancel and a plain combine', async ({ app }) => {
    await toQuestions(app);
    const total = app.locator('.run-head .meta span').first();
    const spent = await total.textContent();
    expect((await state(app)).ask_micros).toBeGreaterThan(0);
    await app.getByRole('button', { name: 'Cancel the combine' }).click();
    await expect(app.locator('.ask')).toHaveCount(0);
    await expect(total).toHaveText(spent!);
    await app.getByRole('button', { name: /Try the combine again/ }).click();
    await app.getByRole('button', { name: /Skip the questions, just combine/ }).click();
    await expect(app.getByText('asks you up to 5 questions')).toHaveCount(0);
    await expect(total).toHaveText(spent!);
    expect((await state(app)).ask).toBeNull();
  });

  test('u leaves the review alone, and a failed send leaves everything working', async ({ app }) => {
    await toQuestions(app);
    await app.getByRole('radio', { name: 'Optional account' }).check();
    await next(app);
    await next(app);
    await app.keyboard.press('u');
    await expect(app.locator('.ask-row-a').first()).toHaveText('Optional account');
    await app.route('**/api/cmd', (route) => route.fulfill({ status: 500, json: { error: 'No.' } }));
    await send(app);
    await expect(app.getByRole('button', { name: /Combine with these answers/ })).toBeEnabled();
    await expect(app.getByRole('button', { name: 'Cancel the combine' })).toBeEnabled();
    await app.unroute('**/api/cmd');
    await app.getByRole('button', { name: /^Back/ }).click();
    await expect(app.getByRole('group', { name: Q2 })).toBeVisible();
  });

  test('nothing else acts once the answers are sent', async ({ app }) => {
    await toQuestions(app);
    await app.getByRole('button', { name: /Use all recommended answers/ }).click();
    const commands: string[] = [];
    // Accepted, but the server never hears of it: the screen stays as it is between the send and the update.
    await app.route('**/api/cmd', (route) => {
      commands.push(route.request().postDataJSON().action.type);
      return route.fulfill({ json: { ok: true } });
    });
    await send(app);
    await expect(app.getByRole('button', { name: 'Cancel the combine' })).toBeDisabled();
    for (const key of ['Escape', 'u', 'Enter']) await app.keyboard.press(key);
    await app.getByRole('tab', { name: /^Gemini/ }).click();
    await app.getByRole('button', { name: /Cancel the combine/ }).click();
    expect(commands).toEqual(['decide']);
    await app.getByRole('button', { name: /Answer the questions/ }).click();
    await expect(app.getByRole('heading', { name: 'Check your answers' })).toBeVisible();
  });

  test('a second tab sees the combine running once the first has answered', async ({ app }) => {
    await toQuestions(app);
    const other = await app.context().newPage();
    await other.goto(new URL(app.url()).origin);
    await expect(other.getByRole('group', { name: Q1 })).toBeVisible();
    await app.getByRole('button', { name: /Use all recommended answers/ }).click();
    await send(app);
    await expect(other.locator('.ask')).toHaveCount(0);
    await waitState(other, 'combine done', (s: State) => s.combine.status === 'done');
  });

  test('keyboard only, from the price to the combine', async ({ app, stack }) => {
    await planToWriters(app, 'Keys only');
    await app.keyboard.press('1');
    await expect(app.getByRole('button', { name: /Approve and ask me first/ })).toBeFocused();
    await app.keyboard.press('Enter');
    await expect(app.getByRole('radio', { name: 'No account (recommended)' })).toBeFocused();
    await app.keyboard.press('ArrowDown');
    await expect(app.getByRole('radio', { name: 'Optional account' })).toBeChecked();
    await app.keyboard.press('Enter');
    await expect(app.getByRole('group', { name: Q2 })).toBeVisible();
    await app.keyboard.press('3');
    await app.keyboard.press('Tab');
    const box = app.getByRole('textbox', { name: 'Your answer' });
    await expect(box).toBeFocused();
    await app.keyboard.type('Only me');
    await app.keyboard.press('Escape'); // out of the box, same question, text kept
    await expect(app.getByRole('radio', { name: 'Something else' })).toBeFocused();
    await expect(app.getByRole('group', { name: Q2 })).toBeVisible();
    await expect(box).toHaveValue('Only me');
    await app.keyboard.press('Escape'); // back, with the answer kept
    await expect(app.getByRole('radio', { name: 'Optional account' })).toBeChecked();
    await expect(app.getByRole('radio', { name: 'Optional account' })).toBeFocused();
    await app.keyboard.press('u');
    await expect(app.getByRole('heading', { name: 'Check your answers' })).toBeFocused();
    await app.keyboard.press('Enter');
    await combined(app);
    expect(decided(stack).join('\n')).toContain('Decided: No account.');
  });

  for (const width of [320, 1440]) {
    test(`questions and review fit ${width} px`, async ({ app }) => {
      await app.setViewportSize({ width, height: 800 });
      await toQuestions(app);
      await noHorizontalOverflow(app);
      await app.getByRole('button', { name: /Use all recommended answers/ }).click();
      await noHorizontalOverflow(app);
    });
  }
});

test.describe('nothing to ask', () => {
  test.use({ stackOptions: { ask: true, mock: { MOCK_ASK: 'none' } } });

  test('says so plainly and combines', async ({ app }) => {
    await toPrice(app);
    await approve(app);
    await combined(app);
    await expect(app.locator('.tabpanel .notice')).toBeVisible();
    expect((await state(app)).ask.status).toBe('skipped');
  });
});

test.describe('a combine that fails', () => {
  test.use({ stackOptions: { ask: true, mock: { MOCK_FAIL_ALWAYS: 'claude-fable' } } });

  test('pricing it again and cancelling forgets the old questions', async ({ app }) => {
    await toPrice(app);
    await approve(app);
    await waitState(app, 'combine failed', (s) => s.combine.status === 'failed');
    expect((await state(app)).ask.status).toBe('skipped');
    await app.getByRole('button', { name: /Try the combine again/ }).click();
    await app.getByRole('button', { name: /Cancel\. Nothing is sent/ }).click();
    await expect(app.getByText('Every writer is in.')).toBeVisible();
    await expect(app.getByText('Starting the combine')).toHaveCount(0);
    expect((await state(app)).ask).toBeNull();
  });
});
