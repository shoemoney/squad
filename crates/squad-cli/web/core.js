// Shared state: the server snapshot, the small amount of page-only state, the API and the event stream.
import { toast, announce } from './ui.js';

export const store = { state: null, info: null, themes: null, connected: false, wasConnected: false, restarted: false };

/** Page-only state: which local screen is open, form values, which tab is looked at. */
export const ui = {
  view: 'menu', // menu, plan, repo, feature, design, saved, dsetup, quick
  form: { idea: '', feature: '', repo: '', design: '', designRepo: '', question: '', useReview: false },
  repoScan: null,
  tab: 0,
  details: false,
  decisions: false,
  prompt: false,
  camera: true,
  reader: null, // {title, path, text}
  handoff: null, // {path, title}
  keys: false,
  retried: {}, // stage target -> how many times a retry note appeared, kept for the run (the note itself is transient)
};

/** Empty every box a run was started from, so the next plan never begins with the last one's words. */
export function clearForms() {
  Object.assign(ui.form, { idea: '', feature: '', question: '', design: '', designRepo: '', useReview: false });
}

const listeners = new Set();
export function on(fn) { listeners.add(fn); return () => listeners.delete(fn); }
export function emit(kind, data) { for (const fn of [...listeners]) fn(kind, data); }

// The session is kept in this page's own storage, which belongs to this host and port only. A cookie
// would be sent to every other service on the same host. It outlives the tab and the browser: a local
// link works once, so losing the session would mean restarting Squad.
const SESSION_KEY = 'squad-session';
const stored = () => { try { return localStorage.getItem(SESSION_KEY) || ''; } catch { return ''; } };
// A tab sends only the session it is showing: once that ends, a newer one another tab stored must not
// let this tab act behind a page that no longer updates.
let session = stored();
export function keepSession(id) {
  session = id;
  try { localStorage.setItem(SESSION_KEY, id); return true; } catch { return false; } // blocked: this page only
}
/** The given headers, plus the session when there is one. */
export function withSession(headers = {}) {
  return session ? { ...headers, 'X-Squad-Session': session } : headers;
}

// Another tab signed in or out: start over, so this tab shows the session it sends.
window.addEventListener('storage', (e) => {
  if ((e.key === SESSION_KEY || e.key === null) && stored() !== session) location.reload();
});

/** Review modes write reviews, not PRDs: words that say PRD are reworded per mode. */
export function modeWords(text, mode = store.state && store.state.mode) {
  if (mode !== 'review' && mode !== 'design') return text;
  return text.replace(/\bPRDs\b/g, 'reviews').replace(/\bPRD\b/g, 'review');
}

/** Whether Enter in Squad's terminal prints a new link right now (`-w local`); false when unknown. */
export async function linksOnEnter() {
  try { return (await (await fetch('/api/session')).json()).links_on_enter === true; } catch { return false; }
}

export class ApiError extends Error {
  constructor(message, status) { super(message); this.status = status; }
}

export async function api(path, options = {}) {
  const method = options.method || 'GET';
  const headers = withSession(method === 'GET' ? {} : { 'Content-Type': 'application/json' });
  let res;
  try {
    res = await fetch(path, { method, headers, body: options.body ? JSON.stringify(options.body) : undefined });
  } catch {
    throw new ApiError('Cannot reach Squad. Is it still running?', 0);
  }
  let body = null;
  try { body = await res.json(); } catch { body = null; }
  if (!res.ok) throw new ApiError((body && body.error) || `Squad answered ${res.status}.`, res.status);
  return body;
}

let requestCounter = 0;
/** Send an action. Errors become a message on screen, never a silent failure. */
export async function act(action, { quiet = false } = {}) {
  const request_id = `${Date.now().toString(36)}-${++requestCounter}`;
  try {
    return await api('/api/cmd', { method: 'POST', body: { request_id, action } });
  } catch (e) {
    if (!quiet) toast(modeWords(e.message), 'error');
    throw e;
  }
}

// ---- applying events to the local copy of the state ----

function stageFor(s, target) {
  const [kind, idx] = target.split(':');
  if (kind === 'member') return s.members[+idx]?.writer;
  if (kind === 'attack') return s.members[+idx]?.attack;
  if (kind === 'turn') {
    const n = +idx;
    while (s.debate.turns.length <= n) {
      const i = s.debate.turns.length;
      s.debate.turns.push({ index: i, round: Math.floor(i / 2) + 1, side: i % 2 === 0 ? 'A' : 'B', model: null, can_fallback: false, status: 'idle', text: '', think: '', prompts: [] });
    }
    return s.debate.turns[n];
  }
  if (target === 'combine') return s.combine;
  if (target === 'blow') return s.blow.rule;
  if (target === 'judge') return s.debate.judge;
  if (target === 'summary') return s.debate.summary;
  return null;
}
export const stageOf = stageFor;

