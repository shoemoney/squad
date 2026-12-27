// Squad in the browser: sign-in, the page shell (budget, YOLO, theme), the router and the keyboard.
// Rule for the whole page: model and user text goes in with textContent, never innerHTML.
import { store, ui, api, act, connect, keepSession, linksOnEnter, modeWords, withSession, on, emit, go, closeOverlay, isLocal, ApiError } from './core.js';
import { h, $, announce, toast, money, button, setMotionOff, motion, spinner } from './ui.js';
import { icon, brandMark } from './icons.js';
import * as views from './views.js';
import * as seats from './seats.js';
import * as run from './run.js';
import * as debate from './debate.js';
import { fxStart, fxEvent, signatures } from './fx.js';
import { gpuStart, gpuPulse, gpuLevel, gpuBackend, gpuRefresh } from './gpu.js';

const view = document.getElementById('view');
let current = null; // {key, v}
let scheduled = false;
let scrollMemo = null; // {key, y}: where the screen was scrolled to before a reader or hand-off page opened

// ---------------------------------------------------------------- themes

const SLOTS = ['bg', 'surface', 'text', 'dim', 'accent', 'red', 'yellow', 'green', 'blue', 'purple', 'cyan', 'orange'];
const lum = (hex) => {
  const c = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
};
const contrast = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
const mix = (a, b, t) => '#' + [1, 3, 5].map((i) => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t).toString(16).padStart(2, '0')).join('');
/** Pull `fg` toward `toward` until it reads at 4.5:1 on every colour in `bgs` (one colour or a list). */
function readable(fg, bgs, toward) {
  const list = Array.isArray(bgs) ? bgs : [bgs];
  const ok = (c) => list.every((b) => contrast(c, b) >= 4.5);
  let out = fg;
  for (let t = 0.05; !ok(out) && t <= 1.0001; t += 0.05) out = mix(fg, toward, t);
  return out;
}
/** The best of a few candidate colours for text on `bg` (one colour or a list: the weakest contrast counts). */
function bestOn(bg, candidates) {
  const list = Array.isArray(bg) ? bg : [bg];
  const worst = (c) => Math.min(...list.map((b) => contrast(c, b)));
  return candidates.reduce((best, c) => (worst(c) > worst(best) ? c : best));
}
/** Every background text can sit on: the page, cards, and the hover and panel tint (--surface2 in the stylesheet). */
const grounds = (c) => [c.bg, c.surface, mix(c.surface, c.text, 0.12)];

/** --sig-text-0..6: each writer's signature colour, pulled just far enough to read as text on this theme. */
function paintSigText(c) {
  const root = document.documentElement;
  const away = lum(c.bg) > 0.4 ? '#000000' : '#ffffff';
  signatures().forEach((sig, i) => root.style.setProperty('--sig-text-' + i, readable(sig, grounds(c), away)));
}
const TEXT_SLOTS = ['red', 'yellow', 'green', 'blue', 'purple', 'cyan', 'orange'];

function applyTheme(name) {
  const root = document.documentElement;
  const custom = store.themes && store.themes.themes.find((t) => t.name === name);
  for (const s of SLOTS) root.style.removeProperty('--' + s);
  for (const s of ['accent-text', 'dim-text', 'on-accent']) root.style.removeProperty('--' + s);
  if (!custom) {
    root.dataset.theme = name;
    root.style.colorScheme = name === 'squad-light' ? 'light' : 'dark';
    const css = getComputedStyle(root);
    const pick = (v) => css.getPropertyValue('--' + v).trim();
    paintSigText({ bg: pick('bg'), surface: pick('surface'), text: pick('text') });
    return;
  }
  root.dataset.theme = custom.name;
  root.style.colorScheme = custom.light ? 'light' : 'dark';
  const c = Object.fromEntries(SLOTS.map((s, i) => [s, custom.colors[i]]));
  for (const s of SLOTS) root.style.setProperty('--' + s, c[s]);
  const away = custom.light ? '#000000' : '#ffffff';
  const both = grounds(c);
  // Every colour that carries text must read at 4.5:1 on the page and on cards, whatever the theme author picked.
  root.style.setProperty('--text', readable(c.text, both, away));
  root.style.setProperty('--accent-text', readable(c.accent, both, away));
  root.style.setProperty('--dim', readable(c.dim, both, away));
  root.style.setProperty('--dim-text', readable(c.dim, both, away));
  for (const slot of TEXT_SLOTS) root.style.setProperty('--' + slot, readable(c[slot], both, away));
  root.style.setProperty('--on-accent', bestOn([c.accent, mix(c.accent, c.text, 0.12)], [c.bg, '#ffffff', '#000000']));
  paintSigText({ ...c, text: root.style.getPropertyValue('--text') });
}

