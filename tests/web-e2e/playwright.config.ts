import { defineConfig, devices } from '@playwright/test';

// The suite drives the real page served by the compiled `squad` binary against scripts/dev/mock-openrouter.py.
// Each test starts its own mock and its own `squad -w local --no-open --port 0` (see support/stack.ts), so tests
// share nothing and can run side by side. No retries: a test that passes only on a second try is a bug to fix.
const workers = process.env.E2E_WORKERS ? Number(process.env.E2E_WORKERS) : process.env.CI ? 2 : 4;

export default defineConfig({
  testDir: '.',
  testMatch: '**/*.spec.ts',
  timeout: 120_000,
  expect: { timeout: 20_000 },
  fullyParallel: true,
  workers,
  retries: 0,
  forbidOnly: !!process.env.CI,
  reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : [['list']],
  use: {
    ...devices['Desktop Chrome'],
    viewport: { width: 1440, height: 900 },
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    permissions: ['clipboard-read', 'clipboard-write'],
    actionTimeout: 20_000,
  },
  // E2E_CHANNEL=chrome drives an installed Google Chrome instead of Playwright's own Chromium (for a machine
// Playwright has no build for).
projects: [{ name: 'chromium', use: { browserName: 'chromium', channel: process.env.E2E_CHANNEL || undefined } }],
});
