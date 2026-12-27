// Effects: milestone banners and title cards, sparks, and the Blow it up battle drawn from real events.
// Every effect is tied to something that happened (a writer landed, an attacker finished, the leader ruled).
// With prefers-reduced-motion (or Effects off) nothing moves: the same facts show as static text and marks.
import { store, ui, on, modeWords } from './core.js';
import { h, motion, chars, display, announce } from './ui.js';
import { icon } from './icons.js';

const DEFAULT_SIGS = ['#e0825a', '#a78bfa', '#19c39a', '#5b9bff', '#e6e9ef', '#ff4fa3', '#acd64c'];
export const signatures = () => (store.themes && store.themes.signatures ? store.themes.signatures : DEFAULT_SIGS);
export const signature = (i) => signatures()[i % 7];
/** The signature colour for text: app.js sets --sig-text-N to a version that reads at 4.5:1 on this theme. */
export const sigText = (i) => `var(--sig-text-${i % 7}, var(--text))`;
const cssVar = (name, fallback) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() || fallback;

// ---------------------------------------------------------------- the terminal's story lines

const AIM = ['{n} takes aim at the plan…', '{n} lines up a shot…', '{n} circles the plan…', '{n} steps into the ring…', '{n} loads up…', '{n} sneaks in close…'];
const STRIKE = ['{n} FIRES! {h}', '{n} shoots: {h}', 'Uppercut by {n}! {h}', '{n} drops a bomb: {h}', '{n} lands a flying kick: {h}', '{n} zaps the plan: {h}', '{n} slams the hammer: {h}', '{n} looses an arrow: {h}', '{n} spins a roundhouse: {h}', '{n} launches a missile: {h}', '{n} slashes through: {h}', '{n} lights the fuse: {h}'];
const WHIFF = ['{n} whiffs: 0 hits', '{n} swings at air: 0 hits', '{n} finds nothing to hit: 0 hits'];
const DRAFT = ['drafting its strike', 'winding up', 'charging a combo', 'lining up the next blow'];
const THINK = ['studying the weak spots', 'sizing up the plan', 'hunting for cracks'];

const MASK = (1n << 64n) - 1n;
function mix64(z) {
  z = (z + 0x9e3779b97f4a7c15n) & MASK;
  z = ((z ^ (z >> 30n)) * 0xbf58476d1ce4e5b9n) & MASK;
  z = ((z ^ (z >> 27n)) * 0x94d049bb133111ebn) & MASK;
  return z ^ (z >> 31n);
}
/** The terminal's stable pick: the same nick and event number always give the same line. */
export function pick(nick, event, len) {
  let hash = 0xcbf29ce484222325n;
  const bytes = [...new TextEncoder().encode(nick), ...Array.from({ length: 8 }, (_, i) => Number((BigInt(event) >> BigInt(8 * i)) & 0xffn))];
  for (const b of bytes) { hash ^= BigInt(b); hash = (hash * 0x100000001b3n) & MASK; }
  return Number(mix64(hash) % BigInt(Math.max(len, 1)));
}
const hitsPhrase = (n) => (n === 1 ? '1 hit' : `${n} hits`);
export const countHits = (text) => ((text || '').match(/^#{2,4}\s*D\d+/gm) || []).length;
/** A saved run keeps one findings file: the hits each reviewer landed, by nick, read back from its sections. */
function savedHitsByNick(text) {
  const out = {};
  const body = String(text || '').split(/^## Dropped/m)[0];
  const parts = body.split(/^### Reviewer \w+ \(([^,)\n]+)[^\n]*$/m);
  for (let i = 1; i + 1 < parts.length; i += 2) out[parts[i].trim().toLowerCase()] = countHits(parts[i + 1]);
  return out;
}
const fill = (tpl, n, hits) => tpl.replace('{n}', n).replace('{h}', hitsPhrase(hits));

// ---------------------------------------------------------------- sparks

class Sparks {
  constructor(canvas) {
    this.canvas = canvas;
    this.ctx = canvas.getContext('2d');
    this.parts = [];
    this.bolts = [];
    this.running = false;
    this.last = 0;
    this.dpr = Math.min(2, window.devicePixelRatio || 1);
    this.holes = null; // () => [{x, y, w, h}]: areas that must stay clear (text); rubbed out after every frame
  }
  size(w, h2) {
    const c = this.canvas;
    c.width = Math.max(1, Math.floor(w * this.dpr));
    c.height = Math.max(1, Math.floor(h2 * this.dpr));
    this.w = w; this.h = h2;
  }
  burst(x, y, { color = '#4A9EF5', count = 22, speed = 260, life = 0.7, gravity = 380, spread = Math.PI * 2, angle = 0 } = {}) {
    if (motion.reduced) return;
    for (let i = 0; i < count; i++) {
      const a = angle + (Math.random() - 0.5) * spread;
      const v = speed * (0.35 + Math.random() * 0.65);
      this.parts.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, t: 0, life: life * (0.6 + Math.random() * 0.6), color, g: gravity });
    }
    this.go();
  }
  bolt(x0, y0, x1, y1, color, dur, done) {
    if (motion.reduced) { done && done(); return; }
    this.bolts.push({ x0, y0, x1, y1, color, dur, t: 0, done });
    this.go();
  }
  go() {
    if (this.running) return;
    this.running = true;
    this.last = performance.now();
    requestAnimationFrame((t) => this.frame(t));
  }
  frame(now) {
    const dt = Math.min(0.05, (now - this.last) / 1000);
    this.last = now;
    const { ctx, dpr } = this;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, this.w, this.h);
    ctx.lineCap = 'round';
    for (const b of this.bolts) {
      b.t += dt;
      const k = Math.min(1, b.t / b.dur);
      const e = k * k * (3 - 2 * k);
      const hx = b.x0 + (b.x1 - b.x0) * e; const hy = b.y0 + (b.y1 - b.y0) * e;
      const tk = Math.max(0, e - 0.28);
      const tx = b.x0 + (b.x1 - b.x0) * tk; const ty = b.y0 + (b.y1 - b.y0) * tk;
      ctx.strokeStyle = b.color; ctx.lineWidth = 3; ctx.globalAlpha = 0.95;
      ctx.beginPath(); ctx.moveTo(tx, ty); ctx.lineTo(hx, hy); ctx.stroke();
      if (k >= 1 && !b.fired) { b.fired = true; b.done && b.done(); }
    }
    this.bolts = this.bolts.filter((b) => b.t < b.dur + 0.02);
    for (const p of this.parts) {
      p.t += dt; p.vy += p.g * dt; p.x += p.vx * dt; p.y += p.vy * dt;
      const a = Math.max(0, 1 - p.t / p.life);
      ctx.globalAlpha = a; ctx.strokeStyle = p.color; ctx.lineWidth = 2;
      ctx.beginPath(); ctx.moveTo(p.x, p.y); ctx.lineTo(p.x - p.vx * 0.035, p.y - p.vy * 0.035); ctx.stroke();
    }
    ctx.globalAlpha = 1;
    if (this.holes) {
      // Invalidation tracks streaming text, layout and viewport changes.
      for (const r of this.holes()) ctx.clearRect(r.x, r.y, r.w, r.h);
    }
    this.parts = this.parts.filter((p) => p.t < p.life);
    if (this.parts.length || this.bolts.length) requestAnimationFrame((t) => this.frame(t));
    else { this.running = false; ctx.clearRect(0, 0, this.w, this.h); }
  }
}

// ---------------------------------------------------------------- global layer, banner, title card

let layer = null;
let banner = null;
let card = null;
let zone = null;
let activeBattle = null;
export function setBattle(b) { activeBattle = b; }
/** Milestone banners and title cards live in this reserved zone (inside the run header), never over the page. */
export function setFxZone(el) {
  zone = el;
  if (zone && banner) zone.append(banner, card);
}

/** Rectangles sparks must never cover: every piece of text, and whole opaque panels and form controls. */
let holesCache = null;
const invalidateHoles = () => { holesCache = null; };
function textHoles() {
  if (holesCache) return holesCache;
  const shell = document.getElementById('shell');
  if (!shell) return [];
  const out = [];
  const vh = window.innerHeight;
  const push = (r, pad) => { if (r.width > 1 && r.height > 1 && r.bottom > 0 && r.top < vh) out.push({ x: r.left - pad, y: r.top - pad, w: r.width + pad * 2, h: r.height + pad * 2 }); };
  const solid = '.tabpanel, .card, .next, .opts, .fold, input, textarea, select, .combo-list, .banner, .titlecard, .stream, .doc, .reader';
  const range = document.createRange();
  // A live stream's scrolled-out lines lie outside its panel's box (clipped, but still laid out there): keep clear of them too.
  const pushScrolledOut = (panel) => {
    for (const s of panel.matches('.stream') ? [panel] : panel.querySelectorAll('.stream')) {
      const box = s.getBoundingClientRect();
      range.selectNodeContents(s);
      for (const r of range.getClientRects()) if (r.top < box.top || r.bottom > box.bottom) push(r, 5);
    }
  };
  const walker = document.createTreeWalker(shell, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
    acceptNode(n) {
      if (n.nodeType === 1) {
        if (n.hidden || n.classList.contains('sr-only')) return NodeFilter.FILTER_REJECT;
        if (n.matches(solid)) { push(n.getBoundingClientRect(), 4); pushScrolledOut(n); return NodeFilter.FILTER_REJECT; }
        return NodeFilter.FILTER_SKIP;
      }
      return n.nodeValue.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT;
    },
  });
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    range.selectNodeContents(n);
    for (const r of range.getClientRects()) push(r, 5);
  }
  holesCache = out;
  return out;
}

