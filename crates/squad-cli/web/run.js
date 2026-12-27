// The run screens: price and fit panels, writer tabs with live streams, the combine, Blow it up,
// the finale with the hand-off prompt, and the reader. Streaming text is shown with textContent;
// finished documents are the server's own rendered Markdown.
import { store, ui, api, act, go, on, emit, openReader, openHandoff, closeOverlay, isLocal, stageOf, modeWords } from './core.js';
import { h, button, optionList, fieldError, toast, money, display, spinner, setServerHtml, relPath, copyText, chars, announce, demoteHeadings } from './ui.js';
import { icon } from './icons.js';
import { pricingPanel, consentPanel, fitPanel, seatRecovery } from './views.js';
import { createBattle, createRail, setBattle, signature, sigMark, clockText, setFxZone, burstTab } from './fx.js';
import { gpuBusy, gpuPulse } from './gpu.js';

const root_ = { finaleEl: null }; // the finale card on screen, so the Next list can copy from it

// ---------------------------------------------------------------- derived facts

const members = () => store.state.members;
const doneCount = () => members().filter((m) => m.writer.status === 'done').length;
const settled = (st) => st.status === 'done' || st.status === 'failed';
const working = (st) => st.status === 'running' || st.status === 'repairing'; // a price check is not a call in flight
const live = (st) => ['pricing', 'running', 'repairing'].includes(st.status);
const unlocked = () => doneCount() >= 2 && members().every((m) => settled(m.writer));
/** 'running' or 'waiting' while the question call owns the combine; '' otherwise, also once another tab has answered. */
const askState = () => {
  const s = store.state;
  const status = s.ask?.status;
  if (status !== 'running' && status !== 'waiting') return '';
  return ['running', 'repairing', 'done'].includes(s.combine.status) ? '' : status;
};
/** Plan My Idea asks first; code and design modes, and a run YOLO is approving, combine as before. */
const combineAction = () => {
  const s = store.state;
  return { type: s.mode === 'plan' && !(s.yolo.on && s.yolo.run) ? 'prepare_combine_asking' : 'prepare_combine' };
};
const blowBusy = () => live(store.state.blow.rule) || members().some((m) => live(m.attack));
const runBusy = () => {
  const s = store.state;
  return members().some((m) => live(m.writer) || live(m.attack)) || live(s.combine) || !!askState() || live(s.blow.rule) || !!s.pricing || !!s.quote;
};
const combineTab = () => members().length;
const blowTab = () => members().length + 1;
const tabCount = () => members().length + 2;
const blowDone = () => store.state.blow.rule.status === 'done';

function statusWord(st) {
  return { idle: 'waiting', pricing: 'pricing', running: 'writing', repairing: 'repairing', done: 'done', failed: 'failed', skipped: 'sat out' }[st.status] || st.status;
}
function mark(st) {
  let glyph;
  if (live(st)) glyph = h('span', { class: 'spin', 'aria-hidden': 'true' });
  else if (st.status === 'done') glyph = icon('check');
  else if (st.status === 'failed') glyph = icon('x');
  else glyph = h('span', { class: 'dot-empty', 'aria-hidden': 'true' });
  // The glyph is only a picture: screen readers get the state as a word.
  return h('span', { class: 'mk' }, glyph, h('span', { class: 'sr-only' }, ` ${statusWord(st)}`));
}

// ---------------------------------------------------------------- document rendering

const docCache = new Map();
/** A finished document: the server's rendered Markdown when the file is saved, else plain text. */
function docView(stage, fallbackLabel) {
  const box = h('div', { class: 'doc', tabindex: '0', role: 'region', 'aria-label': fallbackLabel || 'Document' });
  const rel = relPath(stage.path);
  const plain = () => box.replaceChildren(h('pre', { class: 'stream' }, stage.text || ''));
  if (!rel) { plain(); return box; }
  const key = rel + ':' + (stage.text || '').length;
  if (docCache.has(key)) { setServerHtml(box, docCache.get(key)); demoteHeadings(box); return box; }
  box.replaceChildren(spinner('Opening the document'));
  api('/api/doc?path=' + encodeURIComponent(rel)).then((d) => { docCache.set(key, d.html); setServerHtml(box, d.html); demoteHeadings(box); }).catch(plain);
  return box;
}

// ---------------------------------------------------------------- live text

/** Elements whose text follows a stage's stream. */
const liveEls = new Map();
let paintQueued = false;
export function bindLive(el, target, field) {
  const st = stageOf(store.state, target);
  el.textContent = (st && st[field]) || '';
  const key = `${target}:${field}`;
  if (!liveEls.has(key)) liveEls.set(key, new Set());
  liveEls.get(key).add(el);
}
export function clearLive() { liveEls.clear(); }
export function queueLive() { if (!paintQueued) { paintQueued = true; requestAnimationFrame(paintLive); } }
function paintLive() {
  paintQueued = false;
  for (const [key, set] of liveEls) {
    const i = key.lastIndexOf(':');
    const target = key.slice(0, i);
    const field = key.slice(i + 1);
    const st = stageOf(store.state, target);
    for (const el of set) {
      if (!el.isConnected) { set.delete(el); continue; }
      const text = (st && st[field]) || '';
      if (el.classList.contains('stream') && el.hidden === !!text) el.hidden = !text;
      if (el.textContent !== text) {
        const pinned = el.scrollHeight - el.scrollTop - el.clientHeight < 40;
        el.textContent = text;
        if (text && el.parentElement) { const w = el.parentElement.querySelector(':scope > .wait'); if (w) w.remove(); }
        if (pinned) el.scrollTop = el.scrollHeight;
      }
    }
  }
}

// ---------------------------------------------------------------- stage panels

function folds(stage, target) {
  const out = [];
  if (stage.prompts && stage.prompts.length) {
    out.push(h('details', { class: 'fold', open: ui.prompt, ontoggle: (e) => { ui.prompt = e.target.open; } },
      h('summary', null, icon('eye'), `Prompt (${stage.prompts.length} call${stage.prompts.length === 1 ? '' : 's'})`),
      ...stage.prompts.map((p) => h('div', { class: 'prompt' },
        h('p', { class: 'dim' }, `${modeWords(p.label)} to ${p.model.replace(/^~/, '')}`),
        p.system ? h('details', { class: 'fold inner' }, h('summary', null, 'System message'), h('pre', { class: 'stream small' }, p.system)) : null,
        h('details', { class: 'fold inner' }, h('summary', null, 'Your message'), h('pre', { class: 'stream small' }, p.user))))));
  }
  if (stage.think) {
    const pre = h('pre', { class: 'stream small think' });
    bindLive(pre, target, 'think');
    out.push(h('details', { class: 'fold', open: ui.details, ontoggle: (e) => { ui.details = e.target.open; } }, h('summary', null, icon('eye'), 'Thinking (reasoning the model streamed)'), pre));
  }
  return out;
}

function stageBody(stage, target, label) {
  const kids = [];
  if (stage.note) kids.push(h('p', { class: 'notice', role: 'status' }, stage.note));
  if (stage.via) kids.push(h('p', { class: 'notice', role: 'status' }, `The first model did not answer, so ${stage.via.replace(/^~/, '')} is answering instead.`));
  if (stage.status === 'failed' && !(store.state.seat_recovery || []).some((p) => p.detail === stage.reason)) kids.push(h('p', { class: 'error', role: 'alert' }, stage.reason || 'It failed.'));
  if (stage.warning) kids.push(h('p', { class: 'warn' }, stage.warning));
  if (stage.status === 'done' && (stage.path || stage.text)) kids.push(docView(stage, label));
  else if (live(stage) || stage.text) {
    const pre = h('pre', { class: 'stream', tabindex: '0', 'aria-label': `${label}, streaming` });
    bindLive(pre, target, 'text');
    pre.hidden = !stage.text; // no empty dark bar before the first word
    if (live(stage) && !stage.text) kids.push(h('p', { class: 'wait' }, spinner(stage.think ? 'Thinking' : 'Waiting for the first words'), h('span', { class: 'wait-clock', 'data-clock': target }, clockText(target))));
    kids.push(pre);
  }
  kids.push(...folds(stage, target));
  return kids;
}

