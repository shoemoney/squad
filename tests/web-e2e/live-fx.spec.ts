import { test, expect } from './support/fixtures';
import { approve, getPlanPrice, waitState } from './support/ui';
import type { Page } from '@playwright/test';
import { inflateSync } from 'node:zlib';

// The long waits: a writer's call is open for a while before its first word. The page must show that, from real
// facts (the call is open, the clock, the chunks), and must stay still with reduced motion or Effects off.
const SLOW = { mock: { MOCK_LEAD: '6', MOCK_DELAY: '0.05' } };

const railHash = (page: Page) => page.evaluate(() => {
  const c = document.querySelector('.rail-fx') as HTMLCanvasElement;
  const d = c.getContext('2d')!.getImageData(0, 0, c.width, c.height).data;
  let hsh = 0; let lit = 0;
  for (let i = 3; i < d.length; i += 4 * 5) { hsh = (hsh * 31 + d[i]) | 0; if (d[i]) lit++; }
  return { hsh, lit };
});
const runningForever = (page: Page, scope: string) => page.evaluate((sel) => document.getAnimations().filter((a) => {
  const t = a.effect as KeyframeEffect | null; const el = t && (t.target as Element | null);
  return a.playState === 'running' && el && el.closest && el.closest(sel) && t!.getComputedTiming().iterations === Infinity;
}).length, scope);