function merge(name, data) {
  const s = store.state;
  if (!s) return;
  switch (name) {
    case 'stage': {
      const st = stageFor(s, data.target);
      if (!st) return;
      if (data.stage.note && !st.note) ui.retried[data.target] = (ui.retried[data.target] || 0) + 1;
      const began = st.prompts && st.prompts.length > 0 && data.stage.prompts && data.stage.prompts.length === 0;
      Object.assign(st, data.stage);
      if (began || (data.stage.status === 'running' && st.text && !data.stage.prompts?.length)) { st.text = ''; st.think = ''; }
      if (st.text === undefined) st.text = '';
      if (st.think === undefined) st.think = '';
      break;
    }
    case 'delta': {
      const st = stageFor(s, data.target);
      if (st) st[data.field] = (st[data.field] || '') + data.text;
      break;
    }
    case 'quote': if (!data.auto) s.quote = data.quote; s.pricing = null; break;
    case 'approved': s.quote = null; s.pricing = null; break;
    case 'pricing': s.pricing = data.kind; break;
    case 'fit': s.fit = data.fit; break;
    case 'pack': s.pack = data; break;
    case 'started': s.folder = data.folder; s.screen = 'run'; ui.tab = 0; ui.finaleClosed = false; ui.retried = {}; clearForms(); break;
    case 'saved': if (s.members[data.index]) s.members[data.index].writer.path = data.path; break;
    case 'blow': s.blow = data; break;
    case 'finale': s.finished = true; break;
    case 'debate': Object.assign(s.debate, data); if (data.status === 'running') clearForms(); break; // a debate started: empty the boxes
    default: break;
  }
}

const EVENTS = ['snapshot', 'resync', 'state', 'stage', 'delta', 'quote', 'approved', 'failed', 'pack', 'fit', 'milestone', 'finale', 'debate', 'started', 'saved', 'pricing', 'blow'];
let source = null;

function onEvent(name, raw) {
  let data;
  try { data = JSON.parse(raw); } catch { return; }
  if (name === 'snapshot' || name === 'resync' || name === 'state') {
    const daily = data.daily || (store.state && store.state.daily);
    store.state = data;
    if (daily) store.state.daily = daily;
    // `state` events do not carry the daily total; ask for it now and then.
    if (name === 'state') refreshDaily();
  } else {
    merge(name, data);
    if (name === 'stage' || name === 'blow' || name === 'finale' || name === 'failed') refreshDaily();
    if (name === 'stage' && /^(turn|judge|summary)/.test(data.target) && /done|failed/.test(data.stage.status)) syncSoon();
    // Saved file paths only travel in a snapshot: fetch them when a stage lands, so Read and Build work at once.
    if (name === 'stage' && /^(member|combine|blow)/.test(data.target) && data.stage.status === 'done') syncPaths(3);
    if (name === 'blow' || name === 'finale') syncPaths(3);
  }
  if (name === 'failed' && !data.seat_recovery && !(store.state?.seat_recovery || []).length) toast(data.message, 'error');
  emit('event', { name, data });
}

/** Read server-sent events from a response until it ends. */
async function readEvents(body, each) {
  const reader = body.pipeThrough(new TextDecoderStream()).getReader();
  let buffer = '';
  for (;;) {
    const { value, done } = await reader.read();
    if (done) return;
    const blocks = (buffer + value).split(/\r?\n\r?\n/);
    buffer = blocks.pop();
    for (const block of blocks) {
      const fields = { data: [] };
      for (const line of block.split(/\r?\n/)) {
        const [, key, text] = /^(id|event|data): ?(.*)$/.exec(line) || [];
        if (key === 'data') fields.data.push(text);
        else if (key) fields[key] = text;
      }
      if (EVENTS.includes(fields.event)) each(fields.event, fields.data.join('\n'), fields.id);
    }
  }
}