function writerPanel(i) {
  const m = members()[i];
  const w = m.writer;
  const routed = (store.state.seat_routes || []).find((r) => r.who === m.nick);
  const head = h('div', { class: 'panel-head' },
    h('span', { class: 'swatch', 'data-sig': i, style: `--sig:${sigMark(i)}`, 'aria-hidden': 'true' }),
    h('h2', { id: `tab-title-${i}` }, `${display(m.nick)}`),
    h('span', { class: 'dim' }, routed ? `${routed.kind} · ${routed.model}` : m.model.replace(/^~/, '')),
    h('span', { class: `chip ${w.status}` }, statusWord(w)),
    ui.retried[`member:${i}`] ? h('span', { class: 'chip retried' }, icon('retry'), ui.retried[`member:${i}`] === 1 ? 'retried once' : `retried ${ui.retried[`member:${i}`]} times`) : null,
    w.cost_micros || w.banked_micros ? h('span', { class: 'dim' }, `${money(w.cost_micros + w.banked_micros)}${w.cost_unknown ? ' (cost not reported)' : ''}`) : null,
    live(w) ? button({ label: 'Skip this writer', icon: 'skip', onclick: () => act({ type: 'skip_member', index: i }).catch(() => {}) }) : null,
    w.status === 'failed' && !(store.state.seat_recovery || []).length && !blowBusy() && !askState() ? button({ label: 'Retry', icon: 'retry', key: 'r', onclick: () => act({ type: 'prepare_retry', index: i }).catch(() => {}) }) : null);
  return [head, ...stageBody(w, `member:${i}`, modeWords(`${display(m.nick)}'s PRD`))];
}

function combinePanel(askBox) {
  const s = store.state;
  const c = s.combine;
  const asking = askState();
  const word = asking === 'waiting' ? 'waiting for you' : asking === 'running' ? 'finding disagreements'
    : { idle: 'not started', pricing: 'pricing', running: 'combining', repairing: 'repairing', done: 'done', failed: 'failed' }[c.status] || c.status;
  const head = h('div', { class: 'panel-head' }, icon('star'), h('h2', null, modeWords('Ultimate PRD')), h('span', { class: `chip ${asking ? 'running' : c.status}` }, word), c.cost_micros ? h('span', { class: 'dim' }, money(c.cost_micros)) : null);
  if (asking === 'waiting') return [head, askBox().el];
  if (asking === 'running') return [head, ...askRunning()];
  const ask = s.ask;
  const skipped = ask?.status === 'skipped' ? h('p', { class: 'notice', role: 'status' }, ask.note || 'No questions this time. The combine carries on.') : null;
  if (c.status === 'pricing' && (ask?.status === 'decided' || skipped)) return [head, skipped, h('p', { class: 'wait' }, spinner('Starting the combine'))].filter(Boolean);
  if (c.status === 'idle') {
    if (ask?.status === 'decided' || skipped) return [head, skipped, h('p', { class: 'wait' }, spinner('Starting the combine'))].filter(Boolean);
    return [head, h('p', { class: 'lead' }, modeWords(unlocked() ? 'Every writer is in. Combine them into one Ultimate PRD. You see the price first.' : 'The Ultimate PRD unlocks when every writer has finished and at least two of them made a PRD.'))];
  }
  return [head, skipped, decisionsFold(), ...stageBody(c, 'combine', modeWords('The Ultimate PRD'))].filter(Boolean);
}

// ---------------------------------------------------------------- ask me first
// The disagreements only the person can settle. Every question and option is model text: textContent only.

const ASK_CHARS = 300;
let answersSent = false; // from the send until it fails or new questions arrive: nothing else may act
/** `key` names the round on screen, so a tab that is behind cannot cancel a newer one. */
const cancelCombine = (key) => { if (!answersSent) act({ type: 'cancel_combine', key }).catch(() => {}); };

/** Time the question call has been running: the server says when it began. */
function askClock() {
  const t = Math.max(0, Math.floor((Date.now() - (store.state.ask?.since_ms || Date.now())) / 1000));
  return `${Math.floor(t / 60)}:${String(t % 60).padStart(2, '0')}`;
}
setInterval(() => {
  const el = document.getElementById('ask-clock');
  if (el) el.textContent = askClock();
}, 1000);

function askRunning() {
  const { note, key } = store.state.ask;
  return [
    note ? h('p', { class: 'notice', role: 'status' }, note) : null,
    h('p', { class: 'wait ask-wait' }, spinner('The Squad Leader is finding where the writers disagreed'), h('span', { class: 'wait-clock', id: 'ask-clock', 'aria-hidden': 'true' }, askClock())),
    h('div', { class: 'ask-scan', 'aria-hidden': 'true' }),
    h('p', { class: 'help' }, 'About 30 seconds. Then you answer up to 5 questions, and the combine starts.'),
    h('div', { class: 'row' }, button({ label: 'Cancel the combine', icon: 'x', onclick: () => cancelCombine(key) })),
  ].filter(Boolean);
}

function answerText(q, a) {
  if (a?.pick === 'custom') return a.text || '';
  if (a?.pick === 'option') return q.options[a.index]?.label || '';
  return 'The Squad Leader decides';
}

/** While the combine runs, or after it: what the person decided, folded away. */
function decisionsFold() {
  const ask = store.state.ask;
  if (ask?.status !== 'decided' || !ask.questions?.length || !ask.answers?.length) return null;
  return h('details', { class: 'fold', open: ui.decisions, ontoggle: (e) => { ui.decisions = e.target.open; } },
    h('summary', null, icon('list'), `Your decisions (${ask.questions.length})`),
    h('dl', { class: 'ask-decided' }, ...ask.questions.flatMap((q, i) => [h('dt', null, q.question), h('dd', null, answerText(q, ask.answers[i]))])));
}

// The half-given answers live outside the view, so reading a draft loses nothing; sessionStorage keeps them over a reload.
const askSig = () => JSON.stringify([store.state.folder, store.state.ask?.key, store.state.ask?.since_ms, (store.state.ask?.questions || []).map((q) => [q.question, q.options.map((o) => o.label)])]);
const freshDraft = (sig, n) => ({ sig, step: 0, back: false, picks: Array.from({ length: n }, () => ({ pick: 'option', index: 0 })), texts: Array(n).fill('') });
let draft = null;
function loadDraft() {
  const sig = askSig();
  const n = store.state.ask.questions.length;
  if (draft?.sig === sig) return draft;
  try {
    const saved = JSON.parse(sessionStorage.getItem('squad-ask'));
    if (saved?.sig === sig && saved.picks?.length === n) return (draft = saved);
  } catch { /* private window: fine */ }
  return (draft = freshDraft(sig, n));
}
const saveDraft = () => { try { sessionStorage.setItem('squad-ask', JSON.stringify(draft)); } catch { /* private window: fine */ } };