export function fxStart(canvas) {
  layer = new Sparks(canvas);
  layer.holes = textHoles;
  const shell = document.getElementById('shell');
  if (shell) {
    new ResizeObserver(invalidateHoles).observe(shell);
  }
  window.addEventListener('resize', invalidateHoles);
  window.addEventListener('scroll', invalidateHoles, true);
  document.fonts?.addEventListener('loadingdone', invalidateHoles);
  const fit = () => layer.size(window.innerWidth, window.innerHeight);
  fit();
  window.addEventListener('resize', fit);
  // A DOM update may precede the next animation frame. Erase the old frame
  // immediately so newly laid-out text can never sit under stale spark pixels.
  const clear = () => {
    invalidateHoles();
    layer.ctx.save();
    layer.ctx.resetTransform();
    layer.ctx.clearRect(0, 0, canvas.width, canvas.height);
    layer.ctx.restore();
  };
  new MutationObserver(clear).observe(document.getElementById('shell'), {
    subtree: true, childList: true, characterData: true, attributes: true,
  });
  window.addEventListener('scroll', clear, true);
  banner = h('div', { class: 'banner', role: 'status', hidden: true });
  card = h('div', { class: 'titlecard', 'aria-hidden': 'true', hidden: true });
  if (zone) zone.append(banner, card);
}

let bannerTimer = 0;
let cardTimer = 0;
/** "WRITER IN" becomes "Writer in"; PRD stays upper case and v2 stays lower case. */
function sentence(t) {
  const low = String(t).toLowerCase().replace(/\bprd\b/g, 'PRD');
  return (low[0] === 'v' && /^v\d/.test(low) ? low : low.charAt(0).toUpperCase() + low.slice(1));
}

function showBanner(text, ms, title) {
  if (!banner) return;
  if (!zone || !banner.isConnected) { announce(text); return; }
  banner.textContent = text;
  banner.hidden = false;
  banner.classList.remove('in'); void banner.offsetWidth; banner.classList.add('in');
  clearTimeout(bannerTimer);
  bannerTimer = setTimeout(() => { banner.hidden = true; }, ms + 300);
  if (!title || motion.reduced) { clearTimeout(cardTimer); card.hidden = true; } // never leave the last card up under a new banner
  if (title && !motion.reduced) {
    card.textContent = sentence(title);
    card.hidden = false;
    card.classList.remove('in'); void card.offsetWidth; card.classList.add('in');
    clearTimeout(cardTimer);
    cardTimer = setTimeout(() => { card.hidden = true; }, ms);
  }
}

function tabBurst(index, color, count = 26) {
  const el = document.getElementById(`tab-${index}`);
  if (!el || !layer) return;
  const r = el.getBoundingClientRect();
  layer.burst(r.left + r.width / 2, r.bottom - 4, { color, count, speed: 220, angle: -Math.PI / 2, spread: Math.PI * 0.9, gravity: 420, life: 0.8 });
}

/** A burst from a tab's lower edge, for moments outside the milestones (the questions arriving). Nothing under reduced motion. */
export function burstTab(index) { if (!motion.reduced) tabBurst(index, cssVar('--accent', '#4A9EF5'), 30); }

// "Blow it up started" waits for the approval: the price screen is not a start.
let heldBlow = null;
const priceOpen = () => !!(store.state && (store.state.quote || store.state.pricing || store.state.blow.rule.status === 'pricing'));

