// Effects: milestone banners and title cards, sparks, and the Blow it up battle drawn from real events.
// Every effect is tied to something that happened (a writer landed, an attacker finished, the leader ruled).
// With prefers-reduced-motion (or Effects off) nothing moves: the same facts show as static text and marks.
import { store, ui } from './core.js';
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
    this.holeAt = 0;
    this.holeRects = [];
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
      if (now - this.holeAt > 60 || !this.holeRects.length) { this.holeRects = this.holes(); this.holeAt = now; }
      for (const r of this.holeRects) ctx.clearRect(r.x, r.y, r.w, r.h);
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
function textHoles() {
  const shell = document.getElementById('shell');
  if (!shell) return [];
  const out = [];
  const vh = window.innerHeight;
  const push = (r, pad) => { if (r.width > 1 && r.height > 1 && r.bottom > 0 && r.top < vh) out.push({ x: r.left - pad, y: r.top - pad, w: r.width + pad * 2, h: r.height + pad * 2 }); };
  const solid = '.tabpanel, .card, .next, .opts, .fold, input, textarea, select, .combo-list, .banner, .titlecard, .stream, .doc, .reader';
  const walker = document.createTreeWalker(shell, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
    acceptNode(n) {
      if (n.nodeType === 1) {
        if (n.hidden || n.classList.contains('sr-only')) return NodeFilter.FILTER_REJECT;
        if (n.matches(solid)) { push(n.getBoundingClientRect(), 4); return NodeFilter.FILTER_REJECT; }
        return NodeFilter.FILTER_SKIP;
      }
      return n.nodeValue.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT;
    },
  });
  const range = document.createRange();
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    range.selectNodeContents(n);
    for (const r of range.getClientRects()) push(r, 5);
  }
  return out;
}