/** The question and review steps. The element outlives repaints of the run screen, so focus and typing survive them. */
function createAsk() {
  const el = h('form', { class: 'ask', novalidate: true, 'aria-label': 'Questions before the combine' });
  const { questions, key: round } = store.state.ask;
  const n = questions.length;
  const d = loadDraft();
  let sending = false;
  let sent = false;
  let error = null;
  answersSent = false;

  const textOf = (i) => d.texts[i].replace(/\s+/g, ' ').trim();
  const missing = (i) => d.picks[i].pick === 'custom' && !textOf(i);
  const answers = () => d.picks.map((p, i) => (p.pick === 'custom' ? { pick: 'custom', text: textOf(i) } : p));

  const show = (step, { focus = true, back = d.back } = {}) => {
    d.step = step; d.back = back && step < n; saveDraft();
    build(true);
    if (focus) api_.focus(true);
  };
  const next = () => {
    if (sending) return;
    if (d.step >= n) { submit(); return; }
    if (missing(d.step)) { error.show('Type your answer, or pick another choice.'); return; }
    show(d.back ? n : d.step + 1);
  };
  const previous = () => { if (d.step > 0 && !sending) { show(d.step - 1, { back: false }); return true; } return false; };
  const useRecommended = () => {
    if (sending || d.step >= n) return; // the review lists chosen answers: never overwrite them
    d.picks = questions.map(() => ({ pick: 'option', index: 0 }));
    show(n, { back: false });
    announce('Every question now has the recommended answer. Check them, then combine.');
  };
  const submit = async () => {
    const hole = d.picks.findIndex((_, i) => missing(i));
    if (hole >= 0) { show(hole, { back: true }); error.show('Type your answer, or pick another choice.'); return; }
    sending = true; answersSent = true; build(false);
    try {
      await act({ type: 'decide', key: round, answers: answers() });
      sent = true;
      gpuPulse(1);
      announce('Your answers are sent. The combine is starting.');
      build(false);
    } catch {
      // Another tab may have answered first: take the server's word for where the run is.
      sending = false; answersSent = false; build(false);
      try {
        const fresh = await api('/api/state');
        Object.assign(store.state, { ask: fresh.ask, combine: fresh.combine });
        emit('nav');
      } catch { /* the stream carries on */ }
    }
  };

  const steps = () => h('ol', { class: 'ask-steps', 'aria-hidden': 'true' }, ...questions.map((_, i) => h('li', { 'data-at': i === d.step ? 'now' : i < d.step || d.step >= n ? 'past' : 'ahead' })));

  function choice(i, key, pick, title, extra, more) {
    const p = d.picks[i];
    const checked = p.pick === pick.pick && (pick.pick !== 'option' || p.index === pick.index);
    const id = `ask-${i}-${key}`;
    const input = h('input', { type: 'radio', name: `ask-${i}`, id, checked, 'aria-labelledby': `${id}-name`, 'aria-describedby': extra.length ? `${id}-about` : null, disabled: sending });
    const card = h('div', { class: 'ask-choice' + (checked ? ' on' : '') },
      h('label', { class: 'ask-pick' }, input, h('span', { class: 'ask-body' },
        h('span', { class: 'ask-name', id: `${id}-name` }, title),
        extra.length ? h('span', { class: 'ask-about', id: `${id}-about` }, ...extra) : null)),
      more);
    input.addEventListener('change', () => {
      d.picks[i] = pick; saveDraft(); error.clear();
      for (const c of el.querySelectorAll('.ask-choice')) c.classList.toggle('on', c.contains(input));
    });
    return { card, input };
  }

  function questionStep(i) {
    const q = questions[i];
    const writers = doneCount();
    const options = q.options.map((o, j) => choice(i, j, { pick: 'option', index: j }, j === 0 ? `${o.label} (recommended)` : o.label, [
      h('span', { class: 'ask-votes' }, o.votes > 0 ? (o.votes <= writers ? `Chosen by ${o.votes} of ${writers} writers` : `Chosen by ${o.votes} writers`) : 'No writer chose this'),
      o.means ? h('span', null, o.means) : null,
      j === 0 && q.why_first ? h('span', { class: 'ask-why' }, `Why it is recommended: ${q.why_first}`) : null,
    ].filter(Boolean)).card);
    const box = h('textarea', { class: 'textarea', id: `ask-${i}-text`, rows: '2', maxlength: String(ASK_CHARS), disabled: sending, 'aria-describedby': `ask-${i}-count` });
    box.value = d.texts[i];
    const count = h('span', { class: 'help', id: `ask-${i}-count` }, `${box.value.length} of ${ASK_CHARS} characters`);
    error = fieldError(box, `ask-${i}-error`);
    const custom = choice(i, 'own', { pick: 'custom' }, 'Something else', [h('span', null, 'Write your own answer.')],
      h('div', { class: 'ask-own' }, h('label', { class: 'label', for: box.id }, 'Your answer'), box, count, error.el));
    box.addEventListener('input', () => {
      d.texts[i] = box.value; saveDraft();
      count.textContent = `${box.value.length} of ${ASK_CHARS} characters`;
    });
    box.addEventListener('focus', () => { if (!custom.input.checked) custom.input.click(); });
    // A click on the card opens the box; arrowing through the radios must not pull focus out of the group.
    custom.input.addEventListener('click', (e) => { if (e.detail > 0) box.focus(); });
    const leader = choice(i, 'leader', { pick: 'leader' }, 'Let the Squad Leader decide', [h('span', null, 'It settles this one from the drafts, as it would without asking.')]);
    return [
      h('h3', { class: 'ask-at', id: 'ask-at', tabindex: '-1' }, `Question ${i + 1} of ${n}`),
      steps(),
      h('fieldset', { class: 'ask-set' }, h('legend', { class: 'ask-q' }, q.question), ...options, custom.card, leader.card),
      h('div', { class: 'row ask-actions' },
        i > 0 ? button({ label: 'Back', icon: 'back', onclick: previous }) : null,
        button({ label: d.back ? 'Back to the review' : i === n - 1 ? 'Review answers' : 'Next question', kind: 'primary', icon: 'check', key: 'Enter', onclick: next, id: 'ask-next' })),
      h('div', { class: 'row ask-more' },
        button({ label: 'Use all recommended answers', icon: 'bolt', key: 'u', onclick: useRecommended }),
        button({ label: 'Cancel the combine', icon: 'x', onclick: () => cancelCombine(round) })),
    ];
  }

  function reviewStep() {
    error = null;
    const rows = questions.map((q, i) => h('li', { class: 'ask-row' },
      h('div', { class: 'ask-row-text' },
        h('span', { class: 'ask-row-q' }, q.question),
        h('strong', { class: 'ask-row-a' }, answerText(q, answers()[i]))),
      h('button', { type: 'button', class: 'btn ghost', disabled: sending || sent, 'aria-label': `Change the answer to question ${i + 1}`, onclick: () => show(i, { back: true }) }, 'Change')));
    const go_ = button({ label: sending ? 'Sending your answers' : 'Combine with these answers (recommended)', kind: 'primary', icon: 'star', onclick: submit, id: 'ask-send', disabled: sending || sent });
    return [
      h('h3', { class: 'ask-at', id: 'ask-at', tabindex: '-1' }, 'Check your answers'),
      steps(),
      h('ol', { class: 'ask-review' }, ...rows),
      h('div', { class: 'row ask-actions' }, button({ label: 'Back', icon: 'back', onclick: previous, disabled: sending || sent }), go_),
      h('div', { class: 'row ask-more' }, button({ label: 'Cancel the combine', icon: 'x', onclick: () => cancelCombine(round), disabled: sending || sent })),
    ];
  }

  function build(enter) {
    el.replaceChildren(h('div', { class: 'ask-step' + (enter ? ' in' : ''), onanimationend: (e) => { if (e.target === e.currentTarget) e.currentTarget.classList.remove('in'); } }, ...(d.step >= n ? reviewStep() : questionStep(d.step)).filter(Boolean)));
  }

  el.addEventListener('submit', (e) => e.preventDefault());
  el.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
    const t = e.target;
    if (e.key === 'Escape') {
      // From the text box, one press only leaves it: preventDefault keeps the page's own Escape away.
      if (t.tagName === 'TEXTAREA') { e.preventDefault(); el.querySelector(`#ask-${d.step}-own`).focus(); }
      else if (previous()) e.preventDefault();
      return;
    }
    if (e.key === 'Enter' && t.tagName !== 'BUTTON') {
      if (t.tagName === 'TEXTAREA' && e.shiftKey) return;
      e.preventDefault();
      if (!e.repeat) next();
      return;
    }
    if (t.type !== 'radio') return;
    if (/^[1-9]$/.test(e.key)) { e.preventDefault(); api_.pick(+e.key - 1); }
    else if (e.key === 'u') { e.preventDefault(); useRecommended(); }
  });

  const api_ = {
    el, sig: d.sig, next, previous, useRecommended,
    pick(k) {
      const radio = el.querySelectorAll('input[type=radio]')[k];
      if (radio && !radio.disabled) { radio.checked = true; radio.dispatchEvent(new Event('change')); radio.focus(); }
    },
    /** The chosen radio on a question, the heading on the review. */
    focus(scroll) {
      const target = d.step >= n ? el.querySelector('#ask-at') : el.querySelector('input[type=radio]:checked');
      if (!target) return;
      target.focus({ preventScroll: true });
      if (!scroll) return;
      // Bring the question to the top unless it, and its main button, are already in view.
      const top = el.querySelector('#ask-at').getBoundingClientRect().top;
      const bottom = el.querySelector('.ask-actions').getBoundingClientRect().bottom;
      if (top < 90 || bottom > window.innerHeight) window.scrollBy({ top: top - 100, behavior: 'auto' });
    },
  };
  build(true);
  return api_;
}

