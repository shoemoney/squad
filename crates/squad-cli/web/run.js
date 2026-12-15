// The run screens: price and fit panels, writer tabs with live streams, the combine, Blow it up,
// the finale with the hand-off prompt, and the reader. Streaming text is shown with textContent;
// finished documents are the server's own rendered Markdown.
import { store, ui, api, act, go, openReader, openHandoff, closeOverlay, isLocal, stageOf } from './core.js';
import { h, button, optionList, toast, money, display, spinner, setServerHtml, relPath, copyText, chars, announce, demoteHeadings } from './ui.js';
import { icon } from './icons.js';
import { pricingPanel, consentPanel, fitPanel, seatRecovery } from './views.js';
import { createBattle, createRail, setBattle, signature, sigMark, clockText, setFxZone } from './fx.js';
import { gpuBusy } from './gpu.js';

const root_ = { finaleEl: null }; // the finale card on screen, so the Next list can copy from it

// ---------------------------------------------------------------- derived facts

const members = () => store.state.members;
const doneCount = () => members().filter((m) => m.writer.status === 'done').length;
const settled = (st) => st.status === 'done' || st.status === 'failed';
const working = (st) => st.status === 'running' || st.status === 'repairing'; // a price check is not a call in flight
const live = (st) => ['pricing', 'running', 'repairing'].includes(st.status);
const unlocked = () => doneCount() >= 2 && members().every((m) => settled(m.writer));
const blowBusy = () => live(store.state.blow.rule) || members().some((m) => live(m.attack));
const runBusy = () => {
  const s = store.state;
  return members().some((m) => live(m.writer) || live(m.attack)) || live(s.combine) || live(s.blow.rule) || !!s.pricing || !!s.quote;
};
const combineTab = () => members().length;
const blowTab = () => members().length + 1;
const tabCount = () => members().length + 2;
const blowDone = () => store.state.blow.rule.status === 'done';

function statusWord(st) {
  return { idle: 'waiting', pricing: 'pricing', running: 'writing', repairing: 'repairing', done: 'done', failed: 'failed' }[st.status] || st.status;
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
        h('p', { class: 'dim' }, `${p.label} to ${p.model.replace(/^~/, '')}`),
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
    w.status === 'failed' && !(store.state.seat_recovery || []).length && !blowBusy() ? button({ label: 'Retry', icon: 'retry', key: 'r', onclick: () => act({ type: 'prepare_retry', index: i }).catch(() => {}) }) : null);
  return [head, ...stageBody(w, `member:${i}`, `${display(m.nick)}'s PRD`)];
}

function combinePanel() {
  const s = store.state;
  const c = s.combine;
  const head = h('div', { class: 'panel-head' }, icon('star'), h('h2', null, 'Ultimate PRD'), h('span', { class: `chip ${c.status}` }, { idle: 'not started', pricing: 'pricing', running: 'combining', repairing: 'repairing', done: 'done', failed: 'failed' }[c.status] || c.status), c.cost_micros ? h('span', { class: 'dim' }, money(c.cost_micros)) : null);
  if (c.status === 'idle') {
    return [head, h('p', { class: 'lead' }, unlocked() ? 'Every writer is in. Combine them into one Ultimate PRD. You see the price first.' : 'The Ultimate PRD unlocks when every writer has finished and at least two of them made a PRD.')];
  }
  return [head, ...stageBody(c, 'combine', 'The Ultimate PRD')];
}

// ---------------------------------------------------------------- next options