function themeSelect() {
  const stored = (() => { try { return localStorage.getItem('squad-theme'); } catch { return null; } })();
  const dark = !window.matchMedia('(prefers-color-scheme: light)').matches;
  let name = stored || (dark ? 'squad-dark' : 'squad-light');
  const select = h('select', { id: 'theme', class: 'select', 'aria-label': 'Colour theme' });
  const add = (value, label) => select.appendChild(h('option', { value }, label));
  add('squad-dark', 'Squad dark');
  add('squad-light', 'Squad light');
  const proper = (slug) => { const w = String(slug).replace(/[-_]+/g, ' ').trim(); return (w.charAt(0).toUpperCase() + w.slice(1)).replace(/^Github/, 'GitHub'); };
  for (const t of (store.themes ? store.themes.themes : [])) add(t.name, proper(t.name));
  if (![...select.options].some((o) => o.value === name)) name = 'squad-dark';
  select.value = name;
  applyTheme(name);
  select.addEventListener('change', () => {
    applyTheme(select.value);
    try { localStorage.setItem('squad-theme', select.value); } catch { /* private window: fine */ }
    gpuPulse(0.4);
    emit('theme');
  });
  return select;
}

// ---------------------------------------------------------------- header

function header() {
  const budget = h('div', { class: 'budget', id: 'budget' });
  const yolo = h('div', { class: 'yolo', id: 'yolo-box' });
  const bar = h('header', { class: 'bar' },
    h('a', { class: 'brand', href: '/', 'aria-label': 'Squad, start menu', onclick: (e) => { e.preventDefault(); toMenu(); } },
      h('span', { class: 'mark', 'aria-hidden': 'true' }, brandMark()), h('span', { class: 'brand-name' }, 'Squad')),
    budget, yolo,
    h('div', { class: 'theme-box' }, h('label', { for: 'theme', class: 'sr-only' }, 'Colour theme'), icon('palette'), themeSelect()));
  return bar;
}

function toMenu() {
  const s = store.state;
  if (s && s.screen !== 'menu') {
    act({ type: 'reset' }, { quiet: true }).then(() => go('menu')).catch((e) => toast(e.message, 'error'));
    return;
  }
  go('menu');
}

function paintBudget() {
  const box = $('#budget');
  const s = store.state;
  if (!box || !s || !s.daily) return;
  const cap = s.daily.cap_usd || 0;
  const total = (s.daily.spent_micros || 0) / 1e6;
  const heldMicros = s.daily.held_micros || 0;
  const held = heldMicros / 1e6;
  const settled = Math.max(0, total - held);
  const pctSpent = cap > 0 ? Math.min(100, (settled / cap) * 100) : 0;
  const pctHeld = cap > 0 ? Math.min(100 - pctSpent, (held / cap) * 100) : 0;
  const pctAll = pctSpent + pctHeld;
  const level = pctAll >= 90 ? 'hot' : pctAll >= 70 ? 'warm' : 'ok';
  const capText = `$${cap.toFixed(2)}`;
  const spentText = money(Math.round(settled * 1e6));
  const heldText = money(heldMicros);
  const text = held > 0 ? `${spentText} spent, ${heldText} held, of ${capText} today` : `${spentText} spent of ${capText} today`;
  box.title = text;
  box.replaceChildren(...[
    h('span', { class: 'budget-label', id: 'budget-label' }, 'Spent today'),
    h('span', { class: 'budget-num' }, spentText, h('span', { class: 'budget-of' }, h('span', { class: 'of-word' }, ' of '), capText)),
    // Always present, so the header keeps its height when money is held; hidden from view and from screen readers when nothing is.
    h('span', { class: 'budget-held' + (held > 0 ? '' : ' none'), 'aria-hidden': held > 0 ? null : 'true' }, held > 0 ? `${heldText} held for calls in flight` : '\u00a0'),
    h('span', { class: `meter ${level}`, role: 'meter', 'aria-labelledby': 'budget-label', 'aria-valuemin': '0', 'aria-valuemax': String(cap), 'aria-valuenow': settled.toFixed(2), 'aria-valuetext': text },
      h('span', { class: 'meter-fill', 'data-pct': String(Math.round(pctSpent)) }), h('span', { class: 'meter-held', 'data-pct': String(Math.round(pctHeld)) }))].filter(Boolean));
  box.querySelector('.meter-fill').style.width = pctSpent + '%';
  box.querySelector('.meter-held').style.width = pctHeld + '%';
  gpuLevel(null, pctAll);
}