// Say it wherever the person is, also while they read a draft.
let askWas = '';
on((kind) => {
  if (kind !== 'event' || !store.state) return;
  const now = store.state.ask ? askState() || store.state.ask.status : '';
  if (now === askWas) return;
  // A new question call, or one that is over: yesterday's half-given answers must not come back.
  if (now === 'running' || askWas === 'waiting') {
    draft = null;
    try { sessionStorage.removeItem('squad-ask'); } catch { /* private window: fine */ }
  }
  askWas = now;
  if (now === 'running') announce('The Squad Leader is finding where the writers disagreed. About 30 seconds.');
  else if (now === 'waiting') {
    const count = store.state.ask.questions.length;
    const text = `The Squad Leader has ${count} question${count === 1 ? '' : 's'} for you before the combine.`;
    announce(text);
    if (ui.reader || ui.handoff) toast(`${text} Go back to answer.`);
    gpuPulse(1);
  } else if (now === 'skipped') announce(store.state.ask.note || 'No questions this time. The combine carries on.');
});

// ---------------------------------------------------------------- next options

function nextOptions() {
  const s = store.state;
  if ((s.seat_recovery || []).length) return [];
  if (askState() === 'waiting') {
    if (ui.tab === combineTab()) return []; // the questions are the next step, and they are on screen
    return [
      { label: 'Answer the questions (recommended)', icon: 'list', hint: 'The combine waits for you', act: () => root_.openAsk && root_.openAsk() },
      { label: 'Cancel the combine', icon: 'x', act: () => cancelCombine(s.ask.key) },
    ];
  }
  const act1 = (a) => () => act(a).catch(() => {});
  const menuOpt = { label: 'Back to the menu', icon: 'back', act: () => root_.leave && root_.leave('menu') };
  const newPlan = { label: 'New plan', icon: 'idea', act: () => (root_.leave ? root_.leave('plan') : null) };
  const retryOpt = (i, suffix = '') => ({ label: `Retry ${display(members()[i].nick)}${suffix}`, icon: 'retry', hint: 'Price shown first', act: act1({ type: 'prepare_retry', index: i }) });
  if (runBusy() && !s.fit) return [];
  const here = members()[ui.tab];
  if (here && here.writer.status === 'failed' && s.combine.status === 'idle' && !blowBusy()) {
    const alive = members().filter((m) => ['done', 'running', 'repairing'].includes(m.writer.status)).length;
    const without = { label: `Continue without ${display(here.nick)}`, icon: 'skip', act: () => act(combineAction()).catch(() => {}), disabled: doneCount() < 2 };
    if (alive >= 2) return [{ ...without, label: without.label + ' (recommended)' }, retryOpt(ui.tab), newPlan, menuOpt];
    return [{ ...retryOpt(ui.tab), label: `Retry ${display(here.nick)} (recommended)` }, newPlan, menuOpt];
  }
  if (blowDone()) {
    const doc = s.blow.v2 ? 'v2' : 'Ultimate';
    const o = [{ label: `Copy the build prompt for ${doc} (recommended)`, icon: 'copy', hint: 'A ready-to-paste prompt for Claude Code, Codex or Cursor', act: () => (root_.finaleEl ? root_.finaleEl.copyNow() : openFinalHandoff()) }];
    if (s.blow.v2_path) o.push({ label: 'Read v2', icon: 'book', act: () => openDoc('Ultimate v2', s.blow.v2_path) });
    else if (s.combine.path) o.push({ label: 'Read the Ultimate', icon: 'book', act: () => openDoc(modeWords('Ultimate PRD'), s.combine.path) });
    if (s.blow.findings_path) o.push({ label: 'Read findings', icon: 'book', act: () => openDoc('Findings', s.blow.findings_path) });
    o.push({ label: 'Open the hand-off page (copy or download)', icon: 'build', act: () => openFinalHandoff() }, newPlan, menuOpt);
    return o;
  }
  if (s.combine.status === 'done') {
    return [
      { label: 'Blow it up, price first (recommended)', icon: 'boom', hint: 'Other models attack the Ultimate; the leader rules on every finding', act: act1({ type: 'prepare_blow' }) },
      { label: 'Build it with your coding agent (Ultimate)', icon: 'build', act: () => openFinalHandoff() },
      { label: 'Read the Ultimate', icon: 'book', act: () => openDoc(modeWords('Ultimate PRD'), s.combine.path) },
      newPlan, menuOpt,
    ];
  }
  if (s.combine.status === 'failed') {
    return [
      { label: 'Try the combine again, price first (recommended)', icon: 'retry', act: () => act(combineAction()).catch(() => {}) },
      ...(doneCount() ? [{ label: modeWords('Read a PRD'), icon: 'book', act: () => openFirstDone() }] : []), newPlan, menuOpt];
  }
  if (unlocked()) {
    const o = [{ label: modeWords('Combine into the Ultimate PRD, price first (recommended)'), icon: 'star', hint: 'One model reads every draft and writes the best single plan', act: () => act(combineAction()).catch(() => {}) }];
    members().forEach((m, i) => { if (m.writer.status === 'failed') o.push(retryOpt(i, ' first, price shown first')); });
    o.push({ label: modeWords('Read a PRD'), icon: 'book', act: () => openFirstDone() }, newPlan, menuOpt);
    return o;
  }
  // Writers still working, or a writer failed while others run.
  const failed = members().findIndex((m) => m.writer.status === 'failed');
  if (failed >= 0 && !members().some((m) => live(m.writer))) {
    return [{ ...retryOpt(failed), label: `Retry ${display(members()[failed].nick)} (recommended)` }, newPlan, menuOpt];
  }
  return [];
}

