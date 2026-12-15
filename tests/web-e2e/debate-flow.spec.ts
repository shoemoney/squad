import { test, expect } from './support/fixtures';
import { approve, menuHeading, menuOption, state, waitState } from './support/ui';

const QUESTION = 'Tabs or spaces for indentation?';

test.describe('debates', () => {
  test('Start Debate: price, turns stream, the verdict, save the log, reopen it from Saved', async ({ app, stack }) => {
    await menuOption(app, 5).click();
    await expect(app.getByRole('heading', { name: 'Pick a fight' })).toBeVisible();
    await app.locator('#question').fill(QUESTION);
    await app.locator('#question').press('Enter');
    await expect(app.locator('#consent-title')).toHaveText('Before the debate is spent');
    expect(stack.requests()).toHaveLength(0);
    await approve(app);

    await waitState(app, 'judged', (s) => s.debate.status === 'finished' && s.debate.judge.status === 'done');
    const line = app.locator('.verdict-line');
    await expect(line).toContainText('Debater B wins');
    await expect(line).toContainText(/\d+ to \d+/);
    await app.getByRole('button', { name: 'Show everything now' }).click();
    await expect(app.locator('table.scores tbody tr')).toHaveCount(3);
    await expect(app.getByRole('heading', { name: 'Why' })).toBeVisible();

    // What the debaters were asked is the question as typed.
    expect(stack.sentText().filter((t) => t.includes(QUESTION)).length).toBeGreaterThanOrEqual(2);

    await app.getByRole('button', { name: /Save the log \(recommended\)/ }).click();
    await expect(app.locator('p.ok')).toContainText('Saved:');
    await expect(app.getByRole('button', { name: /^Read .*debate-log\.md/ })).toBeVisible();

    await app.getByRole('button', { name: 'Back to the menu' }).click();
    await expect(menuHeading(app)).toBeVisible();
    await menuOption(app, 7).click();
    const row = app.locator('#saved-list .row-btn').first();
    await expect(row).toContainText('debate');
    await row.click();
    await expect(app.locator('.reader, .doc').first()).toBeVisible();
    await expect(app.locator('#view')).toContainText(QUESTION);
    await app.keyboard.press('Escape');
    await expect(app.getByRole('heading', { name: 'Open a saved plan or debate' })).toBeVisible();
  });

  test('Custom debate: type-ahead picks a model, rounds are honoured, and the verdict has that many rows', async ({ app }) => {
    await menuOption(app, 6).click();
    await expect(app.getByRole('heading', { name: 'Choose the models and the rounds' })).toBeVisible();
    await expect(app.getByText(/\d+ models available\. Type to filter\./)).toBeVisible();
    const a = app.locator('#dm-a');
    await a.fill('');
    await a.pressSequentially('qwen');
    await expect(app.locator('#dm-a-list [role=option]')).toHaveCount(1);
    await app.keyboard.press('ArrowDown');
    await app.keyboard.press('Enter');
    await expect(a).toHaveValue('~qwen/qwen-max-latest');
    await app.locator('#rounds').selectOption('2');
    await app.locator('#question').fill(QUESTION);
    await app.getByRole('button', { name: /Get the price/ }).click();
    await expect(app.locator('#consent-title')).toBeVisible();
    await expect(app.locator('table.prices')).toContainText('qwen');
    await approve(app);
    await waitState(app, 'judged', (s) => s.debate.status === 'finished' && s.debate.judge.status === 'done');
    await app.getByRole('button', { name: 'Show everything now' }).click();
    await expect(app.locator('table.scores tbody tr')).toHaveCount(2);
  });

  test('two identical debaters are refused with words before any price', async ({ app, stack }) => {
    await menuOption(app, 6).click();
    await expect(app.getByText(/\d+ models available/)).toBeVisible();
    const b = app.locator('#dm-b');
    await b.fill(await app.locator('#dm-a').inputValue());
    await app.locator('#question').fill(QUESTION);
    await app.getByRole('button', { name: /Get the price/ }).click();
    await expect(app.locator('#toasts')).toContainText('Pick two different debaters.');
    expect(stack.requests()).toHaveLength(0);
  });
});

test.describe('a debate that is stopped', () => {
  test.use({ stackOptions: { mock: { MOCK_DELAY: '0.08' } } });

  test('Stop offers the terminal choices: keep going, or finish this turn and let the judge rule', async ({ app }) => {
    await menuOption(app, 5).click();
    await app.locator('#question').fill(QUESTION);
    await app.locator('#question').press('Enter');
    await approve(app);
    // Let two turns finish, so there is something for the judge to rule on; the slow mock leaves four to go.
    await waitState(app, 'two turns done', (s) => s.debate.turns.filter((t: { status: string }) => t.status === 'done').length >= 2);
    // Keep going closes the choices and changes nothing.
    await app.getByRole('button', { name: 'Stop the debate…' }).click();
    await expect(app.getByRole('button', { name: /Keep going \(recommended\)/ })).toBeVisible();
    await app.getByRole('button', { name: /Keep going \(recommended\)/ }).click();
    await expect(app.getByRole('button', { name: 'Stop the debate…' })).toBeVisible();
    expect((await state(app)).debate.status).toBe('running');
    // Finish this turn, then judge: the debate ends early and the judge rules on what exists.
    await app.getByRole('button', { name: 'Stop the debate…' }).click();
    await app.getByRole('button', { name: 'Finish this turn, then judge what exists' }).click();
    await waitState(app, 'finished with a judge', (s) => s.debate.status === 'finished');
    expect((await state(app)).debate.turns.filter((t: { status: string }) => t.status === 'done').length).toBeLessThan(6);
    // The page offers the next steps, and the debate can still be saved.
    await expect(app.getByRole('button', { name: /Save the log \(recommended\)/ })).toBeVisible();
    await expect(app.getByRole('button', { name: 'Stop the debate…' })).toHaveCount(0);
  });
});


test('choice list preselects its labelled recommendation and respects explicit selection', async ({ app }) => {
  const result = await app.evaluate(async () => {
    // @ts-expect-error browser-served JavaScript module
    const ui = await import('/assets/ui.js');
    const items = [{label:'Retry the paid model',act:()=>{}},{label:'Check again (recommended)',act:()=>{}},{label:'Stop',act:()=>{}}];
    const list = ui.optionList({items});
    document.body.append(list);
    list.focusSelected();
    const implicit = list.buttons.map((b: HTMLButtonElement) => b.dataset.selected);
    const focused = document.activeElement?.textContent;
    const explicit = ui.optionList({items, selected:2}).buttons.map((b: HTMLButtonElement) => b.dataset.selected);
    list.remove();
    return {implicit, focused, explicit};
  });
  expect(result.implicit).toEqual(['false','true','false']);
  expect(result.focused).toContain('Check again (recommended)');
  expect(result.explicit).toEqual(['false','false','true']);
});