function paintYolo() {
  const box = $('#yolo-box');
  const s = store.state;
  if (!box || !s) return;
  const y = s.yolo;
  const sw = h('button', {
    type: 'button', class: 'switch', role: 'switch', 'aria-checked': String(y.on), id: 'yolo-switch', 'aria-describedby': 'yolo-help',
    title: 'Y toggles YOLO', 'aria-keyshortcuts': 'Shift+Y', onclick: () => act({ type: 'yolo', on: !y.on }).catch(() => {}),
  }, h('span', { class: 'knob', 'aria-hidden': 'true' }), h('span', { class: 'switch-text' }, h('span', { class: 'yw' }, 'YOLO '), h('b', null, y.on ? 'on' : 'off')));
  const extra = [];
  if (y.run) extra.push((() => { const b = button({ label: 'Pause', icon: 'pause', key: 'x', title: 'Pause YOLO (key x)', onclick: () => act({ type: 'yolo_pause' }).catch(() => {}) }); b.setAttribute('aria-keyshortcuts', 'x'); return b; })());
  else if (y.paused) extra.push(button({ label: 'Resume YOLO', icon: 'play', title: 'Resume YOLO', onclick: () => act({ type: 'yolo_resume' }).catch(() => {}) }));
  box.replaceChildren(sw, ...extra,
    h('span', { id: 'yolo-help', class: 'sr-only' }, 'YOLO approves every price for the run you start next, with no price screen, except when a CLI seat could fall back to OpenRouter: that price always asks. Retries still ask. The daily cap always applies.'));
  box.dataset.on = String(y.on);
  box.dataset.run = String(!!y.run);
}

function paintHeader() { paintBudget(); paintYolo(); }

// ---------------------------------------------------------------- footer and dialogs

function footer() {
  const fx = h('button', { type: 'button', class: 'link', id: 'fx-toggle', onclick: () => { if (motion.media.matches) return; setMotionOff(!motion.forceOff, true); gpuRefresh(); paintFooter(); } });
  const keys = h('button', { type: 'button', class: 'link', onclick: () => showKeys() }, 'Keyboard shortcuts ', h('kbd', null, '?'));
  const bar = h('footer', { class: 'foot' }, h('span', { id: 'foot-info' }), fx, keys);
  return bar;
}
function paintFooter() {
  const info = $('#foot-info');
  if (info) info.textContent = `Squad web${store.info ? ' v' + store.info.version : ''}`;
  const fx = $('#fx-toggle');
  if (fx) {
    // Under the system's reduced-motion setting the switch cannot do anything: say so, and take it out of the tab order.
    const system = motion.media.matches;
    fx.textContent = system ? 'Effects: calm (your system asks for less motion)' : motion.forceOff ? 'Effects: off (turn on)' : 'Effects: on (turn off)';
    fx.setAttribute('aria-disabled', String(system));
    fx.classList.toggle('static', system);
    fx.tabIndex = system ? -1 : 0;
  }
}

