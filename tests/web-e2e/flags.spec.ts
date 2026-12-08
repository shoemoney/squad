import http from 'node:http';
import https from 'node:https';
import { networkInterfaces } from 'node:os';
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
  test('the one-time link signs in, the fragment is stripped, a cookie keeps the session through a reload, and the link works once', async ({ page, browser, stack }) => {
    expect(stack.origin).toMatch(/^http:\/\/127\.0\.0\.1:\d+$/);
    expect(stack.token).toMatch(/^[0-9a-f]{64}$/);
    expect(stack.stderr()).toContain('YOLO mode: off');
    await page.goto(stack.url);
    await expect(menuHeading(page)).toBeVisible();
    expect(page.url()).toBe(stack.origin + '/'); // no #token left in the address bar
    const cookies = await page.context().cookies();
    const session = cookies.find((c) => c.httpOnly);
    expect(session, 'an HttpOnly session cookie').toBeTruthy();
    expect(session!.sameSite).toBe('Strict');
    expect(session!.secure, 'plain http local mode has no Secure flag').toBe(false);

    await page.reload();
    await expect(menuHeading(page)).toBeVisible();

    // The same link in a fresh browser: already used.
    const other = await browser.newContext();
    const second = await other.newPage();
    await second.goto(stack.url);
    await expect(second.getByRole('heading', { name: 'Link not valid' })).toBeVisible();
    await expect(second.getByText('That link was already used or is not valid.')).toBeVisible();
    await other.close();
  });

  test('it listens on loopback only', async ({ stack }) => {
    const lan = Object.values(networkInterfaces()).flat().find((i) => i && i.family === 'IPv4' && !i.internal);
    test.skip(!lan, 'this machine has no non-loopback IPv4 address to try');
    const port = new URL(stack.origin).port;
    await expect(raw(`http://${lan!.address}:${port}/healthz`, {})).rejects.toThrow(/ECONNREFUSED|ETIMEDOUT|EHOSTUNREACH/);
    expect(await raw(`http://127.0.0.1:${port}/healthz`, {})).toBe(200);
  });

  test('security smoke: no cookie is 401 everywhere under /api, a wrong Origin or Host is 403', async ({ page, stack }) => {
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
    const cookie = (await page.context().cookies()).map((c) => `${c.name}=${c.value}`).join('; ');
    const csrf = await page.evaluate(async () => (await (await fetch('/api/session')).json()).csrf);
    const good = { cookie, host: new URL(stack.origin).host };
    expect(await raw(stack.origin + '/api/state', good)).toBe(200);
    expect(await raw(stack.origin + '/api/state', { ...good, origin: 'http://evil.example' })).toBe(403);
    const post = JSON.stringify({ request_id: 'x', action: { type: 'reset' } });
    const headers = { ...good, 'content-type': 'application/json', 'x-squad-session': csrf };
    expect(await raw(stack.origin + '/api/cmd', { ...headers, origin: 'http://evil.example' }, 'POST', post)).toBe(403);
    expect(await raw(stack.origin + '/api/cmd', { ...headers, origin: stack.origin }, 'POST', post)).toBe(200);
    expect(await raw(stack.origin + '/api/state', { cookie, host: 'evil.example' })).toBe(403);
    // A write without the session's CSRF value is refused.
    expect(await raw(stack.origin + '/api/cmd', { ...good, 'content-type': 'application/json' }, 'POST', post)).toBe(403);
  });

  test('a path outside the allowed folders is refused', async ({ app }) => {
    const r = await app.evaluate(async () => (await fetch('/api/doc?path=../../../../etc/passwd')).status);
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
      const session = (await ctx.cookies()).find((c) => c.httpOnly);
      expect(session!.secure, 'over TLS the cookie is Secure').toBe(true);
      await page.reload();
      await expect(menuHeading(page)).toBeVisible();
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