/** The idea as a heading: markdown code ticks removed. */
const plainIdea = (t) => String(t || '').replace(/`/g, '');

function openDoc(title, path) { openReader(title, relPath(path) || path); }
function openFirstDone() {
  const i = members().findIndex((m) => m.writer.status === 'done');
  const m = members()[i];
  if (m) openDoc(modeWords(`${display(m.nick)}'s PRD`), m.writer.path);
}
function openFinalHandoff() {
  const s = store.state;
  const path = s.blow.v2_path || s.combine.path;
  if (path) openHandoff('Build it with your coding agent', relPath(path) || path);
}

// ---------------------------------------------------------------- the run view

export function mount(name) {
  if (name === 'reader') return readerView();
  if (name === 'handoff') return handoffView();
  return runView();
}

function runView() {
  const root = h('section', { class: 'screen wide' });
  let battle = null;
  let panelKey = '';
  let consent = null;
  let lastCombine = 'idle';
  let lastBlow = 'idle';
  let lastAttack = false;
  let shownTab = -1;
  let finaleShown = false;
  let confirming = null; // 'menu' or 'plan' while the "leave this run?" question is open
  let fitKey = '';
  let ask = null; // the question steps, kept across repaints
  let askSeen = ''; // the questions already given focus
  let lastAsk = '';
  const askBox = () => {
    if (ask?.sig !== askSig()) ask = createAsk();
    return ask;
  };
  const answering = () => askState() === 'waiting' && ui.tab === combineTab() && ask;

  /** Leave the run. Drafts that were never combined are kept in Saved, but a stray key must not throw them off screen without asking. */
  const unfinished = () => { const s = store.state; return !runBusy() && members().some((m) => m.writer.status === 'done') && s.combine.status === 'idle'; };
  const doLeave = (where) => { confirming = null; act({ type: 'reset' }).then(() => go(where)).catch(() => {}); };
  root_.openAsk = () => { selectTab(combineTab()); ask?.focus(true); };
  root_.leave = (where) => {
    if (unfinished()) { confirming = where; paint(); const l = root.querySelector('.leave-ask .opt[data-selected=true]'); l && l.focus({ preventScroll: true }); return; }
    doLeave(where);
  };

  // The head is built once and never moved, so the milestone zone inside it keeps its animation while the page repaints.
  const zone = h('div', { class: 'fx-zone', 'aria-live': 'off' });
  const headText = h('div', { class: 'run-head' });
  const headWrap = h('div', { class: 'run-head-grid' }, headText, zone);
  setFxZone(zone);
  const rail = createRail((i) => selectTab(i, true));
  function head() {
    const s = store.state;
    const sp = (st) => (st.cost_micros || 0) + (st.banked_micros || 0);
    const total = s.earlier_micros + members().reduce((a, m) => a + sp(m.writer) + sp(m.attack), 0) + sp(s.combine) + sp(s.blow.rule) + (s.ask_micros || 0);
    return [
      h('h1', { class: 'idea', title: plainIdea(s.idea) }, plainIdea(s.idea) || 'Your plan'),
      h('div', { class: 'meta' },
        h('span', null, icon('coin'), `Spent on this run: ${money(total)}`),
        s.from_disk ? h('span', { class: 'chip' }, 'Opened from disk') : null,
        s.folder && relPath(s.folder) ? h('span', { class: 'dim' }, icon('folder'), relPath(s.folder)) : null,
        isLocal() && s.folder ? button({ label: 'Open folder', icon: 'external', onclick: () => api('/api/open-folder', { method: 'POST', body: { path: relPath(s.folder) } }).then((r) => toast(r.message || 'Opened.')).catch((e) => toast(e.message, 'error')) }) : null,
        s.yolo.run ? h('span', { class: 'chip running' }, icon('bolt'), 'YOLO is approving prices for this run') : null,
        s.yolo.paused ? h('span', { class: 'chip failed' }, 'YOLO paused') : null),
      s.notice && !(s.seat_recovery || []).some((p) => p.detail && s.notice.includes(p.detail)) ? h('p', { class: 'notice', role: 'status', 'data-kind': /stopped|cannot|fail/i.test(s.notice) ? 'warn' : 'info' }, s.notice) : null,
      ...(s.seat_recovery || []).map(seatRecovery),
      s.pack ? packLine(s.pack) : null];
  }
  function packLine(p) {
    const s = store.state;
    if (s.mode === 'design' && !p.files) {
      const url = (s.idea || '').replace(/^Design review of\s+/i, '');
      return h('p', { class: 'dim packline' }, icon('design'), url ? `Reviewing the page ${url}` : 'Reviewing a page');
    }
    return h('p', { class: 'dim packline' }, icon('folder'), `${p.name}: ${p.files.toLocaleString()} files read, ${p.skipped} skipped, ${p.lines.toLocaleString()} lines, about ${p.tokens_about} tokens`);
  }

  function tabs() {
    const s = store.state;
    const items = [
      ...members().map((m, i) => ({ label: display(m.nick), stage: m.writer, sig: i })),
      { label: 'Ultimate', stage: s.combine, icon: 'star' },
      { label: 'Blow it up', stage: s.blow.rule, icon: 'boom' },
    ];
    const list = h('div', { class: 'tabs', role: 'tablist', 'aria-label': 'Writers and results' });
    const btns = items.map((it, i) => {
      const asking = i === combineTab() ? askState() : '';
      const locked = (i === combineTab() && s.combine.status === 'idle' && !unlocked()) || (i === blowTab() && s.combine.status !== 'done' && s.blow.rule.status === 'idle');
      const b = h('button', { type: 'button', role: 'tab', id: `tab-${i}`, class: 'tab' + (locked ? ' locked' : ''), 'aria-selected': String(i === ui.tab), 'aria-controls': 'tabpanel', tabindex: i === ui.tab ? '0' : '-1', 'data-tab': i, 'data-live': live(it.stage) && it.stage.status !== 'pricing' ? 'true' : undefined, style: it.sig !== undefined ? `--sig:${sigMark(it.sig)}` : undefined,
        onclick: () => selectTab(i) },
      it.sig !== undefined ? h('span', { class: 'swatch', style: `--sig:${sigMark(it.sig)}`, 'aria-hidden': 'true' }) : icon(it.icon),
      h('span', { class: 'tab-label' }, it.label),
      asking === 'waiting' ? h('span', { class: 'mk ask-mark' }, icon('alert'), h('span', { class: 'sr-only' }, ' waiting for your answers'))
        : asking === 'running' ? h('span', { class: 'mk' }, h('span', { class: 'spin', 'aria-hidden': 'true' }), h('span', { class: 'sr-only' }, ' finding disagreements')) : mark(it.stage),
      locked ? h('span', { class: 'sr-only' }, '(locked)') : null);
      return b;
    });
    list.append(...btns);
    list.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowRight') { e.preventDefault(); selectTab((ui.tab + 1) % tabCount(), true); }
      else if (e.key === 'ArrowLeft') { e.preventDefault(); selectTab((ui.tab + tabCount() - 1) % tabCount(), true); }
      else if (e.key === 'Home') { e.preventDefault(); selectTab(0, true); }
      else if (e.key === 'End') { e.preventDefault(); selectTab(tabCount() - 1, true); }
    });
    return list;
  }
  /** Hint at more tabs off the edge with a soft fade on the side that has them. */
  function fadeEdges(strip) {
    const max = strip.scrollWidth - strip.clientWidth;
    strip.classList.toggle('fade-l', strip.scrollLeft > 4);
    strip.classList.toggle('fade-r', strip.scrollLeft < max - 4);
  }
  function selectTab(i, focus) {
    ui.tab = i;
    paint();
    if (focus) root.querySelector(`#tab-${i}`)?.focus();
  }

  function tabPanel() {
    const s = store.state;
    const panel = h('div', { class: 'tabpanel', id: 'tabpanel', role: 'tabpanel', 'aria-labelledby': `tab-${ui.tab}` });
    const shown = ui.tab < members().length ? members()[ui.tab].writer : ui.tab === combineTab() ? s.combine : null;
    if (shown && live(shown) && shown.status !== 'pricing') { panel.dataset.alive = 'true'; panel.style.setProperty('--sig', ui.tab < members().length ? sigMark(ui.tab) : 'var(--accent-text)'); }
    if (ui.tab < members().length) panel.append(...writerPanel(ui.tab));
    else if (ui.tab === combineTab()) panel.append(...combinePanel(askBox));
    else {
      if (!battle) battle = createBattle();
      setBattle(battle);
      panel.append(battle.el);
      if (s.blow.rule.status === 'idle' && s.combine.status !== 'done') panel.prepend(h('p', { class: 'lead' }, modeWords('Blow it up needs the Ultimate PRD first. Finish the writers, then combine them.')));
    }
    return panel;
  }

  function leaveBox() {
    const where = confirming;
    const list = optionList({ label: 'Leave this run?', selected: 1, items: [
      { label: 'Leave this run (it stays in Saved)', icon: 'back', act: () => doLeave(where) },
      { label: 'Stay (recommended)', icon: 'check', act: () => { confirming = null; paint(); const t = root.querySelector('.tabs [aria-selected=true]'); t && t.focus({ preventScroll: true }); } },
    ] });
    root.leaveList = list;
    return h('aside', { class: 'next decision leave-ask', role: 'group', 'aria-label': 'Leave this run?' },
      h('h2', { class: 'next-title' }, 'Leave this run?'),
      h('p', { class: 'help' }, `The ${doneCount()} finished draft${doneCount() === 1 ? '' : 's'} stay in Saved, but they are not combined yet.`), list);
  }

  function nextBox() {
    if ((store.state.seat_recovery || []).length) return null;
    if (confirming && unfinished()) return leaveBox();
    confirming = null;
    const opts = nextOptions();
    const s = store.state;
    if (opts.length === 0) {
      if (!runBusy()) return null;
      const w = members().filter((m) => live(m.writer)).length;
      const text = askState() === 'waiting' ? '' : askState() === 'running' ? 'The Squad Leader is reading the drafts for disagreements, about 30 seconds. You can read the finished drafts while you wait.'
        : live(s.blow.rule) || members().some((m) => live(m.attack)) ? 'Blow it up is running. The attackers go first, then the leader rules on every finding. This usually takes 5 to 10 minutes.'
        : live(s.combine) ? modeWords('The Ultimate PRD is being written. This usually takes 3 to 10 minutes. You can read the finished drafts while you wait.')
          : w ? `${w} writer${w === 1 ? ' is' : 's are'} still working, usually ${s.mode === 'review' ? '3 to 7' : '1 to 4'} minutes. Open a tab to watch one, or read a finished draft. When they are in, you can combine them.`
            : 'Working. Nothing needs your answer right now.';
      if (!text || (askState() && ui.tab === combineTab())) return null; // the panel already says it
      return h('aside', { class: 'next compact', role: 'status' }, h('h2', { class: 'next-title' }, 'Next'), h('p', null, text));
    }
    const list = optionList({ label: 'Next', items: opts, selected: 0 });
    root.nextList = list;
    return h('aside', { class: 'next decision', 'aria-label': 'Next steps' }, h('h2', { class: 'next-title' }, 'Next'), h('p', { class: 'help kbd-hint' }, 'Press a number, or Enter for the first choice.'), list);
  }

  function finale() {
    const s = store.state;
    const b = s.blow;
    const t = b.tally;
    const path = b.v2_path || s.combine.path;
    const box = h('section', { class: 'card finale', 'aria-labelledby': 'finale-title' },
      h('h2', { id: 'finale-title' }, icon('trophy'), 'Your plan is ready'),
      t ? h('p', { class: 'lead' }, `${t.found} finding${t.found === 1 ? '' : 's'}: ${t.accepted} accepted, ${t.rejected} rejected${t.merged ? `, ${t.merged} merged` : ''}. ${b.v2 ? `${t.patched} section${t.patched === 1 ? '' : 's'} of v2 changed.` : 'No section needed changing, so v1 stays.'}` ) : null,
      b.kept_v1 ? h('p', { class: 'warn' }, b.kept_v1) : null);
    const prompt = h('pre', { class: 'stream small', tabindex: '0', 'aria-label': 'The hand-off prompt' }, 'Loading the prompt…');
    const status = h('p', { class: 'help', role: 'status' });
    let promptText = '';
    if (path) {
      api('/api/handoff?path=' + encodeURIComponent(relPath(path) || path)).then((r) => { promptText = r.prompt; prompt.textContent = r.prompt; }).catch((e) => { prompt.textContent = e.message; });
    }
    const copy = button({ label: 'Copy the prompt', kind: 'ghost', icon: 'copy', key: 'c', onclick: async () => {
      if (!promptText) { toast('The prompt is still loading. Try again in a second.'); return; }
      const ok = await copyText(promptText);
      status.textContent = ok ? 'Copied. Paste it into Claude Code, Codex or Cursor in an empty folder.' : 'Your browser blocked copying. Select the text above and copy it by hand.';
      toast(ok ? 'Prompt copied. Paste it into your coding agent.' : 'Your browser blocked copying. Select the text and copy it by hand.', ok ? 'info' : 'error');
      if (ok) announce('Prompt copied to the clipboard.');
    } });
    box.append(
      h('h3', null, 'Build it with your coding agent'),
      h('p', { class: 'help' }, 'Paste this prompt into your coding agent. It points at the saved plan and tells the agent to build it phase by phase.'),
      prompt, h('div', { class: 'row' }, copy,
        b.v2_path ? button({ label: 'Read v2', icon: 'book', onclick: () => openDoc('Ultimate v2', b.v2_path) }) : button({ label: 'Read the Ultimate', icon: 'book', onclick: () => openDoc(modeWords('Ultimate PRD'), s.combine.path) }),
        b.findings_path ? button({ label: 'Read findings', icon: 'book', onclick: () => openDoc('Findings', b.findings_path) }) : null,
        button({ label: 'New plan', icon: 'idea', onclick: async () => { try { await act({ type: 'reset' }); go('plan'); } catch { /* shown */ } } })),
      status);
    box.copyNow = () => copy.click();
    return box;
  }

  function paint() {
    const s = store.state;
    liveEls.clear();
    root.fit = null; root.nextList = null; root.leaveList = null; root_.finaleEl = null;
    // The battle follows the run even while another tab is open, so nothing replays when you come back.
    if (!battle && (s.blow.rule.status !== 'idle' || members().some((m) => m.attack.status !== 'idle'))) { battle = createBattle(); setBattle(battle); }
    if (battle) battle.update(s);
    rail.sync(s);
    gpuBusy(members().filter((m) => working(m.writer) || working(m.attack)).length + (working(s.combine) ? 1 : 0) + (working(s.blow.rule) ? 1 : 0) + (askState() === 'running' ? 1 : 0));
    let body;
    let key;
    if (s.quote && s.quote.scope === 'run') {
      key = 'quote:' + s.quote.key.seq;
      if (panelKey !== key) { consent = consentPanel(s.quote); panelKey = key; }
      body = [consent.el];
    } else if (s.fit) {
      key = 'fit:' + s.generation;
      body = [(root.fit = fitPanel(s.fit)).el];
    } else if (s.pricing && !members().some((m) => live(m.writer)) && !live(s.combine) && !live(s.blow.rule)) {
      key = 'pricing';
      body = [pricingPanel()];
    } else {
      key = 'tabs';
      const showFinale = blowDone() && !ui.finaleClosed;
      const nextEl = nextBox();
      const decision = nextEl && nextEl.classList.contains('decision');
      // A decision goes above the documents so it is never below the fold; a status line stays below them.
      body = [decision ? nextEl : null, tabs(), tabPanel(), showFinale ? (root_.finaleEl = finale()) : null, decision ? null : nextEl];
    }
    panelKey = key;
    const oldStrip = root.querySelector('.tabs');
    const keepScroll = oldStrip ? oldStrip.scrollLeft : 0;
    zone.hidden = (s.seat_recovery || []).length > 0;
    headText.replaceChildren(...head().filter(Boolean));
    if (root.firstChild !== headWrap) root.prepend(headWrap);
    if (headWrap.nextSibling !== rail.el) headWrap.after(rail.el);
    while (rail.el.nextSibling) rail.el.nextSibling.remove();
    root.append(...body.filter(Boolean));
    if (battle && ui.tab === blowTab()) battle.pinLog();
    const sel = root.querySelector('.tabs [aria-selected=true]');
    const strip = sel && sel.parentElement;
    if (strip) {
      // The strip is rebuilt on every repaint: keep where it was scrolled, and bring the selected tab into view
      // whenever the selection changed (a click, the arrow keys, or an automatic switch to Ultimate or Blow it up).
      strip.scrollLeft = keepScroll;
      if (shownTab !== ui.tab) {
        const r = sel.getBoundingClientRect(); const sr = strip.getBoundingClientRect();
        if (r.left < sr.left) strip.scrollLeft -= sr.left - r.left + 28;
        else if (r.right > sr.right) strip.scrollLeft += r.right - sr.right + 28;
        shownTab = ui.tab;
      }
      fadeEdges(strip);
      strip.addEventListener('scroll', () => fadeEdges(strip), { passive: true });
    }
    const f = root.querySelector('.fit-focus');
    if (f) f.focus();
    // The fit check opens with its recommended choice focused, so Enter works at once.
    if (s.fit && root.fit && fitKey !== key) { fitKey = key; root.fit.focus(); }
    else if (!s.fit) fitKey = '';
  }

  const focusFirst = () => {
    const s = store.state;
    if (s.quote && s.quote.scope === 'run' && consent) { consent.focus(); return; }
    if (s.fit && root.fit) { root.fit.focus(); return; }
    if (root.leaveList) { root.leaveList.focusSelected(); return; }
    const recovery = root.querySelector('[aria-label="CLI seat recovery"] [role="list"]');
    if (recovery) { recovery.focusSelected(); return; }
    if (answering()) { ask.focus(); return; }
    const el = root.nextList || root.querySelector('[role=tab][aria-selected=true]');
    el && (el.focusSelected ? el.focusSelected() : el.focus({ preventScroll: true }));
  };

  function autoTab(s) {
    // Follow the action, as the terminal does: the combine tab when it starts, the blow tab when Blow it up starts.
    if (lastCombine !== 'running' && s.combine.status === 'running') ui.tab = combineTab();
    const asking = askState();
    if (asking && asking !== lastAsk) ui.tab = combineTab();
    lastAsk = asking;
    // The attackers go first: show the fight from the first attacker on, not only once the leader starts ruling.
    const attacking = members().some((m) => m.attack.status === 'running' || m.attack.status === 'repairing');
    if ((!lastAttack && attacking) || (lastBlow !== 'running' && s.blow.rule.status === 'running')) ui.tab = blowTab();
    lastAttack = attacking;
    if (lastBlow !== 'done' && s.blow.rule.status === 'done') { ui.tab = blowTab(); ui.finaleClosed = false; }
    lastCombine = s.combine.status;
    lastBlow = s.blow.rule.status;
  }

  return {
    el: root,
    focus: focusFirst,
    update(s) {
      autoTab(s);
      const inAsk = ask && ask.el.contains(document.activeElement) ? document.activeElement : null;
      const before = document.activeElement && root.contains(document.activeElement) ? document.activeElement.id || document.activeElement.className : null;
      const typing = document.activeElement && document.activeElement.tagName === 'INPUT';
      if (typing && root.fit && s.fit) return; // never rebuild while someone types a path
      paint();
      // New questions take focus once (they arrive while the person waits, or come back after a reload).
      if (askState() !== 'waiting') { if (ask && !askState()) ask = null; }
      else if (ask && ui.tab === combineTab() && askSeen !== ask.sig && !s.quote && !document.querySelector('dialog[open]')) {
        askSeen = ask.sig;
        ask.focus(true);
        burstTab(combineTab());
        return;
      }
      if (inAsk && inAsk.isConnected) { inAsk.focus({ preventScroll: true }); return; }
      if (before && !root.contains(document.activeElement)) { const re = before.startsWith && before.startsWith('tab-') ? root.querySelector('#' + before) : null; if (re) re.focus({ preventScroll: true }); else focusFirst(); }
    },
    delta(d) { queueLive(); rail.delta(d); },
    event(name) {
      if (name === 'stage' || name === 'blow') battle && battle.refresh && battle.refresh();
    },
    dispose() { rail.dispose(); gpuBusy(0); setBattle(null); setFxZone(null); liveEls.clear(); root_.leave = null; root_.openAsk = null; },
    keys: [
      ['Left, Right', 'Switch tab'], ['Enter', 'Take the first Next choice'], ['1 to 9', 'Pick a Next choice'], ['d', 'Show or hide thinking'], ['p', 'Show or hide the prompt'],
      ['o', 'Read the document on this tab'], ['r', 'Retry a failed writer'], ['a', 'Open the hand-off prompt'], ['f', 'Read the findings'], ['v', 'Battle camera on or off'], ['c', 'Copy the hand-off prompt when the plan is ready'], ['n', 'Start a new plan'], ['x', 'Pause YOLO'],
      ['u', 'Use all recommended answers (while questions are open)'],
    ],
    onKey(e) {
      const s = store.state;
      if (s.quote && s.quote.scope === 'run') return consent && consent.onKey ? consent.onKey(e) : false;
      if (s.fit) return root.fit && root.fit.onKey ? root.fit.onKey(e) : false;
      if ((s.seat_recovery || []).length) {
        const list = root.querySelector('[aria-label="CLI seat recovery"] [role="list"]');
        if (/^[1-9]$/.test(e.key)) { list?.pick(+e.key - 1); return true; }
        if (e.key === 'Enter' && !e.repeat && document.activeElement === document.body) { list?.pick(0); return true; }
      }
      if (confirming) { if (/^[12]$/.test(e.key) && root.leaveList) { root.leaveList.pick(+e.key - 1); return true; } return e.key === 'Enter' && document.activeElement === document.body; }
      if (answering()) {
        const onBody = document.activeElement === document.body;
        if (e.key === 'Enter' && onBody) { if (!e.repeat) ask.next(); return true; }
        if (e.key === 'u') { ask.useRecommended(); return true; }
        if (/^[1-9]$/.test(e.key)) { ask.pick(+e.key - 1); return true; }
      }
      if (e.key === 'ArrowRight') { selectTab((ui.tab + 1) % tabCount(), true); return true; }
      if (e.key === 'ArrowLeft') { selectTab((ui.tab + tabCount() - 1) % tabCount(), true); return true; }
      if (e.key === 'Enter' && !e.repeat && document.activeElement === document.body) { const o = nextOptions(); if (o[0] && !o[0].disabled) { o[0].act(); return true; } }
      if (/^[1-9]$/.test(e.key)) { const o = nextOptions()[+e.key - 1]; if (o && !o.disabled) { o.act(); return true; } return false; }
      switch (e.key) {
        case 'd': ui.details = !ui.details; paint(); return true;
        case 'p': ui.prompt = !ui.prompt; paint(); return true;
        case 'c': if (root_.finaleEl) { root_.finaleEl.copyNow(); return true; } return false;
        case 'v': ui.camera = !ui.camera; battle && battle.setCamera(ui.camera); toast(`Battle camera ${ui.camera ? 'on' : 'off'}.`); return true;
        case 'o': {
          if (ui.tab < members().length) { const m = members()[ui.tab]; if (m.writer.path) openDoc(modeWords(`${display(m.nick)}'s PRD`), m.writer.path); }
          else if (ui.tab === combineTab() && s.combine.path) openDoc(modeWords('Ultimate PRD'), s.combine.path);
          else if (ui.tab === blowTab() && (s.blow.v2_path || s.combine.path)) openDoc(s.blow.v2_path ? 'Ultimate v2' : modeWords('Ultimate PRD'), s.blow.v2_path || s.combine.path);
          return true;
        }
        case 'r': { const i = members()[ui.tab]?.writer.status === 'failed' ? ui.tab : members().findIndex((m) => m.writer.status === 'failed'); if (i >= 0 && !runBusy()) act({ type: 'prepare_retry', index: i }).catch(() => {}); return true; }
        case 'f': if (s.blow.findings_path) { openDoc('Findings', s.blow.findings_path); return true; } return false;
        case 'a': { const p = s.blow.v2_path || s.combine.path; if (p) { openHandoff('Build it with your coding agent', relPath(p) || p); return true; } return false; }
        case 'n': if (!runBusy()) { root_.leave('plan'); return true; } return false;
        case 'x': if (s.yolo.run) { act({ type: 'yolo_pause' }).catch(() => {}); return true; } return false;
        default: return false;
      }
    },
    back() {
      const s = store.state;
      if (s.quote && s.quote.scope === 'run' && consent) { consent.decline(); return true; }
      if ((s.seat_recovery || []).length) {
        const problem = s.seat_recovery[0];
        act({ type:'seat_recover', seat:problem.seat, action:'back' }).catch(() => {});
        return true;
      }
      if (confirming) { confirming = null; paint(); return true; }
      if (s.fit) { doLeave('menu'); return true; }
      if (answering() && ask.previous()) return true;
      if (!runBusy()) { root_.leave('menu'); return true; }
      return false;
    },
  };
}