// ---- pixels: the worst contrast of the cells' text colours against what is really drawn behind them
function decodePng(buf: Buffer) {
  let o = 8; let w = 0; let hh = 0; let ct = 0; const idat: Buffer[] = [];
  while (o < buf.length) {
    const len = buf.readUInt32BE(o); const type = buf.toString('ascii', o + 4, o + 8); const d = buf.subarray(o + 8, o + 8 + len);
    if (type === 'IHDR') { w = d.readUInt32BE(0); hh = d.readUInt32BE(4); ct = d[9]; } else if (type === 'IDAT') idat.push(d);
    o += 12 + len;
  }
  const bpp = ct === 6 ? 4 : 3; const raw = inflateSync(Buffer.concat(idat)); const stride = w * bpp;
  const out = Buffer.alloc(hh * stride);
  for (let y = 0; y < hh; y++) {
    const f = raw[y * (stride + 1)]; const src = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
    const row = out.subarray(y * stride, (y + 1) * stride); const prev = y ? out.subarray((y - 1) * stride, y * stride) : Buffer.alloc(stride);
    for (let i = 0; i < stride; i++) {
      const a = i >= bpp ? row[i - bpp] : 0; const b = prev[i]; const c = i >= bpp ? prev[i - bpp] : 0;
      let v = src[i];
      if (f === 1) v += a; else if (f === 2) v += b; else if (f === 3) v += (a + b) >> 1;
      else if (f === 4) { const p = a + b - c; const pa = Math.abs(p - a); const pb = Math.abs(p - b); const pc = Math.abs(p - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? b : c; }
      row[i] = v & 255;
    }
  }
  return { w, h: hh, bpp, data: out };
}
const lin = (c: number) => { const v = c / 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
const lum = (r: number, g: number, b: number) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
/** Lowest contrast between each cell's text colour and the pixels really behind its text (text hidden, then measured). */
async function worstCellContrast(page: Page) {
  const boxes = await page.evaluate(() => {
    const out: { x: number; y: number; w: number; h: number; rgb: number[]; what: string }[] = [];
    for (const c of document.querySelectorAll('.rail-cell')) {
      for (const sel of ['.rail-nick', '.rail-meta', '.rail-verb']) {
        const n = c.querySelector(sel) as HTMLElement | null; if (!n || !n.offsetWidth) continue;
        const r = n.getBoundingClientRect(); const rgb = (getComputedStyle(n).color.match(/[\d.]+/g) || []).map(Number);
        out.push({ x: Math.floor(r.left), y: Math.floor(r.top), w: Math.ceil(Math.min(r.width, n.scrollWidth)), h: Math.ceil(r.height), rgb, what: `${(c as HTMLElement).dataset.st} ${sel} "${n.textContent}"` });
      }
    }
    return out;
  });
  // inline <style> is refused by the page's CSP: hide the text through the CSS object model instead
  await page.evaluate(() => { for (const n of document.querySelectorAll('.rail-cell, .rail-cell *')) (n as HTMLElement).style.setProperty('color', 'transparent', 'important'); });
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  await page.waitForTimeout(120);
  let worst = { ratio: 99, what: '' };
  for (const b of boxes) {
    if (b.w < 2 || b.h < 2) continue;
    const img = decodePng(await page.screenshot({ clip: { x: b.x, y: b.y, width: b.w, height: b.h } }));
    const lt = lum(b.rgb[0], b.rgb[1], b.rgb[2]);
    for (let i = 0; i < img.data.length; i += img.bpp) {
      const lb = lum(img.data[i], img.data[i + 1], img.data[i + 2]);
      const ratio = (Math.max(lt, lb) + 0.05) / (Math.min(lt, lb) + 0.05);
      if (ratio < worst.ratio) worst = { ratio, what: b.what };
    }
  }
  await page.evaluate(() => { for (const n of document.querySelectorAll('.rail-cell, .rail-cell *')) (n as HTMLElement).style.removeProperty('color'); });
  return worst;
}

async function startWriters(page: Page) {
  await getPlanPrice(page, 'A pocket garden planner');
  await approve(page);
  await expect(page.locator('.rail[data-open="true"] .rail-cell')).toHaveCount(6);
}

test.describe('live effects while calls are in flight', () => {
  test.use({ stackOptions: SLOW });

  test('motion on: cells, squad bar, panel edge and the trace all move while a writer is silent', async ({ app }) => {
    await startWriters(app);
    await expect(app.locator('.rail-cell[data-st="thinking"]').first()).toBeVisible();
    await expect(app.locator('.squadbar .sb-seg[data-st="live"]')).toHaveCount(6);
    await expect(app.locator('#tabpanel[data-alive="true"]')).toBeVisible();
    // the clock ticks (a fact, not a loop) and the canvas is redrawn (the scanner crosses the cells)
    const t0 = await app.locator('.rail-cell').first().locator('.rail-meta').textContent();
    const seen = new Set<number>();
    for (let i = 0; i < 6; i++) { seen.add((await railHash(app)).hsh); await app.waitForTimeout(160); }
    expect(seen.size, 'the trace canvas changes between frames').toBeGreaterThan(2);
    await expect(app.locator('.rail-cell').first().locator('.rail-meta')).not.toHaveText(t0 ?? '', { timeout: 5000 });
    expect(await runningForever(app, '.squadbar')).toBeGreaterThan(0);
    // chunks spike the trace: once words arrive the cell says writing and shows a count
    await expect(app.locator('.rail-cell[data-st="writing"]').first()).toBeVisible({ timeout: 30_000 });
    await expect(app.locator('.rail-cell[data-st="writing"] .rail-meta').first()).toContainText(/· \d/);
    // when a draft lands the cell turns to landed; the bar segment goes solid
    await waitState(app, 'a writer done', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await expect(app.locator('.rail-cell[data-st="landed"]').first()).toBeVisible();
    await expect(app.locator('.squadbar .sb-seg[data-st="done"]').first()).toBeVisible();
    // a cell is a shortcut to that writer's tab
    await app.locator('.rail-cell').nth(2).click();
    await expect(app.locator('.tabs [role=tab]').nth(2)).toHaveAttribute('aria-selected', 'true');
  });

  test.describe('reduced motion', () => {
    test.use({ stackOptions: SLOW, contextOptions: { reducedMotion: 'reduce' } });
    test('nothing moves, but the counters and state marks still show the work', async ({ app }) => {
      await startWriters(app);
      await expect(app.locator('.rail-cell[data-st="thinking"]').first()).toBeVisible();
      await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
      expect(await runningForever(app, '.rail, .squadbar, #tabpanel, .tabs')).toBe(0);
      await expect.poll(async () => (await railHash(app)).lit, { message: 'the still bars are drawn' }).toBeGreaterThan(0);
      const a = await railHash(app); await app.waitForTimeout(500); const b = await railHash(app);
      expect(a.hsh, 'the canvas is a still bar, not a trace').toBe(b.hsh);
      const t0 = await app.locator('.rail-cell').first().locator('.rail-meta').textContent();
      await expect(app.locator('.rail-cell').first().locator('.rail-meta')).not.toHaveText(t0 ?? '', { timeout: 5000 }); // the clock still counts
      await expect(app.locator('.squadbar .sb-seg[data-st="live"]')).toHaveCount(6);
      const hatched = await app.locator('.squadbar .sb-seg[data-st="live"]').first().evaluate((e) => getComputedStyle(e).backgroundImage);
      expect(hatched).toContain('repeating-linear-gradient'); // live reads differently from done without motion
    });
  });

  test('Effects off turns the motion off, keeps the facts', async ({ app }) => {
    await app.evaluate(() => localStorage.setItem('squad-effects', 'off'));
    await app.reload();
    await expect(app.getByRole('heading', { name: 'What would you like to do?' })).toBeVisible();
    await startWriters(app);
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
    expect(await runningForever(app, '.rail, .squadbar, #tabpanel, .tabs')).toBe(0);
    await expect.poll(async () => (await railHash(app)).lit, { message: 'the still bars are drawn' }).toBeGreaterThan(0);
    const a = await railHash(app); await app.waitForTimeout(500);
    expect((await railHash(app)).hsh).toBe(a.hsh);
    await expect(app.locator('.rail-cell[data-st="thinking"] .rail-meta').first()).toContainText(':');
  });
  test('the count follows the stream: a number shows within a second of the first chunk, and keeps climbing', async ({ app }) => {
    await startWriters(app);
    await waitState(app, 'a first chunk', (s) => s.members.some((m: { writer: { text: string } }) => (m.writer.text || '').length > 0));
    const cell = app.locator('.rail-cell[data-st="writing"] .rail-meta').first();
    await expect(cell).toContainText(/· \d/, { timeout: 1000 });
    const n0 = await cell.textContent();
    await expect(cell).not.toHaveText(n0 ?? '', { timeout: 3000 });
  });

  test('a detour to the reader keeps the clocks and the real finish times', async ({ app }) => {
    await startWriters(app);
    await waitState(app, 'a writer done', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await expect(app.locator('.rail-cell[data-st="landed"]').first()).toBeVisible();
    const metas = async () => app.locator('.rail-cell').evaluateAll((cs) => cs.map((c) => ({ st: (c as HTMLElement).dataset.st, t: c.querySelector('.rail-meta')!.textContent || '' })));
    const before = await metas();
    const doneIdx = before.findIndex((c) => c.st === 'landed');
    expect(before[doneIdx].t).toMatch(/^done \d+:\d\d$/);
    expect(before[doneIdx].t, 'a landed draft never shows a zero duration').not.toBe('done 0:00');
    await app.locator('.rail-cell').nth(doneIdx).click();
    await app.keyboard.press('o');
    await expect(app.locator('.rail')).toHaveCount(0); // the reader replaced the run view
    await expect(app.locator('.squadbar')).toHaveCount(0); // and the old rail cleaned up after itself
    await app.waitForTimeout(1500);
    await app.keyboard.press('Escape');
    await expect(app.locator('.rail-cell').first()).toBeVisible();
    const after = await metas();
    const secs = (t: string) => { const m = t.match(/(\d+):(\d\d)/); return m ? Number(m[1]) * 60 + Number(m[2]) : -1; };
    expect(after[doneIdx].t, 'the landed draft keeps its real duration').toBe(before[doneIdx].t);
    for (let i = 0; i < before.length; i++) {
      if (before[i].st === 'writing' || before[i].st === 'thinking') {
        if (after[i].st === 'landed') { expect(secs(after[i].t)).toBeGreaterThanOrEqual(secs(before[i].t)); continue; }
        expect(secs(after[i].t), `cell ${i} is still counting from where it was, not from zero`).toBeGreaterThanOrEqual(secs(before[i].t) + 1);
      }
    }
    await expect(app.locator('.squadbar')).toHaveCount(1);
  });

  test('a cell tap moves focus to the tab, and a cell label has no ticking time', async ({ app }) => {
    await startWriters(app);
    const label = await app.locator('.rail-cell').nth(3).getAttribute('aria-label');
    expect(label).toMatch(/^[^,]+, drafting: (thinking|writing|landed)\. Open its tab\.$/);
    await app.locator('.rail-cell').nth(3).click();
    await expect(app.locator('#tab-3')).toBeFocused();
    await expect(app.locator('.rail-verb').first()).toHaveText('drafting');
  });

  test('wait clock is filled the moment it appears', async ({ app }) => {
    await startWriters(app);
    await app.locator('.rail-cell').nth(1).click();
    await expect(app.locator('.wait-clock')).toHaveText(/^\d+:\d\d$/, { timeout: 500 });
  });

  for (const theme of ['squad-light', 'squad-dark']) {
    test(`cell text stays at 4.5:1 or better while live and landed (${theme})`, async ({ app }) => {
      await app.locator('#theme').selectOption(theme);
      await startWriters(app);
      await waitState(app, 'a writer done', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'done'));
      await expect(app.locator('.rail-cell[data-st="landed"]').first()).toBeVisible();
      await app.waitForTimeout(1200); // past the landing wash
      const w = await worstCellContrast(app);
      expect(w.ratio, w.what).toBeGreaterThanOrEqual(4.5);
    });
  }

  test.describe('reduced motion contrast', () => {
    test.use({ stackOptions: SLOW, contextOptions: { reducedMotion: 'reduce' } });
    for (const theme of ['squad-light', 'squad-dark']) {
      test(`landed and live text reads at 4.5:1 the moment it lands (${theme})`, async ({ app }) => {
        await app.locator('#theme').selectOption(theme);
        await startWriters(app);
        await waitState(app, 'a writer done', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'done'));
        await expect(app.locator('.rail-cell[data-st="landed"]').first()).toBeVisible();
        const w = await worstCellContrast(app); // right after the landing: nothing may still be fading
        expect(w.ratio, w.what).toBeGreaterThanOrEqual(4.5);
      });
    }
  });

  test('every signature mark reads at 3:1 on the cells, light and dark', async ({ app }) => {
    await startWriters(app);
    for (const theme of ['squad-light', 'squad-dark']) {
      await app.locator('#theme').selectOption(theme);
      const measure = () => app.evaluate(() => {
        const lin = (c: number) => { const v = c / 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
        const rgb = (str: string) => { const m = (str.match(/[\d.]+/g) || []).map(Number); const k = str.startsWith('color(') ? 255 : 1; return [m[0] * k, m[1] * k, m[2] * k]; };
        const L = (str: string) => { const [r, g, b] = rgb(str); return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b); };
        return [...document.querySelectorAll('.rail-cell')].map((c) => {
          const dot = getComputedStyle(c.querySelector('.rail-dot')!).backgroundColor;
          const sig = dot === 'rgba(0, 0, 0, 0)' ? getComputedStyle(c).borderLeftColor : dot;
          const ls = L(sig); const lb = L(getComputedStyle(c).backgroundColor);
          return { nick: c.querySelector('.rail-nick')!.textContent, ratio: (Math.max(ls, lb) + 0.05) / (Math.min(ls, lb) + 0.05) };
        });
      });
      // the cells follow a theme change on the next sync: give them a moment, then every mark must read
      await expect.poll(async () => Math.min(...(await measure()).map((x) => x.ratio)), { message: theme, timeout: 5000 }).toBeGreaterThanOrEqual(3);
    }
  });

  test('Effects off then on redraws at once', async ({ app }) => {
    await startWriters(app);
    await expect(app.locator('.rail-cell[data-st="thinking"], .rail-cell[data-st="writing"]').first()).toBeVisible();
    await app.locator('#fx-toggle').click();
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'reduced');
    await expect.poll(async () => (await railHash(app)).lit).toBeGreaterThan(0);
    const still = await railHash(app); await app.waitForTimeout(400);
    expect((await railHash(app)).hsh).toBe(still.hsh);
    await app.locator('#fx-toggle').click();
    await expect(app.locator('html')).toHaveAttribute('data-motion', 'full');
    const seen = new Set<number>();
    for (let i = 0; i < 6; i++) { seen.add((await railHash(app)).hsh); await app.waitForTimeout(150); }
    expect(seen.size, 'the trace moves again without waiting for a stage event').toBeGreaterThan(2);
  });

  test('the loop is idle while the rail is scrolled out of view', async ({ app }) => {
    await startWriters(app);
    await app.evaluate(() => { const sp = document.createElement('div'); sp.id = 'fx-spacer'; sp.style.height = '4000px'; document.getElementById('view')!.append(sp); window.scrollTo(0, 3000); });
    await app.waitForTimeout(500);
    const frames = await app.evaluate(() => new Promise<number>((res) => {
      const c = document.querySelector('.rail-fx') as HTMLCanvasElement; const ctx = c.getContext('2d')!;
      let n = 0; const orig = ctx.clearRect.bind(ctx); ctx.clearRect = (...a: [number, number, number, number]) => { n++; return orig(...a); };
      setTimeout(() => res(n), 1000);
    }));
    expect(frames, 'no draws while offscreen').toBeLessThanOrEqual(1);
  });
});

test.describe('the rail on a phone', () => {
  test.use({ stackOptions: SLOW, viewport: { width: 390, height: 844 } });
  test('slim rows, no truncation, and the height holds for the whole phase', async ({ app }) => {
    await startWriters(app);
    await app.waitForTimeout(700); // the open transition
    const geom = () => app.evaluate(() => {
      const r = document.querySelector('.rail')!.getBoundingClientRect();
      return { h: Math.round(r.height), cut: [...document.querySelectorAll('.rail-nick, .rail-meta')].filter((n) => n.scrollWidth > n.clientWidth).map((n) => n.textContent), wide: document.documentElement.scrollWidth > innerWidth };
    });
    const g0 = await geom();
    expect(g0.h, 'the rail is slim').toBeLessThanOrEqual(140);
    expect(g0.cut, 'nothing is truncated at 390px').toEqual([]);
    expect(g0.wide).toBe(false);
    await waitState(app, 'a first chunk', (s) => s.members.some((m: { writer: { text: string } }) => (m.writer.text || '').length > 0));
    await waitState(app, 'a writer done', (s) => s.members.some((m: { writer: { status: string } }) => m.writer.status === 'done'));
    await app.waitForTimeout(500);
    const g1 = await geom();
    expect(g1.h, 'thinking, writing and landed all take the same height').toBe(g0.h);
    expect(g1.cut, 'nothing is truncated once words stream and drafts land').toEqual([]);
    const shot = await app.locator('.rail-cell').first().boundingBox();
    expect(shot!.height).toBeLessThan(48);
  });
});