export function fxEvent(name, data) {
  if (heldBlow && (name === 'approved' || (name === 'stage' && /^attack:/.test(data.target) && data.stage.status === 'running'))) {
    const held = heldBlow; heldBlow = null;
    showBanner(modeWords(window.innerWidth < 600 ? held.short || held.banner : held.banner), held.ms || 1500, modeWords(held.title || ''));
  } else if (heldBlow && name === 'failed') heldBlow = null;
  if (name === 'milestone' && data.name === 'BlowStart' && priceOpen()) { heldBlow = data; return; }
  if (name === 'milestone') {
    const narrow = window.innerWidth < 600;
    const text = narrow ? data.short || data.banner : data.banner;
    if (text) showBanner(modeWords(text), data.ms || 1800, modeWords(data.title || ''));
    const m = /^WriterLands\((\d+)\)/.exec(data.name);
    const n = store.state ? store.state.members.length : 0;
    if (m) tabBurst(+m[1], signature(+m[1]), 22);
    else if (data.name === 'AllDone') for (let i = 0; i < n; i++) setTimeout(() => tabBurst(i, signature(i), 14), i * 90);
    else if (data.name === 'CombineStart') tabBurst(n, cssVar('--accent', '#4A9EF5'), 18);
    else if (data.name === 'UltimateDone') { tabBurst(n, cssVar('--accent', '#4A9EF5'), 40); setTimeout(() => tabBurst(n, cssVar('--yellow', '#f2c45a'), 28), 220); }
    else if (data.name === 'V2Lands' && activeBattle) activeBattle.victory();
    else if (data.name === 'V2Lands') tabBurst(n + 1, cssVar('--green', '#4cd48f'), 40);
  }
  if (activeBattle) activeBattle.event(name, data);
}

// ---------------------------------------------------------------- the battle