export function fxStart(canvas) {
  layer = new Sparks(canvas);
  layer.holes = textHoles;
  const fit = () => layer.size(window.innerWidth, window.innerHeight);
  fit();
  window.addEventListener('resize', fit);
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

// "Blow it up started" waits for the approval: the price screen is not a start.
let heldBlow = null;
const priceOpen = () => !!(store.state && (store.state.quote || store.state.pricing || store.state.blow.rule.status === 'pricing'));

export function fxEvent(name, data) {
  if (heldBlow && (name === 'approved' || (name === 'stage' && /^attack:/.test(data.target) && data.stage.status === 'running'))) {
    const held = heldBlow; heldBlow = null;
    showBanner(window.innerWidth < 600 ? held.short || held.banner : held.banner, held.ms || 1500, held.title);
  } else if (heldBlow && name === 'failed') heldBlow = null;
  if (name === 'milestone' && data.name === 'BlowStart' && priceOpen()) { heldBlow = data; return; }
  if (name === 'milestone') {
    const narrow = window.innerWidth < 600;
    const text = narrow ? data.short || data.banner : data.banner;
    if (text) showBanner(text, data.ms || 1800, data.title);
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
      h('h4', { id: 'target-title' }, icon('target'), 'The Ultimate PRD'),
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
    if (first && s.from_disk && s.blow.rule.status === 'done' && s.members.every((m) => m.attack.status === 'idle')) {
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
            if (!started) { started = true; log('Blow it up begins. The attackers go after the Ultimate PRD.', 'info'); }
            log(fill(AIM[pick(m.nick, events[i], AIM.length)], n, 0), 'aim');
            lane[i].node.classList.add('spot');
            if (ui.camera && !motion.reduced && el.isConnected) lane[i].node.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
          }
          if (a.status === 'done') strike(i, countHits(a.text), m);
          if (a.status === 'failed') { log(`${n} is out of the fight: ${a.reason || 'it failed'}`, 'bad'); lane[i].node.classList.remove('spot'); }
        } else if (a.status === 'done') {
          hitsBy[i] = countHits(a.text); lane[i].node.classList.add('struck');
          events[i] += 1;
          log(`${n} landed ${hitsPhrase(hitsBy[i])}.`, hitsBy[i] ? 'hit' : 'dim');
        }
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
// which calls are open (stage status), when each opened (the page's clock), and every streamed chunk (the delta
// events). A cell per worker shows a trace of its real throughput; a silent call shows a flat line with a scanner
// because the call IS open; a chunk spikes the trace; a landing flashes the cell. Canvas 2D, so iOS Safari without
// WebGPU gets it too. Reduced motion or Effects off: no movement; the counters and the state colours still change.
const WINDOW_S = 24; // the trace shows the last 24 seconds
const isLiveSt = (st) => !!st && ['pricing', 'running', 'repairing'].includes(st.status);
const shortN = (n) => (n >= 1000 ? `${(n / 1000).toFixed(n >= 10000 ? 0 : 1)}k` : String(n));
const clock = (ms) => { const s = Math.max(0, Math.floor(ms / 1000)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };

/** The workers worth showing right now, by phase: attackers (and the leader's ruling), else the combine, else the writers. */
function phaseWorkers(s) {
  const ms = s.members;
  const ruling = isLiveSt(s.blow.rule);
  const attacking = ms.some((m) => isLiveSt(m.attack));
  const out = [];
  if (attacking || ruling) {
    ms.forEach((m, i) => { if (m.attack.status !== 'idle') out.push({ target: `attack:${i}`, st: m.attack, nick: display(m.nick), color: signature(i), text: sigText(i), verb: 'attacking', tab: ms.length + 1 }); });
    if (ruling) out.push({ target: 'blow', st: s.blow.rule, nick: 'Leader', color: cssVar('--yellow', '#f2c45a'), text: 'var(--yellow)', verb: 'ruling', tab: ms.length + 1 });
  } else if (isLiveSt(s.combine)) {
    out.push({ target: 'combine', st: s.combine, nick: 'Leader', color: cssVar('--accent', '#4A9EF5'), text: 'var(--accent-text)', verb: 'combining', tab: ms.length, wide: true });
  } else if (ms.some((m) => isLiveSt(m.writer))) {
    ms.forEach((m, i) => out.push({ target: `member:${i}`, st: m.writer, nick: display(m.nick), color: signature(i), text: sigText(i), verb: 'drafting', tab: i }));
  }
  return out;
}

export function createRail(onPick) {
  const canvas = h('canvas', { class: 'rail-fx', 'aria-hidden': 'true' });
  const grid = h('ul', { class: 'rail-grid', 'aria-label': 'Who is working right now' });
  const bar = h('div', { class: 'squadbar', 'aria-hidden': 'true', hidden: true });
  const inner = h('div', { class: 'rail-in' }, canvas, grid);
  const el = h('div', { class: 'rail', 'data-open': 'false' }, inner);
  document.body.append(bar);
  const ctx = canvas.getContext('2d');
  const W = new Map(); // target -> {cell, meta, since, approx, chars, ev:[{t,n}], flash, last, done, color, wide, ...}
  let list = [];
  let key = '';
  let openUntil = 0;
  let raf = 0;
  let tick = 0;
  let dpr = 1;
  let cw = 0; let ch = 0;
  let rects = [];
  let parts = []; // packets flowing from the finished drafts into the leader
  let first = true;
  let sNow = null;

  const anyLive = () => list.some((w) => w.live);
  const wantLoop = () => !document.hidden && !motion.reduced && el.dataset.open === 'true';

  function measure() {
    const r = inner.getBoundingClientRect();
    dpr = Math.min(2, window.devicePixelRatio || 1);
    cw = r.width; ch = r.height;
    canvas.width = Math.max(1, Math.floor(cw * dpr)); canvas.height = Math.max(1, Math.floor(ch * dpr));
    rects = list.map((w) => { const c = w.cell.getBoundingClientRect(); return { x: c.left - r.left, y: c.top - r.top, w: c.width, h: c.height }; });
  }
  if (typeof ResizeObserver !== 'undefined') new ResizeObserver(() => { measure(); drawOnce(); }).observe(inner);

  function build(ws) {
    const nextKey = ws.map((w) => w.target).join('|');
    for (const w of ws) {
      let rec = W.get(w.target);
      if (!rec) { rec = { target: w.target, ev: [], flash: 0, done: null, chars: 0, since: 0, live: false, approx: false }; W.set(w.target, rec); }
      Object.assign(rec, { color: w.color, textColor: w.text, nick: w.nick, verb: w.verb, tab: w.tab, wide: !!w.wide });
    }
    list = ws.map((w) => W.get(w.target));
    if (nextKey === key) return false;
    key = nextKey;
    grid.replaceChildren();
    grid.dataset.n = String(ws.length);
    for (const rec of list) {
      rec.meta = h('span', { class: 'rail-meta' });
      rec.name = h('strong', { class: 'rail-nick' }, rec.nick);
      rec.cell = h('button', { type: 'button', class: 'rail-cell' + (rec.wide ? ' wide' : ''), style: `--sig:${rec.color}; --sig-text:${rec.textColor}`, onclick: () => onPick && onPick(rec.tab) },
        h('span', { class: 'rail-top' }, h('span', { class: 'rail-dot', 'aria-hidden': 'true' }), rec.name), rec.meta);
      grid.appendChild(h('li', { class: rec.wide ? 'wide' : '' }, rec.cell));
    }
    return true;
  }

  function paintCells() {
    const now = Date.now();
    for (const rec of list) {
      const st = rec.st;
      if (!st || !rec.cell) continue;
      let line; let state;
      if (rec.live) {
        const ms = now - rec.since;
        line = `${rec.approx ? '≥' : ''}${clock(ms)}${rec.chars ? ' · ' + shortN(rec.chars) : ''}`;
        state = rec.chars ? 'writing' : 'thinking';
      } else if (st.status === 'done') { line = `done ${rec.done != null ? clock(rec.done) : ''}`.trim(); state = 'landed'; }
      else if (st.status === 'failed') { line = 'failed'; state = 'failed'; }
      else { line = 'waiting'; state = 'waiting'; }
      if (rec.meta.textContent !== line) rec.meta.textContent = line;
      rec.cell.dataset.st = state;
      const label = `${rec.nick}: ${state}${rec.live ? ', ' + clock(now - rec.since) : ''}. Open its tab.`;
      if (rec.cell.getAttribute('aria-label') !== label) rec.cell.setAttribute('aria-label', label);
    }
    // the same clock on every "waiting" line in the panels
    for (const node of document.querySelectorAll('[data-clock]')) {
      const rec = W.get(node.dataset.clock);
      const t = rec && rec.live ? `${rec.approx ? '≥' : ''}${clock(now - rec.since)}` : '';
      if (node.textContent !== t) node.textContent = t;
    }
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
      const st = rec.live ? 'live' : rec.st && rec.st.status === 'done' ? 'done' : rec.st && rec.st.status === 'failed' ? 'failed' : 'idle';
      if (seg.dataset.st !== st) seg.dataset.st = st;
    });
  }

  // ---- canvas drawing
  function prune(rec, now) { while (rec.ev.length && now - rec.ev[0].t > WINDOW_S * 1000) rec.ev.shift(); }
  function draw(now, tSec) {
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, cw, ch);
    const reduced = motion.reduced;
    const maxChars = Math.max(1, ...list.map((r) => r.chars));
    list.forEach((rec, i) => {
      const r = rects[i];
      if (!r || !r.w) return;
      const bandH = 18; const base = r.y + r.h - 7; const x0 = r.x + 8; const w = r.w - 16;
      ctx.save();
      ctx.beginPath(); ctx.rect(r.x + 1, r.y + 1, r.w - 2, r.h - 2); ctx.clip();
      // landing flash: the cell washes in its colour and fades
      if (rec.flash > 0.01) { ctx.globalAlpha = rec.flash * 0.35; ctx.fillStyle = rec.color; ctx.fillRect(r.x, r.y, r.w, r.h); rec.flash *= 0.93; }
      ctx.lineCap = 'round'; ctx.lineJoin = 'round';
      ctx.strokeStyle = rec.color;
      if (reduced) {
        // No movement: a bar of how much has arrived, relative to the busiest worker. State shows in colour and text.
        ctx.globalAlpha = 0.28; ctx.lineWidth = 4; ctx.beginPath(); ctx.moveTo(x0, base); ctx.lineTo(x0 + w, base); ctx.stroke();
        ctx.globalAlpha = rec.live || (rec.st && rec.st.status === 'done') ? 1 : 0.3;
        ctx.beginPath(); ctx.moveTo(x0, base); ctx.lineTo(x0 + w * Math.min(1, rec.chars / maxChars), base); ctx.stroke();
      } else if (rec.live || rec.flash > 0.01 || (rec.st && rec.st.status === 'done')) {
        prune(rec, now);
        // bucket real chunks into 0.4 s columns, newest at the right edge
        const cols = Math.max(8, Math.floor(w / 3)); const colMs = (WINDOW_S * 1000) / cols;
        const bins = new Float32Array(cols);
        for (const e of rec.ev) { const k = cols - 1 - Math.floor((now - e.t) / colMs); if (k >= 0 && k < cols) bins[k] += e.n; }
        ctx.globalAlpha = rec.live ? 0.95 : 0.45; ctx.lineWidth = 2;
        ctx.beginPath();
        for (let k = 0; k < cols; k++) {
          const amp = Math.min(1, Math.sqrt(bins[k] / 90));
          const x = x0 + (k / (cols - 1)) * w;
          const y = base - amp * bandH;
          if (k === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
        }
        ctx.stroke();
        if (rec.live) {
          // The call is open: a scanner travels the baseline (silence is not stillness), faster after a chunk.
          const quiet = !rec.ev.length || now - rec.ev[rec.ev.length - 1].t > 1500;
          const sx = x0 + ((tSec * (quiet ? 0.5 : 1.1) + i * 0.17) % 1) * w;
          const g = ctx.createLinearGradient(sx - 26, 0, sx + 6, 0);
          g.addColorStop(0, 'transparent'); g.addColorStop(1, rec.color);
          ctx.globalAlpha = quiet ? 0.7 : 1; ctx.fillStyle = g; ctx.fillRect(sx - 26, base - 1.5, 32, 3);
          ctx.globalAlpha = 1; ctx.beginPath(); ctx.arc(sx + 5, base, 3.2, 0, 6.3); ctx.fillStyle = rec.color; ctx.fill();
        }
      }
      if (rec.sp && rec.sp.length) {
        ctx.fillStyle = rec.color;
        for (const p of rec.sp) { p.t += 1 / 60; p.vy += 90 / 60; p.y = (p.y === undefined ? base : p.y) + p.vy / 60; p.x2 = (p.x2 === undefined ? r.x + p.x * r.w : p.x2) + p.vx / 60; ctx.globalAlpha = Math.max(0, 1 - p.t / p.life); if (p.y >= r.y + r.h - 24) ctx.fillRect(p.x2 - 1.5, p.y, 3, 3); }
        rec.sp = rec.sp.filter((p) => p.t < p.life);
      }
      ctx.restore();
    });
    // the combine: finished drafts sit at the left of the wide cell's bottom band and feed the leader node at its right,
    // one packet per real chunk. It all stays in the band under the text, so nothing crosses a word.
    const lead = list.find((r) => r.wide);
    if (lead && !reduced) {
      const r = rects[list.indexOf(lead)];
      const drafts = sNow ? sNow.members.map((m, i) => ({ i, ok: m.writer.status === 'done' })).filter((d) => d.ok) : [];
      const base = r.y + r.h - 9; const x0 = r.x + 10; const lx = r.x + r.w - 16;
      ctx.save();
      ctx.beginPath(); ctx.rect(r.x + 1, r.y + r.h - 26, r.w - 2, 25); ctx.clip();
      if (lead.live) { ctx.strokeStyle = lead.color; ctx.globalAlpha = 0.4; ctx.lineWidth = 2; ctx.setLineDash([6, 8]); ctx.lineDashOffset = -tSec * 28; ctx.beginPath(); ctx.moveTo(x0 + drafts.length * 14, base); ctx.lineTo(lx - 12, base); ctx.stroke(); ctx.setLineDash([]); }
      drafts.forEach((d, k) => { ctx.globalAlpha = 1; ctx.fillStyle = signature(d.i); ctx.fillRect(x0 + k * 14, base - 5, 10, 10); lead._xs = lead._xs || []; lead._xs[d.i] = x0 + k * 14 + 5; });
      ctx.globalAlpha = 1; ctx.fillStyle = lead.color; ctx.beginPath(); ctx.arc(lx, base, 7 + (lead.live ? Math.sin(tSec * 4) * 1.2 : 0), 0, 6.3); ctx.fill();
      for (const p of parts) {
        p.k += 1 / 60 / p.dur;
        const e = p.k * p.k * (3 - 2 * p.k);
        ctx.globalAlpha = Math.max(0, 1 - p.k * 0.5); ctx.fillStyle = p.color; ctx.fillRect(p.x0 + (lx - p.x0) * e - 3, base - 3, 6, 6);
      }
      parts = parts.filter((p) => p.k < 1);
      ctx.restore();
    }
    ctx.globalAlpha = 1;
  }
  function drawOnce() { if (cw) draw(Date.now(), performance.now() / 1000); }
  function loop() {
    raf = 0;
    if (!wantLoop()) return;
    draw(Date.now(), performance.now() / 1000);
    raf = requestAnimationFrame(loop);
  }
  function kick() { if (!raf && wantLoop()) raf = requestAnimationFrame(loop); }

  function sync(s) {
    sNow = s;
    const ws = phaseWorkers(s);
    const now = Date.now();
    const rebuilt = build(ws);
    for (const rec of list) {
      const w = ws.find((x) => x.target === rec.target);
      const was = rec.live;
      rec.st = w.st;
      rec.live = isLiveSt(w.st) && w.st.status !== 'pricing';
      rec.chars = ((w.st.text || '').length) + ((w.st.think || '').length);
      if (rec.live && !was) { rec.since = now; rec.ev = []; rec.done = null; rec.approx = first && rec.chars > 0; } // opened mid-stream: the clock only knows since now
      if (!rec.live && was) {
        rec.done = now - rec.since;
        if (w.st.status === 'done') { rec.flash = 1; landSparks(rec); }
      }
    }
    first = false;
    if (anyLive()) openUntil = now + 3500;
    const open = list.length > 0 && (anyLive() || now < openUntil);
    el.dataset.open = open ? 'true' : 'false';
    grid.inert = !open;
    if (open) { if (rebuilt || !cw) { requestAnimationFrame(() => { measure(); kick(); drawOnce(); }); } else { measure(); kick(); } }
    clearTimeout(sync.closeT);
    if (list.length && !anyLive() && open) sync.closeT = setTimeout(() => sync(sNow), 3600);
    paintCells(); paintBar();
    if (open && !tick) tick = setInterval(() => { if (!document.hidden) { paintCells(); if (motion.reduced) drawOnce(); } }, 1000);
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

  /** One streamed chunk arrived for `target`: spike its trace; for the combine, send packets from the drafts into the leader. */
  function delta(d) {
    if (!d || !d.text) return;
    const rec = W.get(d.target);
    if (!rec) return;
    const now = Date.now();
    rec.ev.push({ t: now, n: d.text.length });
    if (rec.ev.length > 600) rec.ev.splice(0, 200);
    rec.flash = Math.max(rec.flash, 0.12);
    if (rec.wide && !motion.reduced && rects.length) {
      const idx = list.indexOf(rec); const r = rects[idx];
      const ok = sNow ? sNow.members.map((m, i) => (m.writer.status === 'done' ? i : -1)).filter((i) => i >= 0) : [];
      const k = Math.min(4, 1 + Math.floor(d.text.length / 40));
      for (let j = 0; j < k && ok.length && parts.length < 60; j++) { const i = ok[Math.floor(Math.random() * ok.length)]; parts.push({ x0: (rec._xs && rec._xs[i]) || r.x + 16, color: signature(i), k: 0, dur: 0.45 + Math.random() * 0.25 }); }
    }
    // a chunk also ticks the tab it belongs to
    if (!motion.reduced) {
      const tabEl = document.getElementById(`tab-${rec.tab}`);
      if (tabEl && (!tabEl._tk || now - tabEl._tk > 450)) { tabEl._tk = now; tabEl.animate([{ transform: 'none' }, { transform: 'translateY(-3px)' }, { transform: 'none' }], { duration: 220, easing: 'ease-out' }); }
    }
    kick();
  }

  document.addEventListener('visibilitychange', () => { if (!document.hidden) { paintCells(); kick(); } });
  motion.media.addEventListener('change', () => { cancelAnimationFrame(raf); raf = 0; sNow && sync(sNow); kick(); });
  function refresh() { cancelAnimationFrame(raf); raf = 0; if (el.dataset.open === 'true') { measure(); kick(); drawOnce(); } }
  function dispose() { cancelAnimationFrame(raf); raf = 0; clearInterval(tick); clearTimeout(sync.closeT); bar.remove(); document.documentElement.dataset.live = 'off'; }
  return { el, sync, delta, dispose, refresh };
}