// `fetch`, not `EventSource`: an EventSource cannot send the session header.
export async function connect() {
  if (source) source.abort();
  source = new AbortController();
  const { signal } = source;
  let last = '';
  while (!signal.aborted) {
    try {
      const res = await fetch('/api/events', { headers: withSession(last ? { 'Last-Event-ID': last } : {}), signal });
      // A restarted Squad forgets every session: the old tab can never reconnect, and must not claim it will.
      store.restarted = res.status === 401;
      if (store.restarted) { store.newLinks = await linksOnEnter(); break; }
      if (res.ok) {
        if (store.wasConnected && !store.connected) announce('Reconnected.');
        store.connected = true; store.wasConnected = true; emit('conn');
        await readEvents(res.body, (name, data, id) => { if (id) last = id; onEvent(name, data); });
      }
    } catch { /* the connection dropped: try again */ }
    if (signal.aborted) return;
    store.connected = false; emit('conn');
    await new Promise((done) => setTimeout(done, 3000));
  }
  if (signal.aborted) return; // replaced while waiting: the newer connection owns the status
  store.connected = false; emit('conn');
}

// Turn details (the model that answered, whether a fallback is possible) only travel in a snapshot.
let syncTimer = 0;
function syncSoon() {
  clearTimeout(syncTimer);
  syncTimer = setTimeout(async () => {
    try {
      const recovery = store.state?.debate.recovery;
      const recoveryPending = store.state?.debate.recovery_pending;
      const fresh = await api('/api/state');
      if (store.state) {
        // A routed recovery can advance while this snapshot is in flight. Keep
        // the newer SSE question instead of restoring a failure over its price.
        if (store.state.debate.recovery === recovery && store.state.debate.recovery_pending === recoveryPending) store.state.debate = fresh.debate;
        store.state.daily = fresh.daily;
        emit('event', { name: 'sync', data: {} });
      }
    } catch { /* the stream carries on */ }
  }, 250);
}

/** Copy the saved-file paths (and the Blow it up result) from the server's own state into the local copy. */
let pathsTimer = 0;
function syncPaths(retries) {
  clearTimeout(pathsTimer);
  pathsTimer = setTimeout(async () => {
    try {
      const fresh = await api('/api/state');
      const s = store.state;
      if (!s) return;
      fresh.members.forEach((m, i) => { if (s.members[i] && m.writer.path) s.members[i].writer.path = m.writer.path; });
      if (fresh.combine.path) s.combine.path = fresh.combine.path;
      if (fresh.blow) {
        for (const k of ['v2_path', 'findings_path', 'v2', 'tally', 'kept_v1']) if (fresh.blow[k] !== undefined && fresh.blow[k] !== null) s.blow[k] = fresh.blow[k];
      }
      s.daily = fresh.daily;
      emit('event', { name: 'sync', data: {} });
      const missing = (s.combine.status === 'done' && !s.combine.path) || (s.blow.rule.status === 'done' && s.blow.v2 && !s.blow.v2_path);
      if (missing && retries > 0) syncPaths(retries - 1);
    } catch { /* the stream carries on */ }
  }, retries === 3 ? 200 : 700);
}

let dailyTimer = 0;
function refreshDaily() {
  clearTimeout(dailyTimer);
  dailyTimer = setTimeout(async () => {
    try {
      const s = await api('/api/state');
      if (store.state) { store.state.daily = s.daily; emit('daily'); }
    } catch { /* the stream carries on */ }
  }, 400);
}

// ---- navigation between page-only screens ----

export function go(view, extra = {}) {
  if (ui.view !== view || ui.reader || ui.handoff) {
    history.pushState({ view }, '');
  }
  ui.view = view;
  ui.reader = null;
  ui.handoff = null;
  Object.assign(ui, extra);
  emit('nav');
}
/** Leave an input screen. While the server still holds the idea screen (after a cancelled price) it is reset first, or the router would pull the page back. */
export async function leave(view) {
  const s = store.state;
  if (s && s.screen !== 'menu' && s.screen !== 'run' && s.screen !== 'debate') {
    try { await act({ type: 'reset' }, { quiet: true }); } catch { /* go anyway */ }
  }
  go(view);
}
window.addEventListener('popstate', (e) => {
  ui.reader = null; ui.handoff = null;
  ui.view = (e.state && e.state.view) || 'menu';
  emit('nav');
});

export function openReader(title, path, extra = {}) {
  history.pushState({ view: ui.view, reader: true }, '');
  ui.reader = { title, path, ...extra };
  ui.handoff = null;
  emit('nav');
}
export function openHandoff(title, path) {
  history.pushState({ view: ui.view, handoff: true }, '');
  ui.handoff = { title, path };
  ui.reader = null;
  emit('nav');
}
export function closeOverlay() {
  if (ui.reader || ui.handoff) history.back();
}

export const isLocal = () => !!(store.info && store.info.local);
