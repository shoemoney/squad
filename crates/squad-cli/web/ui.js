// Small DOM helpers. Rule for the whole page: text goes in with textContent, never innerHTML.
// The one exception is `setServerHtml`, for the Markdown the server rendered itself (`/api/doc`).
import { icon } from './icons.js';

/** h('div', {class: 'x', onclick: fn, 'aria-label': 'y'}, 'text', child) */
export function h(tag, props, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k === 'class') el.className = v;
    else if (k === 'text') el.textContent = v;
    else if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2), v);
    else if (k === 'style') {
      // CSSOM only: the page's CSP forbids style attributes.
      for (const decl of String(v).split(';')) {
        const i = decl.indexOf(':');
        if (i > 0) el.style.setProperty(decl.slice(0, i).trim(), decl.slice(i + 1).trim());
      }
    }
    else if (k === 'value') el.value = v;
    else if (k === 'checked') el.checked = !!v;
    else if (k === 'disabled') el.disabled = !!v;
    else el.setAttribute(k, v === true ? '' : String(v));
  }
  add(el, kids);
  return el;
}
function add(el, kids) {
  for (const k of kids.flat(Infinity)) {
    if (k === null || k === undefined || k === false) continue;
    el.appendChild(k instanceof Node ? k : document.createTextNode(String(k)));
  }
}
export const $ = (sel, root = document) => root.querySelector(sel);
export const $$ = (sel, root = document) => [...root.querySelectorAll(sel)];

/** Show Markdown the server rendered and escaped (`/api/doc`). Never call this with anything else. */
export function setServerHtml(el, html) {
  el.innerHTML = html; // eslint-disable-line no-unsanitized/property -- server-made, raw HTML already escaped
}

export function money(micros) {
  if (!micros) return '$0.00';
  const usd = micros / 1e6;
  return usd < 0.01 ? '$' + usd.toFixed(4) : '$' + usd.toFixed(2);
}

export function chars(n) {
  return n >= 1000 ? `${Math.floor(n / 1000)}.${Math.floor((n % 1000) / 100)}k chars` : `${n} chars`;
}

export function when(seconds) {
  const d = new Date(seconds * 1000);
  const pad = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

const ACRONYMS = /^(gpt|glm|llm|ai)(?![a-z])/i;
/** A writer's nickname as a name: "kimi" is "Kimi", "gpt" is "GPT". */
export const display = (nick) => {
  if (!nick) return 'Someone';
  const m = ACRONYMS.exec(nick);
  return m ? m[0].toUpperCase() + nick.slice(m[0].length) : nick[0].toUpperCase() + nick.slice(1);
};

/** Path of a saved file relative to the data folder, which is what /api/doc wants. */
export function relPath(path) {
  const m = /(squad-(?:prds|debates)\/.*)$/.exec(path || '');
  return m ? m[1] : null;
}

// ---- announcements and toasts ----
let live;
export function announce(text) {
  live = live || document.getElementById('announce');
  if (!live) return;
  live.textContent = '';
  setTimeout(() => { live.textContent = text; }, 30);
}
export function toast(text, kind = 'info') {
  const host = document.getElementById('toasts');
  if (!host) return;
  const t = h('div', { class: `toast ${kind}`, role: kind === 'error' ? 'alert' : 'status' }, text);
  host.appendChild(t);
  setTimeout(() => t.remove(), kind === 'error' ? 9000 : 4500);
}

export async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // The clipboard API needs a secure context; fall back to a hidden selection.
    const area = h('textarea', { class: 'sr-only', 'aria-hidden': 'true', readonly: true }, '');
    area.value = text;
    document.body.appendChild(area);
    area.select();
    let ok = false;
    try { ok = document.execCommand('copy'); } catch { ok = false; }
    area.remove();
    return ok;
  }
}

/**
 * A labelled list of choices: one is preselected (and its label says "(recommended)"), the number
 * keys 1-9 and the arrow keys work, Enter takes the focused one. Items: {label, hint, icon, act, danger, disabled}.
 */
export function optionList({ items, label, selected = Math.max(0, items.findIndex(item => item.label.includes('(recommended)'))), onKey = true }) {
  const root = h('ol', { class: 'opts', role: 'list', 'aria-label': label || 'Choices' });
  const buttons = [];
  items.forEach((item, i) => {
    const b = h('button', {
      type: 'button', class: 'opt' + (item.danger ? ' danger' : ''), 'data-i': i,
      'data-selected': i === selected ? 'true' : 'false', disabled: item.disabled,
      onclick: () => item.act && item.act(),
    },
      h('span', { class: 'opt-num', 'aria-hidden': 'true' }, String(i + 1)),
      item.icon ? icon(item.icon) : null,
      h('span', { class: 'opt-body' },
        h('span', { class: 'opt-label' }, item.label),
        item.hint ? h('span', { class: 'opt-hint' }, item.hint) : null));
    buttons.push(b);
    root.appendChild(h('li', null, b));
  });
  root.addEventListener('keydown', (e) => {
    if (!onKey || e.altKey || e.ctrlKey || e.metaKey) return;
    const at = buttons.indexOf(document.activeElement);
    if (e.key === 'ArrowDown' || e.key === 'j') { e.preventDefault(); buttons[(at + 1) % buttons.length].focus(); }
    else if (e.key === 'ArrowUp' || e.key === 'k') { e.preventDefault(); buttons[(at + buttons.length - 1) % buttons.length].focus(); }
  });
  root.focusSelected = () => (buttons[selected] || buttons[0])?.focus({ preventScroll: true });
  root.pick = (n) => { const b = buttons[n]; if (b && !b.disabled) b.click(); };
  root.buttons = buttons;
  return root;
}

