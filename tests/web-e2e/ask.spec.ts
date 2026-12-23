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