const GLOBAL_KEYS = [['?', 'Show this list'], ['Shift+S', 'CLI seats'], ['Y', 'Turn YOLO on or off'], ['Esc', 'Back, or close what is open']];
function showKeys() {
  let d = $('#keys');
  if (!d) {
    d = h('dialog', { id: 'keys', class: 'dialog', 'aria-labelledby': 'keys-title' });
    document.body.appendChild(d);
    d.addEventListener('click', (e) => { if (e.target === d) d.close(); });
  }
  const list = [...GLOBAL_KEYS, ...(current && current.v.keys ? current.v.keys : [])];
  d.replaceChildren(
    h('h2', { id: 'keys-title' }, 'Keyboard shortcuts'),
    h('dl', { class: 'keylist' }, ...list.flatMap(([k, t]) => [h('dt', null, h('kbd', null, k)), h('dd', null, t)])),
    h('p', { class: 'help' }, 'Background: ' + gpuBackend() + '.'),
    h('div', { class: 'row end' }, button({ label: 'Close', kind: 'primary', onclick: () => d.close() })));
  d.showModal();
}

// ---------------------------------------------------------------- router

function routeFor(s) {
  if (s.seats_config) return { key: 'seats:' + (s.seats_revision || 0) + ':' + JSON.stringify(s.seats_config), mod: seats, name: 'seats' };
  if (ui.reader) return { key: 'reader:' + ui.reader.path, mod: run, name: 'reader' };
  if (ui.handoff) return { key: 'handoff:' + ui.handoff.path, mod: run, name: 'handoff' };
  if (s.screen === 'run') return { key: 'run', mod: run, name: 'run' };
  if (s.screen === 'debate') return { key: 'debate', mod: debate, name: 'debate' };
  let name = ui.view;
  if (s.screen === 'idea') {
    name = { plan: 'plan', feature: 'feature', review: 'repo', design: 'design' }[s.mode] || 'plan';
    if (s.mode === 'feature' && !ui.repoScan) name = 'repo';
  }
  if (!views.has(name)) name = 'menu';
  return { key: 'v:' + name, mod: views, name };
}

/** The tab title says where you are: "Squad · Price", "Squad · Blow it up". */
function pageTitle(s, route) {
  let part = '';
  if (route.name === 'run') {
    const b = s.blow.rule.status;
    const live = (st) => ['pricing', 'running', 'repairing'].includes(st.status);
    part = s.quote ? 'Price' : s.fit ? 'Fit check' : s.pricing ? 'Getting the price'
      : b === 'done' ? 'Plan ready' : (live(s.blow.rule) || s.members.some((m) => live(m.attack))) ? 'Blow it up'
        : s.ask?.status === 'waiting' && !['running', 'repairing', 'done'].includes(s.combine.status) ? 'Your answers' : live(s.combine) || s.ask?.status === 'running' ? 'Combining' : s.combine.status === 'done' ? modeWords('Ultimate PRD ready') : 'Writers';
  } else if (route.name === 'debate') {
    part = s.quote ? 'Price' : s.debate.status === 'pricing' ? 'Getting the price' : s.debate.status === 'finished' || s.debate.status === 'stopped' ? 'Verdict' : 'Debate';
  } else if (route.name === 'reader') part = 'Reading';
  else if (route.name === 'handoff') part = 'Hand-off';
  else {
    const label = { menu: '', plan: 'Plan my idea', repo: 'Repository', feature: 'Describe the feature', design: 'Design review', saved: 'Saved', quick: 'Debate', dsetup: 'Custom debate' }[route.name];
    part = label || '';
  }
  return part ? `Squad · ${part}` : 'Squad';
}

