import { mkdtempSync, rmSync } from 'node:fs';
import http from 'node:http';
import https from 'node:https';
import { networkInterfaces, tmpdir } from 'node:os';
import path from 'node:path';
import { request as pwRequest } from '@playwright/test';
import { test, expect } from './support/fixtures';
import { startStack, runSquad } from './support/stack';
import { menuHeading, state, waitState } from './support/ui';

/** A raw request, so the Host and Origin headers can be set to anything. */
function raw(url: string, headers: Record<string, string>, method = 'GET', body?: string): Promise<number> {
  return new Promise((resolve, reject) => {
    const u = new URL(url);
    const lib = u.protocol === 'https:' ? https : http;
    const req = lib.request({ hostname: u.hostname, port: u.port, path: u.pathname + u.search, method, headers, rejectUnauthorized: false }, (res) => { res.resume(); resolve(res.statusCode ?? 0); });
    req.on('error', reject);
    if (body) req.write(body);
    req.end();
  });
}

test.describe('squad -w local', () => {
  test('the one-time link signs in, the fragment is stripped, the page keeps the session through a reload, with no cookie, and the link works once', async ({ page, browser, stack }) => {
    expect(stack.origin).toMatch(/^http:\/\/127\.0\.0\.1:\d+$/);
    expect(stack.token).toMatch(/^[0-9a-f]{64}$/);
    expect(stack.stderr()).toContain('YOLO mode: off');
    await page.goto(stack.url);
    await expect(menuHeading(page)).toBeVisible();
    expect(page.url()).toBe(stack.origin + '/'); // no #token left in the address bar
    expect(await page.context().cookies(), 'no cookie: browsers send one to every port on a host').toEqual([]);

    await page.reload();
    await expect(menuHeading(page)).toBeVisible();

    // The same link in a fresh browser: already used.
    const other = await browser.newContext();
    const second = await other.newPage();
    await second.goto(stack.url);
    await expect(second.getByRole('heading', { name: 'Link not valid' })).toBeVisible();
    await expect(second.getByText('This link has expired or was already used. Restart Squad for a new link (recommended)')).toBeVisible();
    await other.close();
  });

  test('closing the browser does not sign you out: the link only works once', async ({ playwright, browserName, stack }, testInfo) => {
    const profile = mkdtempSync(path.join(tmpdir(), 'squad-e2e-profile-'));
    const open = () => playwright[browserName].launchPersistentContext(profile, { channel: testInfo.project.use.channel });
    try {
      let browser = await open();
      let page = await browser.newPage();
      await page.goto(stack.url);
      await expect(menuHeading(page)).toBeVisible();
      await browser.close();
      browser = await open();
      page = await browser.newPage();
      await page.goto(stack.origin);
      await expect(menuHeading(page)).toBeVisible();
      await browser.close();
    } finally { rmSync(profile, { recursive: true, force: true }); }
  });

  test('after sign-out the open page stops updating and says what to do', async ({ app }) => {
    await app.evaluate(async () => { await fetch('/api/logout', { method: 'POST', headers: { 'X-Squad-Session': localStorage.getItem('squad-session') ?? '' } }); });
    await expect(app.locator('.conn')).toContainText('You are signed out');
    await expect(app.locator('.conn')).toContainText('(recommended)');
  });

  test('a session that ended before the live updates started is still announced', async ({ page, stack }) => {
    await page.route('**/api/events', (route) => route.fulfill({ status: 401, json: { error: 'Sign in first.' } }));
    await page.goto(stack.url);
    await expect(page.locator('.conn')).toBeVisible();
    await expect(page.locator('.conn')).toContainText('You are signed out');
  });

  test('a replaced connection cannot mark the new one as lost', async ({ app }) => {
    await app.route('**/api/events', (route) => route.abort());
    await app.evaluate(async () => { const core = '/assets/core.js'; (await import(core)).connect(); });
    await expect(app.locator('.conn')).toContainText('Lost the connection');
    await app.unroute('**/api/events');
    await app.evaluate(async () => { const core = '/assets/core.js'; (await import(core)).connect(); });
    await expect(app.locator('.conn')).toBeHidden();
    await app.waitForTimeout(3500); // past the old connection's retry wait
    await expect(app.locator('.conn')).toBeHidden();
  });

  test('a local page with no session asks for a new link, not a token', async ({ page, stack }) => {
    await page.goto(stack.origin);
    // This server's input is not a terminal: nothing listens for Enter, and the page does not offer it.
    await expect(page.getByText('Restart Squad for a new link (recommended)')).toBeVisible();
    await expect(page.getByText('Press Enter')).toHaveCount(0);
    // When Squad does watch for Enter, the page says so.
    await page.route('**/api/session', (r) => r.fulfill({ status: 401, contentType: 'application/json', body: '{"mode":"local","links_on_enter":true}' }));
    await page.reload();
    await expect(page.getByText('Press Enter in the terminal that runs Squad for a new link (recommended)')).toBeVisible();
    await expect(page.locator('#token')).toHaveCount(0);
  });

  test('a new link pasted into a signed-out tab is used, not ignored', async ({ page, stack }) => {
    await page.goto(stack.origin);
    await expect(page.getByRole('heading', { name: 'You are not signed in' })).toBeVisible();
    await page.goto(stack.url); // same page, new fragment
    await expect(menuHeading(page)).toBeVisible();
  });

  test('it listens on loopback only', async ({ stack }) => {
    const lan = Object.values(networkInterfaces()).flat().find((i) => i && i.family === 'IPv4' && !i.internal);
    test.skip(!lan, 'this machine has no non-loopback IPv4 address to try');
    const port = new URL(stack.origin).port;
    await expect(raw(`http://${lan!.address}:${port}/healthz`, {})).rejects.toThrow(/ECONNREFUSED|ETIMEDOUT|EHOSTUNREACH/);
    expect(await raw(`http://127.0.0.1:${port}/healthz`, {})).toBe(200);
  });

  test('security smoke: no session is 401 everywhere under /api, a wrong Origin or Host is 403', async ({ page, stack }) => {
    const anon = await pwRequest.newContext({ baseURL: stack.origin });
    for (const p of ['/api/state', '/api/saved', '/api/info', '/api/themes', '/api/events', '/api/doc?path=x', '/api/handoff?path=x', '/api/repo/scan?path=/', '/api/repo/complete?q=/', '/api/repo/files?path=/']) {
      expect((await anon.get(p, { maxRedirects: 0 })).status(), `GET ${p}`).toBe(401);
    }
    expect((await anon.post('/api/cmd', { data: { request_id: 'x', action: { type: 'reset' } } })).status()).toBe(401);
    expect((await anon.get('/healthz')).status()).toBe(200);
    expect((await anon.post('/api/session', { data: { token: 'nope' } })).status()).toBe(401);
    await anon.dispose();

    await page.goto(stack.url);
    await expect(menuHeading(page)).toBeVisible();
    const session = await page.evaluate(() => localStorage.getItem('squad-session') ?? '');
    const host = new URL(stack.origin).host;
    const good = { 'x-squad-session': session, host };
    expect(await raw(stack.origin + '/api/state', good)).toBe(200);
    expect(await raw(stack.origin + '/api/state', { ...good, origin: 'http://evil.example' })).toBe(403);
    const post = JSON.stringify({ request_id: 'x', action: { type: 'reset' } });
    const headers = { ...good, 'content-type': 'application/json' };
    expect(await raw(stack.origin + '/api/cmd', { ...headers, origin: 'http://evil.example' }, 'POST', post)).toBe(403);
    expect(await raw(stack.origin + '/api/cmd', { ...headers, origin: stack.origin }, 'POST', post)).toBe(200);
    expect(await raw(stack.origin + '/api/state', { ...good, host: 'evil.example' })).toBe(403);
    // A write without the session is refused.
    expect(await raw(stack.origin + '/api/cmd', { host, 'content-type': 'application/json' }, 'POST', post)).toBe(401);
  });

  test('a path outside the allowed folders is refused', async ({ app }) => {
    const r = await app.evaluate(async () => (await fetch('/api/doc?path=../../../../etc/passwd', { headers: { 'X-Squad-Session': localStorage.getItem('squad-session') ?? '' } })).status);
    expect([400, 403, 404]).toContain(r);
  });
});