export function createBattle() {
  const sparks = { c: null };
  const canvas = h('canvas', { class: 'arena-fx', 'aria-hidden': 'true' });
  const fxc = new Sparks(canvas);
  const lanesEl = h('div', { class: 'lanes' });
  const targetEl = h('div', { class: 'target card', 'aria-labelledby': 'target-title' });
  const arena = h('div', { class: 'arena' }, canvas, lanesEl, targetEl);
  const logEl = h('ol', { class: 'storylog', role: 'log', 'aria-live': 'polite', 'aria-label': 'What is happening in the fight' });
  const cam = h('button', { type: 'button', class: 'btn ghost', 'aria-pressed': String(ui.camera), onclick: () => setCamera(!ui.camera) }, icon('camera'), h('span', null, 'Camera'), h('kbd', { 'aria-hidden': 'true' }, 'v'));
  const verdict = h('div', { class: 'verdict' });
  const el = h('div', { class: 'battle' },
    h('div', { class: 'row between' }, h('h3', null, 'Blow it up'), cam),
    arena, verdict, h('h3', { class: 'log-title' }, 'The fight so far'), logEl);

  const prev = { attack: [], rule: 'idle' };
  let total = 0;
  let hitsBy = [];
  let events = [];
  let lane = [];
  let counter = null;
  let shown = 0; // what the counter shows right now
  let countRaf = 0;
  let pendingLands = 0; // strikes whose bolt is still in the air
  let primed = false;
  let lastLaid = '';
  let started = false;
  let savedLanes = null; // a run opened from disk: per lane, the hits read from the saved findings (null: not in them)

  function setCamera(on) { ui.camera = on; cam.setAttribute('aria-pressed', String(on)); }

  function log(text, tone = 'info') {
    logEl.appendChild(h('li', { class: `tone-${tone}` }, text));
    while (logEl.children.length > 40) logEl.firstChild.remove();
    // Scroll the log box itself; the page only moves when the camera is on (see the lane focus below).
    logEl.scrollTop = logEl.scrollHeight;
    requestAnimationFrame(() => { logEl.scrollTop = logEl.scrollHeight; }); // once layout has settled, the last line is in view
  }

  function layout(s) {
    const sig = s.members.map((m) => m.nick).join('|');
    if (sig === lastLaid) return;
    lastLaid = sig;
    lanesEl.replaceChildren();
    lane = s.members.map((m, i) => {
      const status = h('span', { class: 'lane-status' });
      const hits = h('span', { class: 'lane-hits', 'aria-label': 'Hits' }, '0');
      const bar = h('span', { class: 'lane-bar', 'aria-hidden': 'true' }, h('span', { class: 'lane-fill' }));
      const node = h('div', { class: 'lane card', 'data-i': i, style: `--sig:${signature(i)}; --sig-text:${sigText(i)}` },
        h('div', { class: 'lane-head' }, h('span', { class: 'swatch', 'aria-hidden': 'true' }), h('strong', null, display(m.nick)), h('span', { class: 'dim lane-model' }, m.model.replace(/^~/, ''))),
        status, bar, h('div', { class: 'lane-foot' }, h('span', { class: 'dim' }, 'Hits'), hits));
      lanesEl.appendChild(node);
      return { node, status, hits, fill: bar.firstChild };
    });
    hitsBy = s.members.map(() => 0);
    events = s.members.map(() => 0);
  }

  function paintTarget(s) {
    const b = s.blow;
    const t = b.tally;
    // Settle on the total only when nothing is counting and no bolt is in flight; otherwise keep counting from what is shown.
    if (!countRaf && pendingLands === 0) shown = total;
    counter = h('span', { class: 'big count', 'aria-live': 'off' }, String(shown));
    const kids = [
      h('h4', { id: 'target-title' }, icon('target'), modeWords('The Ultimate PRD')),
      h('p', { class: 'dim' }, 'Findings landed'), counter,
    ];
    if (s.blow.rule.status === 'running' || s.blow.rule.status === 'pricing') kids.push(h('p', { class: 'chip running' }, h('span', { class: 'spin', 'aria-hidden': 'true' }), 'The leader is ruling'));
    if (t) {
      const part = (n, cls, label) => h('li', { class: cls }, h('span', { class: 'seg', style: `width:${t.found ? Math.max(3, (n / t.found) * 100) : 0}%` }), h('span', null, `${n} ${label}`));
      kids.push(h('ul', { class: 'tally', 'aria-label': 'What the leader ruled' },
        part(t.accepted, 'acc', 'accepted'), part(t.rejected, 'rej', 'rejected'), t.merged ? part(t.merged, 'mer', 'merged') : null, t.other ? part(t.other, 'oth', 'other') : null));
      kids.push(h('p', null, b.v2 ? `v2 is ready: ${t.patched} section${t.patched === 1 ? '' : 's'} changed.` : 'No section needed changing, so v1 stays as the final plan.'));
    }
    targetEl.replaceChildren(...kids.filter(Boolean));
  }

  function laneStatus(i, m) {
    const a = m.attack;
    const ln = lane[i];
    if (!ln) return;
    const n = display(m.nick);
    if (a.status === 'skipped') {
      ln.node.dataset.status = a.status;
      ln.status.textContent = `Sat out: ${a.reason}`;
      ln.hits.textContent = '-';
      return;
    }
    if (savedLanes) {
      const v = savedLanes[i];
      ln.node.dataset.status = 'done';
      ln.node.classList.add('struck');
      ln.status.textContent = v === null ? 'Not in the saved findings' : v === 0 ? 'Whiffed: nothing to hit' : `Landed ${hitsPhrase(v)}`;
      ln.hits.textContent = v === null ? '-' : String(v);
      return;
    }
    ln.node.dataset.status = a.status;
    if (a.status === 'idle') ln.status.textContent = 'Waiting for the Ultimate';
    else if (a.status === 'pricing') ln.status.textContent = 'Pricing';
    else if (a.status === 'running' || a.status === 'repairing') {
      const verb = a.text ? DRAFT[pick(m.nick, 1, DRAFT.length)] : THINK[pick(m.nick, 2, THINK.length)];
      ln.status.textContent = `${n} is ${verb}${a.text ? ` · ${chars(a.text.length)}` : ''}`;
    } else if (a.status === 'done') ln.status.textContent = hitsBy[i] === 0 ? 'Whiffed: nothing to hit' : `Landed ${hitsPhrase(hitsBy[i])}`;
    else if (a.status === 'failed') ln.status.textContent = `Out of the fight: ${a.reason || 'it failed'}`;
    ln.hits.textContent = String(hitsBy[i]);
  }

  function rect(node, host) {
    const a = node.getBoundingClientRect(); const b = host.getBoundingClientRect();
    return { x: a.left - b.left, y: a.top - b.top, w: a.width, h: a.height };
  }

  function strike(i, hits, m) {
    const n = display(m.nick);
    events[i] += 1;
    const tpl = hits === 0 ? WHIFF : STRIKE;
    log(fill(tpl[pick(m.nick, events[i], tpl.length)], n, hits), hits === 0 ? 'dim' : 'hit');
    hitsBy[i] = hits;
    total = hitsBy.reduce((x, y) => x + y, 0);
    const ln = lane[i];
    if (!ln) return;
    ln.node.classList.remove('spot');
    ln.node.classList.add('struck');
    let landed = false;
    const land = () => {
      if (landed) return;
      landed = true;
      pendingLands = Math.max(0, pendingLands - 1);
      targetEl.classList.remove('hit'); void targetEl.offsetWidth;
      if (!motion.reduced) targetEl.classList.add('hit');
      countUp(total);
      if (el.isConnected && !motion.reduced && hits > 0) {
        const t = rect(targetEl, arena);
        fxc.burst(t.x + 8, t.y + Math.min(t.h - 10, 40 + Math.random() * 40), { color: signature(i), count: 12 + Math.min(30, hits * 3), speed: 300, angle: Math.PI, spread: Math.PI * 0.8, gravity: 300 });
      }
    };
    if (el.isConnected && !motion.reduced && hits > 0) {
      const a = rect(ln.node, arena); const t = rect(targetEl, arena);
      const vertical = arena.classList.contains('stacked') || window.innerWidth < 760;
      const from = vertical ? { x: a.x + a.w / 2, y: a.y + a.h } : { x: a.x + a.w, y: a.y + a.h / 2 };
      const to = vertical ? { x: t.x + t.w / 2, y: t.y } : { x: t.x, y: t.y + Math.min(t.h - 20, 50 + i * 12) };
      pendingLands += 1;
      fxc.bolt(from.x, from.y, to.x, to.y, signature(i), 0.32, land);
      setTimeout(land, 1500); // never leave the counter waiting on a bolt
    } else land();
    laneStatus(i, m);
  }

  /** One counting loop at a time, from the number on screen up to `to`; a new strike takes over the running one. */
  function countUp(to) {
    cancelAnimationFrame(countRaf); countRaf = 0;
    if (motion.reduced || shown >= to) { shown = Math.max(shown, to); if (counter) counter.textContent = String(shown); return; }
    const from = shown;
    const start = performance.now();
    const step = (t) => {
      const k = Math.min(1, (t - start) / 420);
      shown = Math.max(shown, Math.round(from + (to - from) * k));
      if (counter) counter.textContent = String(shown);
      countRaf = k < 1 && el.isConnected ? requestAnimationFrame(step) : 0;
      if (!countRaf) shown = Math.max(shown, to);
    };
    countRaf = requestAnimationFrame(step);
  }

  function sizeCanvas() {
    const r = arena.getBoundingClientRect();
    if (r.width && (!fxc.w || Math.abs(fxc.w - r.width) > 1 || Math.abs(fxc.h - r.height) > 1)) fxc.size(r.width, r.height);
  }
  if (typeof ResizeObserver !== 'undefined') new ResizeObserver(sizeCanvas).observe(arena);

  function update(s) {
    layout(s);
    const first = !primed;
    if (first && s.from_disk && s.blow.rule.status === 'done' && s.members.every((m) => ['idle', 'skipped'].includes(m.attack.status))) {
      const byNick = savedHitsByNick(s.blow.findings);
      savedLanes = s.members.map((m) => (m.nick.toLowerCase() in byNick ? byNick[m.nick.toLowerCase()] : null));
      hitsBy = savedLanes.map((v) => v || 0);
    }
    s.members.forEach((m, i) => {
      const a = m.attack;
      const was = prev.attack[i] || 'idle';
      if (a.status !== was) {
        const n = display(m.nick);
        if (!first) {
          if (was === 'idle' && (a.status === 'running' || a.status === 'pricing')) {
            events[i] += 1;
            if (!started) { started = true; log(modeWords('Blow it up begins. The attackers go after the Ultimate PRD.'), 'info'); }
            log(fill(AIM[pick(m.nick, events[i], AIM.length)], n, 0), 'aim');
            lane[i].node.classList.add('spot');
            if (ui.camera && !motion.reduced && el.isConnected) lane[i].node.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
          }
          if (a.status === 'done') strike(i, countHits(a.text), m);
          if (a.status === 'skipped') log(`${n} sat out: ${a.reason}`, 'dim');
          if (a.status === 'failed') { log(`${n} is out of the fight: ${a.reason || 'it failed'}`, 'bad'); lane[i].node.classList.remove('spot'); }
        } else if (a.status === 'done') {
          hitsBy[i] = countHits(a.text); lane[i].node.classList.add('struck');
          events[i] += 1;
          log(`${n} landed ${hitsPhrase(hitsBy[i])}.`, hitsBy[i] ? 'hit' : 'dim');
        } else if (a.status === 'skipped') log(`${n} sat out: ${a.reason}`, 'dim');
        prev.attack[i] = a.status;
      }
      laneStatus(i, m);
    });
    const rs = s.blow.rule.status;
    if (rs !== prev.rule) {
      if (!first) {
        const found = hitsBy.reduce((x, y) => x + y, 0);
        if (rs === 'running' && prev.rule !== 'running') log(`The Squad Leader reads ${found} finding${found === 1 ? '' : 's'} and starts ruling…`, 'aim');
        if (rs === 'done') {
          const t = s.blow.tally;
          log(t ? `Rulings are in: ${t.accepted} accepted, ${t.rejected} rejected${t.merged ? `, ${t.merged} merged` : ''}.` : 'Rulings are in.', 'win');
          if (s.blow.v2) log(`v2 lands: ${t ? t.patched : '?'} section${t && t.patched === 1 ? '' : 's'} patched.`, 'win');
        }
        if (rs === 'failed') log(`The ruling failed: ${s.blow.rule.reason || 'it stopped'}`, 'bad');
      } else if (rs === 'done') log('The leader has ruled on every finding.', 'win');
      prev.rule = rs;
    }
    primed = true;
    total = hitsBy.reduce((x, y) => x + y, 0);
    if (savedLanes && total === 0 && s.blow.tally) total = s.blow.tally.found;
    paintTarget(s);
    setCamera(ui.camera);
    sizeCanvas();
  }

  function victory() {
    if (!el.isConnected || motion.reduced) return;
    sizeCanvas();
    const w = fxc.w || 400;
    const colors = [signature(0), signature(1), signature(2), signature(3), cssVar('--yellow', '#f2c45a')];
    for (let k = 0; k < 6; k++) {
      setTimeout(() => {
        const x = w * (0.12 + Math.random() * 0.76);
        const y = (fxc.h || 300) * (0.15 + Math.random() * 0.3);
        fxc.burst(x, y, { color: colors[k % colors.length], count: 46, speed: 240, life: 1.1, gravity: 160 });
      }, k * 380);
    }
  }

  /** The panel is re-attached on every repaint, which resets the log's scroll: put the last line back in view. */
  function pinLog() { logEl.scrollTop = logEl.scrollHeight; }
  return { el, update, victory, event() {}, setCamera, refresh() {}, pinLog };
}