function render() {
  scheduled = false;
  const s = store.state;
  if (!s) return;
  const route = routeFor(s);
  if (!current || current.key !== route.key) {
    const overlay = route.name === 'reader' || route.name === 'handoff';
    // Reading a document or the hand-off page is a detour: remember where the run screen was scrolled to.
    if (current && overlay && !/^(reader|handoff):/.test(current.key)) scrollMemo = { key: current.key, y: window.scrollY };
    else if (!overlay && scrollMemo && scrollMemo.key !== route.key) scrollMemo = null;
    if (current && current.v.dispose) current.v.dispose();
    const v = route.mod.mount(route.name);
    current = { key: route.key, v };
    view.replaceChildren(v.el);
    const heading = v.el.querySelector('h1, h2');
    if (heading) { heading.setAttribute('tabindex', '-1'); announce(heading.textContent); }
    window.scrollTo({ top: 0 });
    if (v.focus) v.focus(); else if (heading) heading.focus({ preventScroll: true });
  }
  if (current.v.update) current.v.update(s);
  if (scrollMemo && scrollMemo.key === current.key) { window.scrollTo({ top: scrollMemo.y }); scrollMemo = null; }
  paintHeader();
  document.title = pageTitle(s, route);
  const conn = $('#conn');
  if (conn) {
    conn.hidden = store.connected || !(store.wasConnected || store.restarted);
    const want = store.restarted ? 'restarted' : 'lost';
    if (conn.dataset.kind !== want) {
      conn.dataset.kind = want;
      conn.replaceChildren(...(store.restarted
        ? signedOut()
        : [spinner('Lost the connection. Reconnecting. Nothing is lost: Squad keeps running.')]));
    }
  }
}
/** The session is gone for good: it ended, or Squad restarted. */
function signedOut() {
  const what = 'You are signed out: your session ended or Squad restarted.';
  if (isLocal()) return [h('span', null, `${what} ${newLink(store.newLinks)}`)];
  return [h('span', null, `${what} Sign in again, or close this tab.`),
    button({ label: 'Sign in again (recommended)', kind: 'primary', onclick: () => location.reload() })];
}
function schedule() { if (!scheduled) { scheduled = true; requestAnimationFrame(render); } }

on((kind, data) => {
  if (kind === 'event') {
    const name = data.name;
    if (name === 'delta') { if (current && current.v.delta) current.v.delta(data.data); fxEvent(name, data.data); gpuLevel(data.data); return; }
    fxEvent(name, data.data);
    if (name === 'milestone' || name === 'finale') gpuPulse(1);
    if (['stage', 'quote', 'fit', 'pack'].includes(name)) gpuPulse(0.35);
    if (current && current.v.event) current.v.event(name, data.data);
    schedule();
  } else if (kind === 'nav') {
    schedule();
  } else if (kind === 'daily') {
    paintBudget();
  } else if (kind === 'conn') {
    schedule();
  }
});

// ---------------------------------------------------------------- keyboard

document.addEventListener('keydown', (e) => {
  if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.altKey) return;
  const t = e.target;
  const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
  if (document.querySelector('dialog[open]')) { return; }
  if (e.key === 'Escape') {
    if (typing && t.blur && !(current && current.v.escapeInInput)) { t.blur(); return; }
    if (current && current.v.back && current.v.back()) { e.preventDefault(); return; }
    if (ui.reader || ui.handoff) { e.preventDefault(); closeOverlay(); return; }
    return;
  }
  if (typing) return;
  if (e.key === 'S') {
    e.preventDefault();
    if (store.state.seats_config) {
      toast('CLI seats is already open. Continue this draft (recommended), or Back / Esc without saving.');
      return;
    }
    act({ type: 'seats_configure', command: { action: 'open' } }, { quiet: true })
      .catch((e) => toast(e.message, 'error'));
    return;
  }
  if (current && current.v.onKey && current.v.onKey(e)) { e.preventDefault(); return; }
  if (e.key === '?') { e.preventDefault(); showKeys(); }
  else if (e.key === 'Y' && store.state) { e.preventDefault(); act({ type: 'yolo', on: !store.state.yolo.on }).catch(() => {}); }
});

// ---------------------------------------------------------------- boot

/** Null when the token is refused; else whether the new session was stored, so a reload keeps it. */
async function signIn(token) {
  const res = await fetch('/api/session', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ token }) });
  if (!res.ok) return null;
  return { stored: keepSession((await res.json()).session) };
}

function message(text, heading = 'Squad') {
  view.replaceChildren(h('section', { class: 'card narrow' }, h('h1', null, heading), h('p', { class: 'lead' }, text)));
}