test.describe('squad -y -w local', () => {
  test.use({ stackOptions: { args: ['-y'] } });

  test('YOLO is on in the browser from the first screen', async ({ app, stack }) => {
    expect(stack.stderr()).toContain('YOLO mode: ON');
    await expect(app.locator('#yolo-switch')).toHaveAttribute('aria-checked', 'true');
    expect((await state(app)).yolo.on).toBe(true);
  });
});

test.describe('squad -w all', () => {
  test('refuses to start without a certificate, key, origin and token, and names each one', async () => {
    const r = await runSquad(['-w', 'all']);
    expect(r.code).toBe(2);
    for (const needle of ['-w all', '--tls-cert', '--tls-key', '--public-origin', 'token']) expect(r.said, needle).toContain(needle);
    const y = await runSquad(['-y', '-w', 'all']);
    expect(y.code).toBe(2);
    expect(y.said.match(/ {2}- /g)).toHaveLength(4);
  });

  test('with all four it serves HTTPS and signs in with the token form', async ({ browser }) => {
    const stack = await startStack({ all: true });
    try {
      expect(stack.stderr()).toContain('Sign in with your token (it is never printed).');
      expect(stack.stderr()).not.toContain(stack.token);
      const plain = raw(`http://127.0.0.1:${new URL(stack.origin).port}/healthz`, {});
      await expect(plain).rejects.toThrow();
      expect(await raw(stack.origin + '/healthz', {})).toBe(200);
      expect(await raw(stack.origin + '/api/state', {})).toBe(401);

      const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
      const page = await ctx.newPage();
      await page.goto(stack.url);
      await expect(page.getByRole('heading', { name: 'Sign in to Squad' })).toBeVisible();
      await page.locator('#token').fill('x'.repeat(40));
      await page.getByRole('button', { name: 'Sign in' }).click();
      await expect(page.locator('#login-error')).toHaveText('That token is not valid. Check it and try again.');
      await page.locator('#token').fill(stack.token);
      await page.getByRole('button', { name: 'Sign in' }).click();
      await expect(menuHeading(page)).toBeVisible();
      expect(await ctx.cookies(), 'no cookie over TLS either').toEqual([]);
      await page.reload();
      await expect(menuHeading(page)).toBeVisible();
      await ctx.close();
    } finally { await stack.stop(); }
  });

  test('with browser storage blocked, signing in still works', async ({ browser }) => {
    const stack = await startStack({ all: true });
    try {
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
      await ctx.addInitScript(() => Object.defineProperty(window, 'localStorage', { get() { throw new DOMException('blocked', 'SecurityError'); } }));
      const page = await ctx.newPage();
      await page.goto(stack.url);
      await page.locator('#token').fill(stack.token);
      await page.getByRole('button', { name: 'Sign in' }).click();
      await expect(menuHeading(page)).toBeVisible();
      await ctx.close();
    } finally { await stack.stop(); }
  });

  test('with storage blocked, a failure while signing in says what to do and never asks for the token twice', async ({ browser }) => {
    const stack = await startStack({ all: true });
    try {
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
      await ctx.addInitScript(() => Object.defineProperty(window, 'localStorage', { get() { throw new DOMException('blocked', 'SecurityError'); } }));
      const page = await ctx.newPage();
      await page.goto(stack.url);
      await expect(page.getByRole('heading', { name: 'Sign in to Squad' })).toBeVisible();
      let signIns = 0;
      page.on('request', (r) => { if (r.method() === 'POST' && r.url().endsWith('/api/session')) signIns += 1; });

      // The server cannot be reached at all: the token stays in the box.
      await page.route('**/api/session', (r) => r.abort());
      await page.locator('#token').fill(stack.token);
      await page.getByRole('button', { name: 'Sign in' }).click();
      await expect(page.locator('#login-error')).toContainText('Cannot reach Squad.');
      await expect(page.locator('#token')).toHaveValue(stack.token);
      await page.unroute('**/api/session');

      // Signed in, then the first load fails: with an error answer, then with no answer.
      await page.route('**/api/state', (r) => r.fulfill({ status: 500, body: 'no' }));
      await page.getByRole('button', { name: 'Sign in' }).click();
      const failed = page.getByRole('heading', { name: 'Squad did not load' });
      await expect(failed).toBeVisible();
      await expect(page.locator('#token')).toHaveCount(0);
      await page.unroute('**/api/state');
      await page.route('**/api/state', (r) => r.abort());
      const asked = page.waitForEvent('requestfailed');
      await page.getByRole('button', { name: 'Try again' }).click();
      await asked;
      await expect(failed).toBeVisible();
      await page.unroute('**/api/state');
      await page.getByRole('button', { name: 'Try again' }).click();
      await expect(menuHeading(page)).toBeVisible();
      expect(signIns, 'the token was sent once per press of Sign in').toBe(2);
      await ctx.close();
    } finally { await stack.stop(); }
  });

  test('a signed-out tab cannot act, even once another tab has signed in again', async ({ browser }) => {
    const stack = await startStack({ all: true });
    try {
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
      const page = await ctx.newPage();
      await page.goto(stack.url);
      await page.locator('#token').fill(stack.token);
      await page.getByRole('button', { name: 'Sign in' }).click();
      await expect(menuHeading(page)).toBeVisible();
      await page.evaluate(async () => { await fetch('/api/logout', { method: 'POST', headers: { 'X-Squad-Session': localStorage.getItem('squad-session') ?? '' } }); });
      await expect(page.locator('.conn')).toContainText('You are signed out');
      const refused = await page.evaluate(async (token) => {
        // What another tab does on signing in (no storage event reaches the tab that writes).
        const fresh = await (await fetch('/api/session', { method: 'POST', body: JSON.stringify({ token }) })).json();
        localStorage.setItem('squad-session', fresh.session);
        const core = '/assets/core.js';
        return (await import(core)).act({ type: 'yolo', on: true }, { quiet: true }).then(() => 'accepted', (e: Error) => e.message);
      }, stack.token);
      expect(refused).toBe('Sign in first.');
      expect((await state(page)).yolo.on).toBe(false);
      await ctx.close();
    } finally { await stack.stop(); }
  });

  test('signing in again in a second tab brings the first one back, and signing out there follows too', async ({ browser }) => {
    const stack = await startStack({ all: true });
    try {
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
      const first = await ctx.newPage();
      await first.goto(stack.url);
      await first.locator('#token').fill(stack.token);
      await first.getByRole('button', { name: 'Sign in' }).click();
      await expect(menuHeading(first)).toBeVisible();
      const second = await ctx.newPage();
      await second.goto(stack.url);
      await expect(menuHeading(second)).toBeVisible();
      await second.evaluate(async () => { await fetch('/api/logout', { method: 'POST', headers: { 'X-Squad-Session': localStorage.getItem('squad-session') ?? '' } }); });
      await expect(first.locator('.conn')).toContainText('You are signed out');
      await second.reload();
      await second.locator('#token').fill(stack.token);
      await second.getByRole('button', { name: 'Sign in' }).click();
      await expect(menuHeading(second)).toBeVisible();
      await expect(menuHeading(first)).toBeVisible();
      await expect(first.locator('.conn')).toBeHidden();
      await second.evaluate(() => localStorage.removeItem('squad-session'));
      await expect(first.getByRole('heading', { name: 'Sign in to Squad' })).toBeVisible();
      await ctx.close();
    } finally { await stack.stop(); }
  });

  test('squad -y -w all: YOLO is on, no price screen, the whole run goes through', async ({ browser }) => {
    const stack = await startStack({ all: true, args: ['-y'] });
    try {
      expect(stack.stderr()).toContain('YOLO mode: ON');
      const ctx = await browser.newContext({ ignoreHTTPSErrors: true });
      const page = await ctx.newPage();
      await page.goto(stack.url);
      await page.locator('#token').fill(stack.token);
      await page.getByRole('button', { name: 'Sign in' }).click();
      await expect(menuHeading(page)).toBeVisible();
      await expect(page.locator('#yolo-switch')).toHaveAttribute('aria-checked', 'true');
      await page.keyboard.press('1');
      await page.locator('#idea').fill('YOLO over TLS');
      await page.locator('#idea').press('Enter');
      await waitState(page, 'finished without a price screen', (s) => s.blow.rule.status === 'done');
      expect(await page.locator('#consent-title').count()).toBe(0);
      await ctx.close();
    } finally { await stack.stop(); }
  });
});