function nextOptions() {
  const s = store.state;
  if ((s.seat_recovery || []).length) return [];
  const act1 = (a) => () => act(a).catch(() => {});
  const menuOpt = { label: 'Back to the menu', icon: 'back', act: () => root_.leave && root_.leave('menu') };
  const newPlan = { label: 'New plan', icon: 'idea', act: () => (root_.leave ? root_.leave('plan') : null) };
  const retryOpt = (i, suffix = '') => ({ label: `Retry ${display(members()[i].nick)}${suffix}`, icon: 'retry', hint: 'Price shown first', act: act1({ type: 'prepare_retry', index: i }) });
  if (runBusy() && !s.fit) return [];
  const here = members()[ui.tab];
  if (here && here.writer.status === 'failed' && s.combine.status === 'idle' && !blowBusy()) {
    const alive = members().filter((m) => ['done', 'running', 'repairing'].includes(m.writer.status)).length;
    const without = { label: `Continue without ${display(here.nick)}`, icon: 'skip', act: act1({ type: 'prepare_combine' }), disabled: doneCount() < 2 };
    if (alive >= 2) return [{ ...without, label: without.label + ' (recommended)' }, retryOpt(ui.tab), newPlan, menuOpt];
    return [{ ...retryOpt(ui.tab), label: `Retry ${display(here.nick)} (recommended)` }, newPlan, menuOpt];
  }
  if (blowDone()) {
    const doc = s.blow.v2 ? 'v2' : 'Ultimate';
    const o = [{ label: `Copy the build prompt for ${doc} (recommended)`, icon: 'copy', hint: 'A ready-to-paste prompt for Claude Code, Codex or Cursor', act: () => (root_.finaleEl ? root_.finaleEl.copyNow() : openFinalHandoff()) }];
    if (s.blow.v2_path) o.push({ label: 'Read v2', icon: 'book', act: () => openDoc('Ultimate v2', s.blow.v2_path) });
    else if (s.combine.path) o.push({ label: 'Read the Ultimate', icon: 'book', act: () => openDoc('Ultimate PRD', s.combine.path) });
    if (s.blow.findings_path) o.push({ label: 'Read findings', icon: 'book', act: () => openDoc('Findings', s.blow.findings_path) });
    o.push({ label: 'Open the hand-off page (copy or download)', icon: 'build', act: () => openFinalHandoff() }, newPlan, menuOpt);
    return o;
  }
  if (s.combine.status === 'done') {
    return [
      { label: 'Blow it up, price first (recommended)', icon: 'boom', hint: 'Other models attack the Ultimate; the leader rules on every finding', act: act1({ type: 'prepare_blow' }) },
      { label: 'Build it with your coding agent (Ultimate)', icon: 'build', act: () => openFinalHandoff() },
      { label: 'Read the Ultimate', icon: 'book', act: () => openDoc('Ultimate PRD', s.combine.path) },
      newPlan, menuOpt,
    ];
  }
  if (s.combine.status === 'failed') {
    return [
      { label: 'Try the combine again, price first (recommended)', icon: 'retry', act: act1({ type: 'prepare_combine' }) },
      ...(doneCount() ? [{ label: 'Read a PRD', icon: 'book', act: () => openFirstDone() }] : []), newPlan, menuOpt];
  }
  if (unlocked()) {
    const o = [{ label: 'Combine into the Ultimate PRD, price first (recommended)', icon: 'star', hint: 'One model reads every draft and writes the best single plan', act: act1({ type: 'prepare_combine' }) }];
    members().forEach((m, i) => { if (m.writer.status === 'failed') o.push(retryOpt(i, ' first, price shown first')); });
    o.push({ label: 'Read a PRD', icon: 'book', act: () => openFirstDone() }, newPlan, menuOpt);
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
  if (m) openDoc(`${display(m.nick)}'s PRD`, m.writer.path);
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

  /** Leave the run. Drafts that were never combined are kept in Saved, but a stray key must not throw them off screen without asking. */
  const unfinished = () => { const s = store.state; return !runBusy() && members().some((m) => m.writer.status === 'done') && s.combine.status === 'idle'; };
  const doLeave = (where) => { confirming = null; act({ type: 'reset' }).then(() => go(where)).catch(() => {}); };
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
    const total = s.earlier_micros + members().reduce((a, m) => a + sp(m.writer) + sp(m.attack), 0) + sp(s.combine) + sp(s.blow.rule);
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
    return h('p', { class: 'dim packline' }, icon('folder'), `${p.name}: ${p.files.toLocaleString()} files read, ${p.skipped} skipped, ${p.lines.toLocaleString()} lines, about ${p.tokens.toLocaleString()} tokens`);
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
      const locked = (i === combineTab() && s.combine.status === 'idle' && !unlocked()) || (i === blowTab() && s.combine.status !== 'done' && s.blow.rule.status === 'idle');
      const b = h('button', { type: 'button', role: 'tab', id: `tab-${i}`, class: 'tab' + (locked ? ' locked' : ''), 'aria-selected': String(i === ui.tab), 'aria-controls': 'tabpanel', tabindex: i === ui.tab ? '0' : '-1', 'data-tab': i, 'data-live': live(it.stage) && it.stage.status !== 'pricing' ? 'true' : undefined, style: it.sig !== undefined ? `--sig:${sigMark(it.sig)}` : undefined,
        onclick: () => selectTab(i) },
      it.sig !== undefined ? h('span', { class: 'swatch', style: `--sig:${sigMark(it.sig)}`, 'aria-hidden': 'true' }) : icon(it.icon),
      h('span', { class: 'tab-label' }, it.label), mark(it.stage), locked ? h('span', { class: 'sr-only' }, '(locked)') : null);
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
    else if (ui.tab === combineTab()) panel.append(...combinePanel());
    else {
      if (!battle) battle = createBattle();
      setBattle(battle);
      panel.append(battle.el);
      if (s.blow.rule.status === 'idle' && s.combine.status !== 'done') panel.prepend(h('p', { class: 'lead' }, 'Blow it up needs the Ultimate PRD first. Finish the writers, then combine them.'));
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
      const text = live(s.blow.rule) || members().some((m) => live(m.attack)) ? 'Blow it up is running. The attackers go first, then the leader rules on every finding. This usually takes 5 to 10 minutes.'
        : live(s.combine) ? 'The Ultimate PRD is being written. This usually takes 3 to 10 minutes. You can read the finished drafts while you wait.'
          : w ? `${w} writer${w === 1 ? ' is' : 's are'} still working, usually 1 to 4 minutes. Open a tab to watch one, or read a finished draft. When they are in, you can combine them.`
            : 'Working. Nothing needs your answer right now.';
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
        b.v2_path ? button({ label: 'Read v2', icon: 'book', onclick: () => openDoc('Ultimate v2', b.v2_path) }) : button({ label: 'Read the Ultimate', icon: 'book', onclick: () => openDoc('Ultimate PRD', s.combine.path) }),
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
    gpuBusy(members().filter((m) => working(m.writer) || working(m.attack)).length + (working(s.combine) ? 1 : 0) + (working(s.blow.rule) ? 1 : 0));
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
    const el = root.nextList || root.querySelector('[role=tab][aria-selected=true]');
    el && (el.focusSelected ? el.focusSelected() : el.focus({ preventScroll: true }));
  };

  function autoTab(s) {
    // Follow the action, as the terminal does: the combine tab when it starts, the blow tab when Blow it up starts.
    if (lastCombine !== 'running' && s.combine.status === 'running') ui.tab = combineTab();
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
      const before = document.activeElement && root.contains(document.activeElement) ? document.activeElement.id || document.activeElement.className : null;
      const typing = document.activeElement && document.activeElement.tagName === 'INPUT';
      if (typing && root.fit) return; // never rebuild while someone types a path
      paint();
      if (before && !root.contains(document.activeElement)) { const re = before.startsWith && before.startsWith('tab-') ? root.querySelector('#' + before) : null; if (re) re.focus({ preventScroll: true }); else focusFirst(); }
    },
    delta(d) { queueLive(); rail.delta(d); },
    event(name) {
      if (name === 'stage' || name === 'blow') battle && battle.refresh && battle.refresh();
    },
    dispose() { rail.dispose(); gpuBusy(0); setBattle(null); setFxZone(null); liveEls.clear(); root_.leave = null; },
    keys: [
      ['Left, Right', 'Switch tab'], ['Enter', 'Take the first Next choice'], ['1 to 9', 'Pick a Next choice'], ['d', 'Show or hide thinking'], ['p', 'Show or hide the prompt'],
      ['o', 'Read the document on this tab'], ['r', 'Retry a failed writer'], ['a', 'Open the hand-off prompt'], ['f', 'Read the findings'], ['v', 'Battle camera on or off'], ['c', 'Copy the hand-off prompt when the plan is ready'], ['n', 'Start a new plan'], ['x', 'Pause YOLO'],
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
          if (ui.tab < members().length) { const m = members()[ui.tab]; if (m.writer.path) openDoc(`${display(m.nick)}'s PRD`, m.writer.path); }
          else if (ui.tab === combineTab() && s.combine.path) openDoc('Ultimate PRD', s.combine.path);
          else if (ui.tab === blowTab() && (s.blow.v2_path || s.combine.path)) openDoc(s.blow.v2_path ? 'Ultimate v2' : 'Ultimate PRD', s.blow.v2_path || s.combine.path);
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