// ---------------------------------------------------------------- the reader

function readerView() {
  const r = ui.reader;
  const docs = r.docs || [{ label: r.title, path: r.path }];
  let at = Math.max(0, docs.findIndex((d) => d.path === r.path));
  const body = h('article', { class: 'reader', tabindex: '0', id: 'reader-body', 'aria-labelledby': 'reader-title' });
  const title = h('h1', { id: 'reader-title' }, r.title);
  const load = async () => {
    body.replaceChildren(spinner('Opening the document'));
    try {
      const d = await api('/api/doc?path=' + encodeURIComponent(relPath(docs[at].path) || docs[at].path));
      setServerHtml(body, d.html);
      demoteHeadings(body);
    } catch (e) { body.replaceChildren(h('p', { class: 'error', role: 'alert' }, e.message)); }
  };
  const tabsEl = docs.length > 1 ? h('div', { class: 'tabs', role: 'tablist', 'aria-label': 'Documents' }, ...docs.map((d, i) => h('button', { type: 'button', role: 'tab', class: 'tab', 'aria-selected': String(i === at), onclick: () => { at = i; [...tabsEl.children].forEach((b, j) => b.setAttribute('aria-selected', String(j === i))); load(); } }, h('span', { class: 'tab-label' }, d.label)))) : null;
  const isPlan = /ultimate|v2/i.test(r.path || '') || /Ultimate/.test(r.title);
  const el = h('section', { class: 'screen reader-screen' },
    h('div', { class: 'row between' }, button({ label: 'Back', icon: 'back', key: 'Esc', onclick: () => closeOverlay() }),
      isPlan ? button({ label: 'Build it with your coding agent', icon: 'build', key: 'a', onclick: () => openHandoff('Build it with your coding agent', relPath(docs[at].path) || docs[at].path) }) : null),
    title, tabsEl, body);
  load();
  return {
    el, focus: () => body.focus({ preventScroll: true }),
    back: () => { closeOverlay(); return true; },
    keys: [['j, k', 'Scroll'], ['g, G', 'Top, bottom'], ['a', 'Hand-off prompt'], ['Esc', 'Back']],
    onKey(e) {
      const step = 80;
      if (e.key === 'j') { window.scrollBy(0, step); return true; }
      if (e.key === 'k') { window.scrollBy(0, -step); return true; }
      if (e.key === 'g') { window.scrollTo(0, 0); return true; }
      if (e.key === 'G') { window.scrollTo(0, document.body.scrollHeight); return true; }
      if (e.key === 'a' && isPlan) { openHandoff('Build it with your coding agent', relPath(docs[at].path) || docs[at].path); return true; }
      return false;
    },
  };
}

