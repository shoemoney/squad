import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { test, expect } from './support/fixtures';
import { approve, blowItUp, combine, menuOption, state, waitState } from './support/ui';
import { findChrome } from './support/stack';

/** Every file under `dir` whose name ends with `ext`. */
function find(dir: string, ext: string): string[] {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const p = path.join(dir, name);
    if (statSync(p).isDirectory()) out.push(...find(p, ext));
    else if (name.endsWith(ext)) out.push(p);
  }
  return out;
}

test.describe('Code Review and Plan a New Feature, on a small git repository', () => {
  test('Code Review: pick the repo, read it, reach a price worded for reviews, cancel keeps you on the repo screen', async ({ app, stack }) => {
    await menuOption(app, 3).click();
    await expect(app.getByRole('heading', { name: 'Which repository should the squad review?' })).toBeVisible();
    await app.locator('#repo-path').fill(stack.work);
    await expect(app.locator('.scan .tag.good')).toHaveText('git repository');
    await expect(app.locator('.scan dl')).toContainText('Files read');
    const read = app.getByRole('button', { name: /Read this repo \(recommended\)/ });
    await expect(read).toBeEnabled();
    await read.click();
    await expect(app.locator('#consent-title')).toBeVisible();
    // The price says "reviews", never PRDs, for a review.
    await expect(app.locator('.consent .lead')).not.toContainText('PRD');
    await expect(app.getByText('Worst-case total, retries included')).toBeVisible();
    expect(stack.requests()).toHaveLength(0);
    await app.keyboard.press('Escape');
    await expect(app.locator('#consent-title')).toHaveCount(0);
  });

  test('a review keeps saying review on the run and saved screens', async ({ app, stack }) => {
    await menuOption(app, 3).click();
    await app.locator('#repo-path').fill(stack.work);
    await app.getByRole('button', { name: /Read this repo/ }).click();
    await approve(app);
    await waitState(app, 'reviews finished', (s) => s.members.length > 0 && s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await expect(app.getByRole('button', { name: /Combine into the Ultimate review, price first/ })).toBeVisible();
    await expect(app.getByRole('button', { name: 'Read a review' })).toBeVisible();
    // The page's own words: not the documents, or the prompt text the models were sent.
    const ours = () => app.locator('#view').evaluate((view) => {
      const copy = view.cloneNode(true) as HTMLElement;
      copy.querySelectorAll('pre, .doc').forEach((el) => el.remove());
      const text = copy.textContent ?? '';
      const at = text.indexOf('PRD');
      return at < 0 ? '' : text.slice(Math.max(0, at - 120), at + 60);
    });
    expect(await ours()).toBe('');
    await combine(app);
    expect(await ours()).toBe('');
    await expect(app).toHaveTitle(/Ultimate review ready/);
    await app.goto(stack.origin);
    await app.getByRole('button', { name: /Back to the menu/ }).click();
    await menuOption(app, 7).click();
    await expect(app.locator('#saved-list')).toContainText('writer reviews');
  });

  test('Plan a New Feature: repo, then the feature box, then the price; the feature text survives a cancel', async ({ app, stack }) => {
    await menuOption(app, 2).click();
    await expect(app.getByRole('heading', { name: 'Which repository is the feature for?' })).toBeVisible();
    await app.locator('#repo-path').fill(stack.work);
    await expect(app.locator('.scan .tag.good')).toBeVisible();
    await app.getByRole('button', { name: /Read this repo/ }).click();
    await expect(app.getByRole('heading', { name: /What should .* do that it cannot do now\?/ })).toBeVisible();
    await app.locator('#feature').fill('Add a --shout flag that upper-cases the greeting');
    await app.locator('#feature').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible();
    await app.keyboard.press('Escape');
    await expect(app.locator('#feature')).toHaveValue('Add a --shout flag that upper-cases the greeting');
    expect(stack.requests()).toHaveLength(0);
  });

  test('the wrong folder is called out in words', async ({ app, stack }) => {
    await menuOption(app, 3).click();
    await app.locator('#repo-path').fill(stack.work + '/does-not-exist');
    await expect(app.locator('.error[role=alert]')).toBeVisible();
    await expect(app.getByRole('button', { name: /Read this repo/ })).toBeDisabled();
  });
});

test.describe('fit check', () => {
  test.use({ stackOptions: { mock: { MOCK_SMALL: 'kimi' } } });

  test('a small-window model: the recommended swap is focused, and taking it reaches the price', async ({ app, stack }) => {
    await menuOption(app, 3).click();
    await app.locator('#repo-path').fill(stack.work);
    await app.getByRole('button', { name: /Read this repo/ }).click();
    await expect(app.getByRole('heading', { name: 'Some models cannot hold this much code' })).toBeVisible();
    const swap = app.getByRole('button', { name: /Swap in models that fit \(recommended\)/ });
    await expect(swap).toBeFocused();
    await expect(swap).toHaveAttribute('data-selected', 'true');
    await expect(app.locator('table.prices')).toContainText('kimi');
    await swap.click();
    await expect(app.locator('#consent-title')).toBeVisible();
    expect((await state(app)).fit).toBeNull();
    expect(stack.requests()).toHaveLength(0);
  });
});

test.describe('Design Review against a local page, with real Chrome screenshots', () => {
  let site: Server;
  let siteUrl = '';
  const chrome = findChrome();

  test.beforeAll(async () => {
    site = createServer((req, res) => {
      res.setHeader('content-type', 'text/html');
      res.end(`<!doctype html><title>Fixture</title><body style="font-family:sans-serif"><h1>Fixture page ${req.url}</h1><p>A tiny page to review.</p><button>Buy</button></body>`);
    });
    await new Promise<void>((r) => site.listen(0, '127.0.0.1', r));
    siteUrl = `http://127.0.0.1:${(site.address() as AddressInfo).port}/`;
  });
  test.afterAll(async () => { await new Promise((r) => site.close(r)); });

  test.use({ stackOptions: { env: chrome ? { SQUAD_CHROME: chrome } : {} } });

  test('review a page end to end: screenshots, price, writers, combine, Blow it up', async ({ app, stack }) => {
    test.skip(!chrome, 'Design Review needs Google Chrome or Chromium (set SQUAD_CHROME to its path); none was found, so this test is skipped.');
    await menuOption(app, 4).click();
    await expect(app.getByRole('heading', { name: 'Which page should the squad review?' })).toBeVisible();
    await app.locator('#design-url').fill(siteUrl);
    await app.locator('#design-url').press('Enter');
    await expect(app.locator('#consent-title')).toBeVisible({ timeout: 60_000 });
    await expect(app.locator('.consent .lead')).not.toContainText('PRD');
    await approve(app);
    await waitState(app, 'reviews finished', (s) => s.members.length > 0 && s.members.every((m: { writer: { status: string } }) => m.writer.status === 'done'), 120_000);
    await expect(app.locator('.packline')).toContainText('Reviewing the page');
    const shots = find(stack.work, '.png');
    expect(shots.length, 'Chrome saved screenshots in the run folder').toBeGreaterThan(0);
    for (const p of shots) expect(statSync(p).size, p).toBeGreaterThan(1000);
    // Some request carried an image: the models were shown the page.
    expect(JSON.stringify(stack.requests().map((r) => r.messages))).toMatch(/image_url|data:image/);
    await combine(app);
    await blowItUp(app);
    await expect(app.getByRole('heading', { name: 'Your plan is ready' })).toBeVisible();
  });
});