function loginForm() {
  const input = h('input', { id: 'token', class: 'input', type: 'password', autocomplete: 'current-password', required: true, minlength: '32' });
  const err = h('p', { class: 'error', role: 'alert', id: 'login-error' });
  const form = h('form', { class: 'card narrow', onsubmit: async (e) => {
    e.preventDefault();
    err.textContent = '';
    let signed;
    try { signed = await signIn(input.value); }
    catch { err.textContent = 'Cannot reach Squad. Check that it is still running, then press Sign in again (recommended). Or close this tab.'; return; }
    if (!signed) { err.textContent = 'That token is not valid. Check it and try again.'; return; }
    input.value = '';
    // Reload rather than start() in place: after a restart or upgrade this tab may hold old scripts. The reload
    // cannot loop: it only runs from a submitted form, and a failing state call after it just shows this form.
    // With storage blocked a reload would forget the session, so go on in place.
    if (signed.stored) location.replace(location.pathname + location.search);
    else await start();
  } },
  h('h1', null, 'Sign in to Squad'),
  h('p', { class: 'lead' }, 'This Squad asks for its access token. It is the token you set with ', h('code', null, '--web-token-file'), ' or ', h('code', null, 'SQUAD_WEB_TOKEN'), ' when you started it.'),
  h('div', { class: 'field' }, h('label', { class: 'label', for: 'token' }, 'Access token'), input, err),
  h('div', { class: 'row' }, button({ label: 'Sign in', kind: 'primary', icon: 'check' })),
  h('p', { class: 'help' }, 'Not you, or no token? Close this tab to cancel. Nothing is stored.'));
  form.querySelector('button').type = 'submit';
  view.replaceChildren(form);
  document.title = 'Squad · Sign in';
  input.focus();
}

/** Enter is only offered when Squad says it is watching for it. */
const newLink = (onEnter) => (onEnter
  ? 'Press Enter in the terminal that runs Squad for a new link (recommended); if Squad is in the background, run fg there first. Or close this tab.'
  : 'Restart Squad for a new link (recommended). Or close this tab.');

/** Only `-w all` has a token to type; a local page can only be opened from a new link. */
async function signInScreen() {
  const res = await fetch('/api/session');
  const { mode, links_on_enter } = await res.json();
  if (mode === 'local') message(newLink(links_on_enter), 'You are not signed in');
  else loginForm();
}

/** No reload here: with storage blocked it would forget the session, and ask for the token again. */
function startFailed() {
  message('Check that Squad is still running, then press Try again (recommended): you do not need to sign in again for this. Or close this tab.', 'Squad did not load');
  view.firstChild.append(h('div', { class: 'row' }, button({ label: 'Try again', kind: 'primary', onclick: () => start() })));
}

async function start() {
  try {
    const stateRes = await fetch('/api/state', { headers: withSession() });
    if (stateRes.status === 401) { await signInScreen(); return; }
    if (!stateRes.ok) { startFailed(); return; }
    store.state = await stateRes.json();
  } catch { startFailed(); return; }
  try { store.info = await api('/api/info'); } catch { store.info = { local: false, version: '', base: '', repo_start: '' }; }
  try { store.themes = await api('/api/themes'); } catch { store.themes = null; }
  document.getElementById('shell').replaceChildren(header(), h('div', { id: 'conn', class: 'conn', role: 'status', hidden: true }, spinner('Lost the connection. Reconnecting. Nothing is lost: Squad keeps running.')), view, footer());
  // The shell was rebuilt around #view; keep the layers in place.
  paintFooter();
  setMotionOff(motion.forceOff);
  motion.media.addEventListener('change', () => { setMotionOff(motion.forceOff); paintFooter(); });
  fxStart(document.getElementById('fx-layer'));
  gpuStart(document.getElementById('gpu'), () => { paintFooter(); });
  connect();
  paintHeader();
  const initial = history.state && history.state.view;
  if (initial) ui.view = initial;
  history.replaceState({ view: ui.view }, '');
  schedule();
}

async function boot() {
  const match = location.hash.match(/token=([^&]+)/);
  if (match) {
    history.replaceState(null, '', location.pathname + location.search);
    if (!(await signIn(decodeURIComponent(match[1])))) {
      message(`This link has expired or was already used. ${newLink(await linksOnEnter())}`, 'Link not valid');
      return;
    }
  }
  await start();
}

// A new link pasted into this tab only changes the fragment: load it, so it signs in.
window.addEventListener('hashchange', () => { if (location.hash.includes('token=')) location.reload(); });

boot().catch((e) => message(e instanceof ApiError ? e.message : 'Squad could not start the page: ' + e.message));
