import { test as base, expect, type Page } from '@playwright/test';
import { startStack, type Stack, type StackOptions } from './stack';

type Fixtures = {
  /** Options for this test's stack: `test.use({ stackOptions: { mock: { MOCK_FAIL: 'grok' } } })`. */
  stackOptions: StackOptions;
  stack: Stack;
  /** A page signed in with the one-time link. */
  app: Page;
  consoleErrors: string[];
};

export const test = base.extend<Fixtures>({
  stackOptions: [{}, { option: true }],
  stack: async ({ stackOptions }, use) => {
    const stack = await startStack(stackOptions);
    try { await use(stack); } finally { await stack.stop(); }
  },
  consoleErrors: async ({}, use) => { await use([]); },
  app: async ({ page, stack, consoleErrors }, use) => {
    page.on('console', (m) => { if (m.type() === 'error') consoleErrors.push(m.text()); });
    page.on('pageerror', (e) => consoleErrors.push(String(e)));
    await page.goto(stack.url);
    await expect(page.getByRole('heading', { name: 'What would you like to do?' })).toBeVisible();
    await use(page);
  },
});
export { expect };