/**
 * Type-ahead text input. `source(query)` returns a promise of strings. Arrow keys move through the
 * suggestions, Enter or Tab take the highlighted one, Esc closes the list.
 */
export function combobox({ id, label, value = '', placeholder = '', source, onInput, onPick, help, openOnFocus = false, autoHighlight = false, typedEnter = false }) {
  const input = h('input', {
    id, class: 'input', type: 'text', value, placeholder, autocomplete: 'off', spellcheck: 'false',
    role: 'combobox', 'aria-autocomplete': 'list', 'aria-expanded': 'false', 'aria-controls': id + '-list',
  });
  const list = h('ul', { id: id + '-list', class: 'combo-list', role: 'listbox', hidden: true });
  const wrap = h('div', { class: 'field' },
    h('label', { for: id, class: 'label' }, label),
    help ? h('p', { class: 'help', id: id + '-help' }, help) : null,
    h('div', { class: 'combo' }, input, list));
  if (help) input.setAttribute('aria-describedby', id + '-help');
  let items = [];
  let at = -1;
  let seq = 0;
  let explicit = false;
  const close = () => { list.hidden = true; input.setAttribute('aria-expanded', 'false'); at = -1; };
  const paint = () => {
    list.replaceChildren(...items.map((item, i) => h('li', {
      role: 'option', id: `${id}-o${i}`, 'aria-selected': i === at ? 'true' : 'false',
      onmousedown: (e) => { e.preventDefault(); take(i); },
    }, item.label ?? item)));
    list.hidden = items.length === 0;
    input.setAttribute('aria-expanded', String(items.length > 0));
    if (at >= 0) input.setAttribute('aria-activedescendant', `${id}-o${at}`);
    else input.removeAttribute('aria-activedescendant');
  };
  const take = (i) => {
    input.value = items[i].value ?? items[i];
    close();
    onInput && onInput(input.value);
    onPick && onPick(input.value);
  };
  const refresh = async () => {
    const mine = ++seq;
    let found = [];
    try { found = await source(input.value); } catch { found = []; }
    if (mine !== seq) return;
    items = found.slice(0, 12);
    explicit = false;
    at = autoHighlight && items.length ? 0 : -1;
    paint();
  };
  input.addEventListener('input', () => { onInput && onInput(input.value); refresh(); });
  if (openOnFocus) input.addEventListener('focus', () => { if (source) refresh(); });
  input.addEventListener('blur', () => setTimeout(close, 120));
  input.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown' && items.length) { e.preventDefault(); explicit = true; at = (at + 1) % items.length; paint(); }
    else if (e.key === 'ArrowUp' && items.length) { e.preventDefault(); explicit = true; at = (at + items.length - 1) % items.length; paint(); }
    else if ((e.key === 'Enter' || e.key === 'Tab') && at >= 0 && !list.hidden && !(typedEnter && e.key === 'Enter' && !explicit)) { e.preventDefault(); take(at); }
    else if (e.key === 'Escape' && !list.hidden) { e.preventDefault(); e.stopPropagation(); close(); }
  });
  wrap.input = input;
  return wrap;
}

/** The page has one h1: shift every heading in a rendered document down a level (h1 becomes h2, and so on). */
export function demoteHeadings(root) {
  const level = (el) => +el.tagName[1];
  for (const el of [...root.querySelectorAll('h1,h2,h3,h4,h5')].reverse()) {
    const next = document.createElement('h' + (level(el) + 1));
    next.append(...el.childNodes);
    for (const a of el.attributes) next.setAttribute(a.name, a.value);
    el.replaceWith(next);
  }
}

/** An inline error for a field: shows the message under it, marks the field invalid, clears on the next edit. */
export function fieldError(input, id) {
  const p = h('p', { class: 'error field-error', id, role: 'alert', hidden: true });
  const clear = () => { p.hidden = true; p.textContent = ''; input.removeAttribute('aria-invalid'); };
  input.addEventListener('input', clear);
  return {
    el: p,
    clear,
    show(text) {
      p.textContent = text; p.hidden = false;
      input.setAttribute('aria-invalid', 'true');
      const d = (input.getAttribute('aria-describedby') || '').split(' ').filter(Boolean);
      if (!d.includes(id)) input.setAttribute('aria-describedby', [...d, id].join(' '));
      input.focus();
    },
  };
}

/** A button with an icon and a visible keyboard hint. */
export function button({ label, icon: ic, kind = 'ghost', key, onclick, disabled, title, id }) {
  return h('button', { type: 'button', class: `btn ${kind}`, onclick, disabled, title, id },
    ic ? icon(ic) : null, h('span', null, label), key ? h('kbd', { 'aria-hidden': 'true' }, key) : null);
}

export function spinner(text) {
  return h('span', { class: 'spin-line' }, h('span', { class: 'spin', 'aria-hidden': 'true' }), text);
}

/** Whether the viewer asked for less motion, or turned effects off here. */
export const motion = {
  media: window.matchMedia('(prefers-reduced-motion: reduce)'),
  forceOff: (() => { try { return localStorage.getItem('squad-effects') === 'off'; } catch { return false; } })(),
  get reduced() { return this.media.matches || this.forceOff; },
};
export function setMotionOff(off, remember = false) {
  motion.forceOff = off;
  if (remember) { try { localStorage.setItem('squad-effects', off ? 'off' : 'on'); } catch { /* private window: fine */ } }
  document.documentElement.dataset.motion = motion.reduced ? 'reduced' : 'full';
}