// ---------------------------------------------------------------- the squad at work (calls in flight)
// The long waits are where a run used to sit still. Everything below is drawn from facts the page already has:
// which calls are open (stage status), when each opened, and every streamed chunk (the delta events). A cell per
// worker shows a trace of its real throughput; a silent call shows a flat line with a scanner because the call IS
// open; a chunk spikes the trace; a landing washes the cell's bottom band. Canvas 2D, so iOS Safari without WebGPU
// gets it too. Reduced motion or Effects off: no movement; the counters and the state colours still change.
//
// The facts live in a tracker at module level, fed by the event bus whether or not a run view is mounted. Opening a
// document (the reader throws the run view away) and coming back therefore shows the same clocks and real durations.
const WINDOW_S = 24; // the trace shows the last 24 seconds
const isLiveSt = (st) => !!st && ['pricing', 'running', 'repairing'].includes(st.status);
const isWorking = (st) => !!st && (st.status === 'running' || st.status === 'repairing');
const shortN = (n) => (n >= 1000 ? `${(n / 1000).toFixed(n >= 10000 ? 0 : 1)}k` : String(n));
const clock = (ms) => { const s = Math.max(0, Math.floor(ms / 1000)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
/** A signature colour that reads as a mark on this theme (3:1 and better): the same readable colour the text uses. */
const sigCol = (i) => cssVar(`--sig-text-${i % 7}`, signature(i));
/** The CSS form of the same colour, for `--sig` on a tab swatch or the panel edge. */
export const sigMark = (i) => `var(--sig-text-${i % 7}, ${signature(i)})`;

const PAST = { drafting: 'drafted', attacking: 'attacked', ruling: 'ruled', combining: 'combined' };
const TR = new Map(); // target -> {live, since, done, chars, approx, lastChunk, landedAt, ev:[{t,n}]}
let trSeen = false;
const targetsOf = (s) => [...s.members.flatMap((m, i) => [[`member:${i}`, m.writer], [`attack:${i}`, m.attack]]), ['combine', s.combine], ['blow', s.blow.rule]];
export function track(s, now = Date.now()) {
  if (!s || !s.members) return;
  const first = !trSeen; trSeen = true;
  for (const [target, st] of targetsOf(s)) {
    let r = TR.get(target);
    if (!r) { r = { target, live: false, since: 0, done: null, chars: 0, approx: false, lastChunk: 0, landedAt: 0, ev: [], status: 'idle' }; TR.set(target, r); }
    const was = r.live;
    r.live = isWorking(st);
    r.status = st.status;
    r.chars = (st.text || '').length + (st.think || '').length;
    if (r.live && !was) { r.since = now; r.ev = []; r.done = null; r.landedAt = 0; r.approx = first && r.chars > 0; } // opened mid-stream: the clock only knows since now
    else if (!r.live && was) { r.done = now - r.since; if (st.status === 'done') r.landedAt = now; }
    else if (!r.live && st.status !== 'done' && st.status !== 'failed') { r.done = null; r.landedAt = 0; }
  }
}
on((kind, data) => {
  if (kind !== 'event' || !data) return;
  if (data.name === 'started') for (const r of TR.values()) Object.assign(r, { live: false, since: 0, done: null, chars: 0, approx: false, lastChunk: 0, landedAt: 0, ev: [], status: 'idle' }); // a new plan: the old clocks are history
  track(store.state);
  if (data.name === 'delta' && data.data && data.data.text) {
    const r = TR.get(data.data.target);
    if (!r) return;
    const now = Date.now();
    r.ev.push({ t: now, n: data.data.text.length });
    if (r.ev.length > 600) r.ev.splice(0, 200);
    r.lastChunk = now;
  }
});
/** The live clock for a target, for the "waiting" line in a panel (empty when its call is not open). */
export function clockText(target) {
  const r = TR.get(target);
  return r && r.live ? `${r.approx ? '≥' : ''}${clock(Date.now() - r.since)}` : '';
}

/** The workers worth showing right now, by phase: attackers (and the leader's ruling), else the combine, else the writers. */
function phaseWorkers(s) {
  const ms = s.members;
  const ruling = isLiveSt(s.blow.rule);
  const attacking = ms.some((m) => isLiveSt(m.attack));
  const out = [];
  const yellow = cssVar('--yellow', '#f2c45a');
  if (attacking || ruling) {
    // The leader's cell is there from the first attacker on (waiting), so the rail keeps one height for the whole fight.
    ms.forEach((m, i) => { if (m.attack.status !== 'skipped' && (m.attack.status !== 'idle' || (attacking && m.writer.status === 'done'))) out.push({ target: `attack:${i}`, st: m.attack, nick: display(m.nick), color: sigCol(i), verb: 'attacking', tab: ms.length + 1 }); });
    out.push({ target: 'blow', st: s.blow.rule, nick: 'Leader', color: yellow, verb: 'ruling', tab: ms.length + 1 });
  } else if (isLiveSt(s.combine) && !['running', 'waiting'].includes(s.ask?.status)) {
    out.push({ target: 'combine', st: s.combine, nick: 'Leader', color: cssVar('--accent-text', '#4A9EF5'), verb: 'combining', tab: ms.length, wide: true });
  } else if (ms.some((m) => isLiveSt(m.writer))) {
    ms.forEach((m, i) => out.push({ target: `member:${i}`, st: m.writer, nick: display(m.nick), color: sigCol(i), verb: 'drafting', tab: i }));
  }
  return out;
}

export function createRail(onPick) {
  const ac = new AbortController();
  const { signal } = ac;
  let disposed = false;
  const canvas = h('canvas', { class: 'rail-fx', 'aria-hidden': 'true' });
  const grid = h('ul', { class: 'rail-grid', 'aria-label': 'Who is working right now' });
  const cap = h('p', { class: 'rail-cap', 'aria-hidden': 'true' });
  const bar = h('div', { class: 'squadbar', 'aria-hidden': 'true', hidden: true });
  const inner = h('div', { class: 'rail-in' }, cap, canvas, grid);
  const el = h('div', { class: 'rail', 'data-open': 'false' }, inner);
  document.body.append(bar);
  const ctx = canvas.getContext('2d');
  const compactMq = window.matchMedia('(max-width: 760px)');
  const V = new Map(); // target -> this view's record {t, cell, meta, name, sp, _xs, st, ...}
  let list = [];
  let key = '';
  let openUntil = 0;
  let raf = 0;
  let tick = 0;
  let closeT = 0;
  let paintT = 0;
  let visible = true;
  let lastFrame = 0;
  let dpr = 1;
  let cw = 0; let ch = 0;
  let rects = [];
  let parts = []; // packets flowing from the finished drafts into the leader
  let sNow = null;

  const anyLive = () => list.some((w) => w.t.live);
  const wantLoop = () => !disposed && visible && !document.hidden && !motion.reduced && el.dataset.open === 'true';

  function measure() {
    if (disposed) return;
    const r = inner.getBoundingClientRect();
    const d = Math.min(2, window.devicePixelRatio || 1);
    const w = Math.max(1, Math.floor(r.width * d)); const hh = Math.max(1, Math.floor(r.height * d));
    if (canvas.width !== w) canvas.width = w; // assigning the same size would clear the canvas: only resize on a change
    if (canvas.height !== hh) canvas.height = hh;
    dpr = d; cw = r.width; ch = r.height;
    rects = list.map((x) => { const c = x.cell.getBoundingClientRect(); return { x: c.left - r.left, y: c.top - r.top, w: c.width, h: c.height }; });
  }
  const ro = typeof ResizeObserver !== 'undefined' ? new ResizeObserver(() => { measure(); drawOnce(); }) : null;
  if (ro) ro.observe(inner);
  const io = typeof IntersectionObserver !== 'undefined' ? new IntersectionObserver((es) => { visible = es[es.length - 1].isIntersecting; if (visible) { paintCells(); kick(); drawOnce(); } }) : null;
  if (io) io.observe(el);

  function build(ws) {
    const nextKey = ws.map((w) => w.target).join('|');
    for (const w of ws) {
      let rec = V.get(w.target);
      if (!rec) { const t = TR.get(w.target); rec = { target: w.target, t, landedSeen: t ? t.landedAt : 0 }; V.set(w.target, rec); }
      Object.assign(rec, { color: w.color, nick: w.nick, verb: w.verb, tab: w.tab, wide: !!w.wide });
    }
    list = ws.map((w) => V.get(w.target));
    for (const rec of list) if (rec.cell) rec.cell.style.setProperty('--sig', rec.color);
    if (nextKey === key) return false;
    // keep keyboard focus through a rebuild: the same worker's new cell, else the tab it points at
    const act = document.activeElement;
    const hadFocus = grid.contains(act) && act.closest('.rail-cell');
    const focusTarget = hadFocus ? hadFocus.dataset.target : null;
    const focusTab = hadFocus ? Number(hadFocus.dataset.tab) : null;
    key = nextKey;
    grid.replaceChildren();
    grid.dataset.n = String(ws.length);
    for (const rec of list) {
      rec.meta = h('span', { class: 'rail-meta' });
      rec.name = h('strong', { class: 'rail-nick' }, rec.nick);
      rec.verbEl = h('span', { class: 'rail-verb', 'aria-hidden': 'true' }, rec.verb);
      rec.cell = h('button', { type: 'button', class: 'rail-cell' + (rec.wide ? ' wide' : ''), 'data-target': rec.target, 'data-tab': String(rec.tab), style: `--sig:${rec.color}`, onclick: () => onPick && onPick(rec.tab) },
        h('span', { class: 'rail-top' }, h('span', { class: 'rail-dot', 'aria-hidden': 'true' }), rec.name, rec.verbEl), rec.meta);
      grid.appendChild(h('li', { class: rec.wide ? 'wide' : '' }, rec.cell));
    }
    if (focusTarget !== null) {
      const same = list.find((r) => r.target === focusTarget);
      const back = same ? same.cell : document.getElementById(`tab-${focusTab}`) || document.querySelector('[role=tab][aria-selected=true]');
      if (back) back.focus({ preventScroll: true });
    }
    return true;
  }

  const stateOf = (rec) => {
    const t = rec.t; const st = rec.st;
    if (t.live) return t.chars ? 'writing' : 'thinking';
    if (st.status === 'done') return 'landed';
    if (st.status === 'failed') return 'failed';
    return 'waiting';
  };
  function paintCells() {
    if (disposed) return;
    const now = Date.now();
    for (const rec of list) {
      const t = rec.t; const st = rec.st;
      if (!st || !rec.cell) continue;
      const state = stateOf(rec);
      let line;
      if (t.live) line = `${t.approx ? '≥' : ''}${clock(now - t.since)}${t.chars ? ' · ' + shortN(t.chars) : ''}`;
      else if (state === 'landed') line = `done${t.done != null ? ' ' + clock(t.done) : ''}`;
      else if (state === 'failed') line = 'failed';
      else line = 'waiting';
      if (rec.meta.textContent !== line) rec.meta.textContent = line;
      if (rec.cell.dataset.st !== state) rec.cell.dataset.st = state;
      const said = state === 'failed' && (store.state.seat_recovery || []).some((p) => p.detail === st.reason) ? 'stopped' : state === 'landed' ? (PAST[rec.verb] || rec.verb) : rec.verb; // a landed draft says what it did, not what it is doing
      if (rec.verbEl.textContent !== said) rec.verbEl.textContent = said;
      // the label carries the state, never the ticking time: a screen reader is not read a new number every second
      const label = `${rec.nick}, ${rec.verb}: ${state}. Open its tab.`;
      if (rec.cell.getAttribute('aria-label') !== label) rec.cell.setAttribute('aria-label', label);
    }
    const verbs = [...new Set(list.map((r) => r.verb))];
    const working = list.filter((r) => r.t.live).length; const finished = list.filter((r) => r.st && r.st.status === 'done').length;
    const capText = verbs.length ? `${verbs.join(' and ')}: ${working} working${finished ? `, ${finished} done` : ''}` : '';
    if (cap.textContent !== capText) cap.textContent = capText;
    // the same clock on every "waiting" line in the panels
    for (const node of document.querySelectorAll('[data-clock]')) {
      const text = clockText(node.dataset.clock);
      if (node.textContent !== text) node.textContent = text;
    }
  }
  /** Chunks can come ten times a second: repaint the counts at most four times a second. */
  function paintSoon() {
    if (paintT || disposed) return;
    paintT = setTimeout(() => { paintT = 0; paintCells(); if (motion.reduced) drawOnce(); }, 250);
  }

  // ---- squad bar: one segment per worker, fixed to the top of the viewport (always visible, even scrolled down)
  function paintBar() {
    const show = el.dataset.open === 'true' && list.length > 0;
    bar.hidden = !show;
    document.documentElement.dataset.live = show && anyLive() ? 'on' : 'off';
    if (!show) return;
    if (bar.children.length !== list.length) bar.replaceChildren(...list.map(() => h('span', { class: 'sb-seg' })));
    list.forEach((rec, i) => {
      const seg = bar.children[i];
      seg.style.setProperty('--sig', rec.color);
      const st = rec.t.live ? 'live' : rec.st && rec.st.status === 'done' ? 'done' : rec.st && rec.st.status === 'failed' ? 'failed' : 'idle';
      if (seg.dataset.st !== st) seg.dataset.st = st;
    });
  }

  // ---- canvas drawing (every fade and drift is a function of elapsed time, so frame rate never changes how it looks)
  function draw(now, dt, tSec) {
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cw, ch);
    const reduced = motion.reduced;
    const compact = compactMq.matches;
    const maxChars = Math.max(1, ...list.map((r) => r.t.chars));
    list.forEach((rec, i) => {
      const t = rec.t;
      const r = rects[i];
      if (!r || !r.w) return;
      const bandH = compact ? 5 : 18; const base = r.y + r.h - (compact ? 4 : 7); const x0 = r.x + 8; const w = r.w - 16;
      ctx.save();
      ctx.beginPath(); ctx.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2); ctx.clip();
      // A landing or a chunk washes the cell's bottom band in its colour and fades; the band holds no text.
      if (!reduced) {
        const wash = Math.max(t.landedAt ? Math.max(0, 1 - (now - t.landedAt) / 800) * 0.4 : 0, t.lastChunk ? Math.max(0, 1 - (now - t.lastChunk) / 300) * 0.16 : 0);
        if (wash > 0.01) { const bh = compact ? 8 : 24; ctx.globalAlpha = wash; ctx.fillStyle = rec.color; ctx.fillRect(r.x, r.y + r.h - bh, r.w, bh); }
      }
      ctx.lineCap = 'round'; ctx.lineJoin = 'round';
      ctx.strokeStyle = rec.color;
      if (reduced) {
        // No movement: a bar of how much has arrived, relative to the busiest worker. State shows in colour and text.
        ctx.globalAlpha = 0.28; ctx.lineWidth = compact ? 3 : 4; ctx.beginPath(); ctx.moveTo(x0, base); ctx.lineTo(x0 + w, base); ctx.stroke();
        ctx.globalAlpha = t.live || (rec.st && rec.st.status === 'done') ? 1 : 0.3;
        ctx.beginPath(); ctx.moveTo(x0, base); ctx.lineTo(x0 + w * Math.min(1, t.chars / maxChars), base); ctx.stroke();
      } else if (t.live || (t.landedAt && now - t.landedAt < 800) || (rec.st && rec.st.status === 'done')) {
        while (t.ev.length && now - t.ev[0].t > WINDOW_S * 1000) t.ev.shift();
        // bucket real chunks into columns, newest at the right edge; each worker is scaled to its own busiest moment
        const cols = Math.max(8, Math.floor(w / 3)); const colMs = (WINDOW_S * 1000) / cols;
        const bins = new Float32Array(cols);
        for (const e of t.ev) { const k = cols - 1 - Math.floor((now - e.t) / colMs); if (k >= 0 && k < cols) bins[k] += e.n; }
        const top = Math.max(24, ...bins);
        ctx.globalAlpha = t.live ? 0.95 : 0.45; ctx.lineWidth = compact ? 1.5 : 2;
        ctx.beginPath();
        for (let k = 0; k < cols; k++) {
          const amp = Math.sqrt(bins[k] / top);
          const x = x0 + (k / (cols - 1)) * w;
          const y = base - amp * bandH;
          if (k === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
        if (t.live) {
          // The call is open: a scanner travels the baseline (silence is not stillness), faster after a chunk.
          const quiet = !t.ev.length || now - t.ev[t.ev.length - 1].t > 1500;
          const sx = x0 + ((tSec * (quiet ? 0.5 : 1.1) + i * 0.17) % 1) * w;
          const g = ctx.createLinearGradient(sx - 26, 0, sx + 6, 0);
          g.addColorStop(0, 'transparent'); g.addColorStop(1, rec.color);
          ctx.globalAlpha = quiet ? 0.7 : 1; ctx.fillStyle = g; ctx.fillRect(sx - 26, base - 1.5, 32, 3);
          ctx.globalAlpha = 1; ctx.beginPath(); ctx.arc(sx + 5, base, compact ? 2.4 : 3.2, 0, 6.3); ctx.fillStyle = rec.color; ctx.fill();
        }
      }
      if (rec.sp && rec.sp.length) {
        ctx.fillStyle = rec.color;
        for (const p of rec.sp) {
          p.t += dt; p.vy += 90 * dt;
          p.y = (p.y === undefined ? base : p.y) + p.vy * dt;
          p.x2 = (p.x2 === undefined ? r.x + p.x * r.w : p.x2) + p.vx * dt;
          ctx.globalAlpha = Math.max(0, 1 - p.t / p.life);
          if (p.y >= r.y + r.h - 24) ctx.fillRect(p.x2 - 1.5, p.y, 3, 3);
        }
        rec.sp = rec.sp.filter((p) => p.t < p.life);
      }
      ctx.restore();
    });
    // the combine: finished drafts sit at the left of the wide cell's bottom band and feed the leader node at its right,
    // one packet per real chunk. It all stays in the band under the text, so nothing crosses a word.
    const lead = list.find((r) => r.wide);
    if (lead && !reduced) {
      const r = rects[list.indexOf(lead)];
      if (r && r.w) {
        const drafts = sNow ? sNow.members.map((m, i) => ({ i, ok: m.writer.status === 'done' })).filter((d) => d.ok) : [];
        const base = r.y + r.h - (compact ? 4 : 9); const x0 = r.x + 10; const lx = r.x + r.w - (compact ? 8 : 16);
        const sq = compact ? 5 : 10; const gap = compact ? 7 : 14;
        ctx.save();
        ctx.beginPath(); ctx.rect(r.x + 1, r.y + r.h - (compact ? 9 : 26), r.w - 2, compact ? 8 : 25); ctx.clip();
        if (lead.t.live) { ctx.strokeStyle = lead.color; ctx.globalAlpha = 0.4; ctx.lineWidth = 2; ctx.setLineDash([6, 8]); ctx.lineDashOffset = -tSec * 28; ctx.beginPath(); ctx.moveTo(x0 + drafts.length * gap, base); ctx.lineTo(lx - 12, base); ctx.stroke(); ctx.setLineDash([]); }
        drafts.forEach((d, k) => { ctx.globalAlpha = 1; ctx.fillStyle = sigCol(d.i); ctx.fillRect(x0 + k * gap, base - sq / 2, sq - (compact ? 1 : 0), sq); lead._xs = lead._xs || []; lead._xs[d.i] = x0 + k * gap + sq / 2; });
        ctx.globalAlpha = 1; ctx.fillStyle = lead.color; ctx.beginPath(); ctx.arc(lx, base, (compact ? 3.5 : 7) + (lead.t.live ? Math.sin(tSec * 4) * (compact ? 0.5 : 1.2) : 0), 0, 6.3); ctx.fill();
        for (const p of parts) {
          p.k += dt / p.dur;
          const e = Math.min(1, p.k); const s = e * e * (3 - 2 * e);
          ctx.globalAlpha = Math.max(0, 1 - p.k * 0.5); ctx.fillStyle = p.color; ctx.fillRect(p.x0 + (lx - p.x0) * s - 3, base - 3, compact ? 4 : 6, compact ? 4 : 6);
        }
        parts = parts.filter((p) => p.k < 1);
        ctx.restore();
      }
    }
    ctx.globalAlpha = 1;
  }
  function drawOnce() { if (cw && !disposed) draw(Date.now(), 0, performance.now() / 1000); }
  function loop(ts) {
    raf = 0;
    if (!wantLoop()) return;
    raf = requestAnimationFrame(loop);
    if (ts - lastFrame < 32) return; // 30 frames a second is plenty for a trace
    const dt = Math.min(0.1, lastFrame ? (ts - lastFrame) / 1000 : 0.033);
    lastFrame = ts;
    draw(Date.now(), dt, ts / 1000);
  }
  function kick() { if (!raf && wantLoop()) { lastFrame = 0; raf = requestAnimationFrame(loop); } }

  function closeRail() {
    // never leave focus inside a cell that is about to go inert: hand it to the tab the cell points at
    const act = document.activeElement;
    const inCell = grid.contains(act) && act.closest('.rail-cell');
    el.dataset.open = 'false';
    if (inCell) { const back = document.getElementById(`tab-${inCell.dataset.tab}`) || document.querySelector('[role=tab][aria-selected=true]'); if (back) back.focus({ preventScroll: true }); }
  }
  function sync(s) {
    if (disposed) return;
    sNow = s;
    track(s);
    const ws = phaseWorkers(s);
    const now = Date.now();
    const rebuilt = build(ws);
    for (const rec of list) {
      const w = ws.find((x) => x.target === rec.target);
      rec.st = w.st;
      const t = rec.t;
      if (t.landedAt && t.landedAt !== rec.landedSeen) { rec.landedSeen = t.landedAt; if (now - t.landedAt < 2000) landSparks(rec); } // only a landing that happens while this view is up
    }
    if (anyLive()) openUntil = now + 3500;
    const open = list.length > 0 && (anyLive() || now < openUntil);
    if (open) el.dataset.open = 'true'; else closeRail();
    grid.inert = !open;
    if (open) { if (rebuilt || !cw) { requestAnimationFrame(() => { measure(); kick(); drawOnce(); }); } else { measure(); kick(); } }
    clearTimeout(closeT); closeT = 0;
    if (list.length && !anyLive() && open) closeT = setTimeout(() => sync(sNow), 3600);
    paintCells(); paintBar();
    if (open && !tick) tick = setInterval(() => { if (!document.hidden && visible) { paintCells(); if (motion.reduced) drawOnce(); } }, 1000);
    if (!open && tick) { clearInterval(tick); tick = 0; }
    if (motion.reduced && open) requestAnimationFrame(() => { measure(); drawOnce(); });
  }

  /** A draft landed: sparks leap from the cell's own bottom band (drawn in the rail, never over a word). */
  function landSparks(rec) {
    if (motion.reduced) return;
    rec.sp = [];
    for (let k = 0; k < 16; k++) rec.sp.push({ x: 0.15 + Math.random() * 0.7, vx: (Math.random() - 0.5) * 70, vy: -(20 + Math.random() * 45), t: 0, life: 0.5 + Math.random() * 0.3 });
    kick();
  }

  /** One streamed chunk arrived for `target`: the counts follow it (the tracker already holds the chunk), and for the
   *  combine, packets fly from the drafts into the leader. */
  function delta(d) {
    if (disposed || !d || !d.text) return;
    track(store.state);
    const rec = V.get(d.target);
    if (!rec) return;
    const now = Date.now();
    // the first words flip thinking to writing at once; later counts repaint at most four times a second
    if (rec.cell && rec.cell.dataset.st !== stateOf(rec)) paintCells(); else paintSoon();
    if (rec.wide && !motion.reduced && rects.length) {
      const idx = list.indexOf(rec); const r = rects[idx];
      const ok = sNow ? sNow.members.map((m, i) => (m.writer.status === 'done' ? i : -1)).filter((i) => i >= 0) : [];
      const k = Math.min(4, 1 + Math.floor(d.text.length / 40));
      for (let j = 0; j < k && ok.length && r && parts.length < 60; j++) { const i = ok[Math.floor(Math.random() * ok.length)]; parts.push({ x0: (rec._xs && rec._xs[i]) || r.x + 16, color: sigCol(i), k: 0, dur: 0.45 + Math.random() * 0.25 }); }
    }
    // a chunk also ticks the tab it belongs to
    if (!motion.reduced) {
      const tabEl = document.getElementById(`tab-${rec.tab}`);
      if (tabEl && (!tabEl._tk || now - tabEl._tk > 450)) { tabEl._tk = now; tabEl.animate([{ transform: 'none' }, { transform: 'translateY(-3px)' }, { transform: 'none' }], { duration: 220, easing: 'ease-out' }); }
    }
    kick();
  }

  function refresh() {
    if (disposed) return;
    cancelAnimationFrame(raf); raf = 0;
    if (sNow) sync(sNow);
    if (el.dataset.open === 'true') { measure(); kick(); drawOnce(); }
  }
  document.addEventListener('visibilitychange', () => { if (!document.hidden) { paintCells(); kick(); } }, { signal });
  motion.media.addEventListener('change', refresh, { signal });
  compactMq.addEventListener('change', () => { measure(); drawOnce(); }, { signal });
  // Effects on or off, and a theme change, only touch <html>: follow them so the canvas never shows a stale frame.
  const mo = new MutationObserver(() => refresh());
  mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-motion', 'data-theme', 'style'] });
  function dispose() {
    disposed = true;
    ac.abort(); mo.disconnect(); if (ro) ro.disconnect(); if (io) io.disconnect();
    cancelAnimationFrame(raf); raf = 0;
    clearInterval(tick); tick = 0; clearTimeout(closeT); clearTimeout(paintT);
    bar.remove(); document.documentElement.dataset.live = 'off';
  }
  return { el, sync, delta, dispose, refresh };
}