// ---------------------------------------------------------------- the hand-off panel

function handoffView() {
  const hf = ui.handoff;
  const pre = h('pre', { class: 'stream', tabindex: '0', id: 'handoff-text', 'aria-label': 'The hand-off prompt' }, 'Loading the prompt…');
  const status = h('p', { class: 'help', role: 'status' });
  let text = '';
  api('/api/handoff?path=' + encodeURIComponent(hf.path)).then((r) => { text = r.prompt; pre.textContent = r.prompt; }).catch((e) => { pre.textContent = e.message; });
  const copy = async () => {
    if (!text) return;
    const ok = await copyText(text);
    status.textContent = ok ? 'Copied. Paste it into Claude Code, Codex or Cursor in an empty folder.' : 'Your browser blocked copying. Select the text above and copy it by hand.';
    toast(ok ? 'Prompt copied. Paste it into your coding agent.' : 'Your browser blocked copying. Select the text and copy it by hand.', ok ? 'info' : 'error');
    if (ok) announce('Prompt copied to the clipboard.');
  };
  const download = () => {
    if (!text) return;
    const url = URL.createObjectURL(new Blob([text], { type: 'text/markdown' }));
    const a = h('a', { href: url, download: 'agent-prompt.md' });
    document.body.appendChild(a); a.click(); a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 2000);
  };
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, hf.title),
    h('p', { class: 'lead' }, 'A ready-to-paste prompt for Claude Code, Codex or Cursor. It names the saved plan and asks the agent to build it phase by phase.'),
    h('div', { class: 'row' }, button({ label: 'Copy the prompt (recommended)', kind: 'primary', icon: 'copy', key: 'c', onclick: copy }), button({ label: 'Download as a file', icon: 'save', key: 's', onclick: download }),
      isLocal() && store.state.folder ? button({ label: 'Open folder', icon: 'external', key: 'o', onclick: () => api('/api/open-folder', { method: 'POST', body: { path: relPath(store.state.folder) } }).then((r) => toast(r.message || 'Opened.')).catch((e) => toast(e.message, 'error')) }) : null,
      button({ label: 'Back', icon: 'back', key: 'Esc', onclick: () => closeOverlay() })),
    status,
    pre);
  return {
    el, focus: () => el.querySelector('.btn.primary').focus(),
    back: () => { closeOverlay(); return true; },
    keys: [['c', 'Copy the prompt'], ['s', 'Download it'], ['o', 'Open the folder'], ['Esc', 'Back']],
    onKey(e) {
      if (e.key === 'c') { copy(); return true; }
      if (e.key === 's') { download(); return true; }
      return false;
    },
  };
}
