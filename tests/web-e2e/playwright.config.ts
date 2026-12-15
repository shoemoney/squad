import { defineConfig, devices } from '@playwright/test';

// The suite drives the real page served by the compiled `squad` binary against scripts/dev/mock-openrouter.py.
// Each test starts its own mock and its own `squad -w local --no-open --port 0` (see support/stack.ts), so tests
// share nothing and can run side by side. No retries: a test that passes only on a second try is a bug to fix.
const workers = process.env.E2E_WORKERS ? Number(process.env.E2E_WORKERS) : process.env.CI ? 2 : 4;

// E2E_CHANNEL=chrome drives an installed Google Chrome instead of Playwright's own Chromium (for a machine
// Playwright has no build for).
// E2E_BROWSERS=all also runs the suite in Firefox and WebKit (needs their Playwright builds; the Playwright container image has them).
// Only Chromium has the clipboard permissions: the other two reject them, and the copy test spies on writeText instead.
const chromium = { name: 'chromium', use: { browserName: 'chromium' as const, channel: process.env.E2E_CHANNEL || undefined, permissions: ['clipboard-read', 'clipboard-write'] } };
const projects = process.env.E2E_BROWSERS === 'all'
  ? [chromium,
    { name: 'firefox', use: { ...devices['Desktop Firefox'], viewport: { width: 1440, height: 900 } } },
    { name: 'webkit', use: { ...devices['Desktop Safari'], viewport: { width: 1440, height: 900 } } }]
  : [chromium];
export default defineConfig({
  globalSetup: './support/admission-setup.ts',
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
    actionTimeout: 20_000,
  },
  projects,
});
