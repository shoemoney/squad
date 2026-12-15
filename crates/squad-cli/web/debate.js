// Debates: two models argue in rows of rounds, a judge weighs it without spoiling it, then the verdict is
// revealed beat by beat. Debate text is model text: it is shown with textContent only.
import { store, ui, api, act, go, openReader } from './core.js';
import { h, button, optionList, toast, display, spinner, relPath, money } from './ui.js';
import { icon } from './icons.js';
import { pricingPanel, consentPanel } from './views.js';
import { bindLive, clearLive, queueLive } from './run.js';
import { motion } from './ui.js';

const live = (st) => ['pricing', 'running', 'repairing'].includes(st.status);
const friendly = (id) => ({ 'cli:muse': 'Muse (Meta plan)', 'cli:claude': 'Claude Code (plan)', 'cli:codex': 'Codex (plan)' }[id] || (id || '').replace(/^~/, ''));

export function mount() {
  const root = h('section', { class: 'screen wide' });
  let consent = null;
  let panelKey = '';
  let recoveryKey = '';
  let recoveryAt = 0;
  const reveal = { at: 0, beat: 99, timer: 0, seenJudge: false, started: 0 };
  let peek = false;
  let saved = null;
  let wasDone = false;
  let askStop = false; // the "Stop the debate?" choices are open
  const pick = { list: null }; // the option list on screen, for the number keys and Enter

  function sideModel(side) {
    const d = store.state.debate;
    const turn = d.turns.find((t) => t.side === side && t.model);
    const setup = d.setup || {};
    return friendly(turn ? turn.model : d.seat_models?.[side.toLowerCase()] || (side === 'A' ? setup.a : setup.b));
  }

  function head() {
    const d = store.state.debate;
    const setup = d.setup || {};
    const pos = setup.positions || {};
    return h('div', { class: 'run-head' },
      h('h1', { class: 'idea' }, setup.prompt || 'Debate'),
      h('div', { class: 'sides' },
        h('p', null, h('strong', { class: 'sideA' }, 'Debater A'), ` defends: ${pos.a || ''}`, h('span', { class: 'dim' }, ` · ${sideModel('A')}`)),
        h('p', null, h('strong', { class: 'sideB' }, 'Debater B'), ` defends: ${pos.b || ''}`, h('span', { class: 'dim' }, ` · ${sideModel('B')}`)),
        h('p', { class: 'dim' }, `Judge: ${friendly(d.judge.model || (d.judge.status === 'done' ? setup.judge : d.seat_models?.judge || setup.judge))} · ${setup.rounds} round${setup.rounds === 1 ? '' : 's'}`)),
      store.state.notice ? h('p', { class: 'notice', role: 'status' }, store.state.notice) : null,
      store.state.debate.failure ? h('p', { class: 'error', role: 'alert' }, store.state.debate.failure) : null);
  }

  // The terminal's Esc choices: keep going, finish this turn and judge, or stop without a judge.
  function stopBox() {
    if (!askStop) {
      return h('div', { class: 'row' }, button({ label: 'Stop the debate…', icon: 'pause', onclick: () => { askStop = true; paint(); } }));
    }
    const close = () => { askStop = false; paint(); };
    const items = [
      { label: 'Keep going (recommended)', icon: 'back', act: close },
      { label: 'Finish this turn, then judge what exists', icon: 'scale', act: () => { askStop = false; act({ type: 'debate_decide', decision: 'end' }).catch(() => {}); } },
      { label: 'Stop without a judge and go back to the menu', icon: 'pause', act: async () => { askStop = false; try { await act({ type: 'debate_stop' }); await act({ type: 'reset' }); go('menu'); } catch { /* shown */ } } },
    ];
    const list = optionList({ label: 'Stop the debate? Every call already sent is paid for.', items });
    pick.list = list;
    setTimeout(() => list.focusSelected(), 0);
    return list;
  }

  function decisionBox(turn) {
    const items = [
      { label: 'Retry this turn (recommended)', icon: 'retry', act: () => act({ type: 'debate_decide', decision: 'retry' }).catch(() => {}) },
      ...(turn.can_fallback ? [{ label: 'Use the fallback model', icon: 'skip', act: () => act({ type: 'debate_decide', decision: 'fallback' }).catch(() => {}) }] : []),
      { label: 'End the debate here and judge what was said', icon: 'scale', act: () => act({ type: 'debate_decide', decision: 'end' }).catch(() => {}) },
    ];
    const list = optionList({ label: 'This turn failed. What next?', items });
    pick.list = list;
    return list;
  }

  function turnCard(side, round) {
    const d = store.state.debate;
    const t = d.turns.find((x) => x.side === side && x.round === round);
    const cls = `turn side${side}`;
    if (!t || t.status === 'idle') return h('article', { class: cls + ' waiting', 'aria-label': `Round ${round}, Debater ${side}, waiting` }, h('h3', null, `Round ${round}`), h('p', { class: 'dim' }, 'Waiting for its turn'));
    const kids = [h('h3', null, `Round ${round}`, h('span', { class: `chip ${t.status}` }, { running: 'arguing', repairing: 'repairing', done: 'done', failed: 'failed', pricing: 'starting' }[t.status] || t.status))];
    if (t.model) kids.push(h('p', { class: 'dim' }, friendly(t.model)));
    if (t.note) kids.push(h('p', { class: 'notice', role: 'status' }, t.note));
    if (t.via) kids.push(h('p', { class: 'notice' }, `Answering through ${friendly(t.via)}.`));
    if (t.status === 'failed') {
      kids.push(h('p', { class: 'error', role: 'alert' }, t.reason || 'This turn failed.'));
      if (d.status === 'running' && !d.recovery_pending) kids.push(decisionBox(t));
    }
    if (t.text || live(t)) {
      const box = h('div', { class: 'turn-text', tabindex: '0', 'aria-label': `Debater ${side}, round ${round}` });
      bindLive(box, `turn:${t.index}`, 'text');
      if (live(t) && !t.text) kids.push(h('p', { class: 'wait' }, spinner('Thinking')));
      kids.push(box);
    }
    return h('article', { class: cls }, ...kids);
  }

  function rounds() {
    const d = store.state.debate;
    const setup = d.setup || { rounds: 0 };
    const n = Math.max(setup.rounds || 0, ...d.turns.map((t) => t.round));
    const out = [];
    for (let r = 1; r <= n; r++) out.push(h('div', { class: 'round', role: 'group', 'aria-label': `Round ${r}` }, turnCard('A', r), turnCard('B', r)));
    return h('div', { class: 'rounds' }, ...out);
  }

  const BEATS = ['winner', 'scores', 'best', 'change', 'reason'];
  function judgeBox() {
    const d = store.state.debate;
    const j = d.judge;
    if (j.status === 'idle' && !d.verdict) return null;
    const box = h('section', { class: 'card judge', 'aria-labelledby': 'judge-title' }, h('h2', { id: 'judge-title' }, icon('scale'), 'The judge'));
    if (live(j)) {
      box.append(h('p', { class: 'lead' }, spinner('The judge is weighing the debate. The ruling stays hidden until it is done, so nothing is spoiled.')),
        button({ label: peek ? 'Hide the raw ruling' : 'Peek at the raw ruling (spoiler)', icon: 'eye', key: 't', onclick: () => { peek = !peek; paint(); } }));
      if (peek) { const pre = h('pre', { class: 'stream small', tabindex: '0' }); bindLive(pre, 'judge', 'text'); box.append(pre); }
      return box;
    }
    if (j.status === 'failed') { box.append(h('p', { class: 'error', role: 'alert' }, j.reason || 'The judge failed.')); return box; }
    const v = d.verdict;
    if (!v) return box;
    const shown = reveal.beat;
    const win = v.winner === 'A' ? `Debater A wins (${sideModel('A')})` : v.winner === 'B' ? `Debater B wins (${sideModel('B')})` : v.winner === 'tie' ? 'The judge calls it a tie' : 'The judge’s answer could not be read';
    const parts = [];
    parts.push(h('p', { class: `winner ${v.winner === 'A' ? 'sideA' : v.winner === 'B' ? 'sideB' : ''}`, role: 'status' }, icon('trophy'), win));
    if (shown >= 1 && v.scores && v.scores.length) {
      parts.push(h('table', { class: 'prices scores' }, h('caption', null, 'Scores, 0 to 10 for each round'),
        h('thead', null, h('tr', null, h('th', null, 'Round'), h('th', { class: 'num' }, 'A'), h('th', { class: 'num' }, 'B'))),
        h('tbody', null, ...v.scores.map(([a, b], i) => h('tr', null, h('th', { scope: 'row' }, String(i + 1)), h('td', { class: 'num' }, String(a)), h('td', { class: 'num' }, String(b))))),
        h('tfoot', null, h('tr', null, h('th', { scope: 'row' }, 'Total'), h('td', { class: 'num' }, String(v.total_a)), h('td', { class: 'num' }, String(v.total_b))))));
    }
    if (shown >= 2) parts.push(h('div', { class: 'best' }, h('div', null, h('h3', null, 'Best argument from A'), h('p', null, v.best_a || 'None named.')), h('div', null, h('h3', null, 'Best argument from B'), h('p', null, v.best_b || 'None named.'))));
    if (shown >= 3 && v.change) parts.push(h('div', null, h('h3', null, 'What would change the outcome'), h('p', null, v.change)));
    if (shown >= 4 && v.reason) parts.push(h('div', null, h('h3', null, 'Why'), h('p', null, v.reason)));
    if (v.winner === 'unclear') parts.push(h('details', { class: 'fold' }, h('summary', null, 'The judge’s raw answer'), h('pre', { class: 'stream small' }, j.text || '')));
    if (shown < 4) parts.push(button({ label: 'Show everything now', icon: 'play', key: 'Enter', onclick: skipReveal }));
    box.append(...parts);
    return box;
  }

  function startReveal(v) {
    if (reveal.seenJudge) return;
    reveal.seenJudge = true;
    reveal.beat = motion.reduced ? 99 : 0;
    if (!motion.reduced) {
      reveal.timer = setInterval(() => {
        reveal.beat += 1;
        if (reveal.beat >= 4) clearInterval(reveal.timer);
        paint();
      }, 1100);
    }
  }
  function skipReveal() { clearInterval(reveal.timer); reveal.beat = 99; paint(); }

  function afterBox() {
    const d = store.state.debate;
    if (d.status !== 'finished' && d.status !== 'stopped') return null;
    const canSave = d.turns.some((t) => t.status === 'done');
    const items = [];
    if (canSave) items.push({ label: (saved ? 'Save the log again' : 'Save the log (recommended)'), icon: 'save', hint: 'Writes it under squad-debates', act: save });
    if (canSave && d.summary.status !== 'done') items.push({ label: 'Summarize (price shown first)', icon: 'list', hint: 'A research summary of what each side said', act: () => act({ type: 'debate_summary' }).catch(() => {}) });
    items.push({ label: 'Start another debate', icon: 'debate', act: async () => { try { await act({ type: 'reset' }); go('quick'); } catch { /* shown */ } } });
    items.push({ label: 'Back to the menu', icon: 'back', act: async () => { try { await act({ type: 'reset' }); go('menu'); } catch { /* shown */ } } });
    const nextList = optionList({ label: 'What next', items });
    if (!pick.list) pick.list = nextList;
    const kids = [h('h2', { class: 'next-title' }, 'Next'), h('p', { class: 'help kbd-hint' }, 'Press a number, or Enter for the first choice.'), nextList];
    if (saved) kids.push(h('p', { class: 'ok', role: 'status' }, 'Saved: '), ...saved.map((p) => h('p', null, button({ label: `Read ${p.split('/').pop()}`, icon: 'book', onclick: () => openReader('Saved debate', relPath(p) || p) }))));
    if (d.summary.status === 'done') kids.push(h('details', { class: 'fold', open: true }, h('summary', null, 'Summary'), h('div', { class: 'turn-text' }, d.summary.text)));
    if (live(d.summary)) kids.push(h('p', { class: 'wait' }, spinner('Writing the summary')));
    return h('aside', { class: 'next' }, ...kids);
  }
  async function save() {
    try { const r = await act({ type: 'debate_save' }); saved = r.saved; toast('Debate saved.'); paint(); } catch { /* shown */ }
  }

  /** One line with the result, shown above the rounds once the debate is over. */
  function verdictLine() {
    const d = store.state.debate;
    const v = d.verdict;
    if (!v || d.judge.status !== 'done') return null;
    const win = v.winner === 'A' ? `Debater A wins (${sideModel('A')})` : v.winner === 'B' ? `Debater B wins (${sideModel('B')})` : v.winner === 'tie' ? 'The judge calls it a tie' : 'The judge’s answer could not be read';
    const total = v.winner === 'B' ? `, ${v.total_b} to ${v.total_a}` : v.winner === 'A' || v.winner === 'tie' ? `, ${v.total_a} to ${v.total_b}` : '';
    return h('p', { class: `winner verdict-line ${v.winner === 'A' ? 'sideA' : v.winner === 'B' ? 'sideB' : ''}`, role: 'status' }, icon('trophy'), win + total);
  }

  function paint() {
    const s = store.state;
    const d = s.debate;
    clearLive();
    // Repaints replace the list: put focus back on the same choice so keyboard users are not dropped to the page top.
    const keptFocus = pick.list ? pick.list.buttons.indexOf(document.activeElement) : -1;
    pick.list = null;
    let body;
    if (d.recovery) {
      const r = d.recovery;
      const question = JSON.stringify(r.key);
      if (question !== recoveryKey) { recoveryKey = question; recoveryAt = performance.now(); if (r.decisions.includes('consent')) setTimeout(() => { if (recoveryKey === question) paint(); }, 705); }
      const list = optionList({ label: r.title, items: r.choices.map((label, i) => ({ label, disabled: r.decisions[i] === 'consent' && performance.now() - recoveryAt < 700, act: () => { if (r.decisions[i] === 'consent' && performance.now() - recoveryAt < 700) return; act({ type: 'debate_decide', decision: r.decisions[i], key: r.key }).catch(() => {}); } })) });
      list.buttons.forEach((button) => button.addEventListener('keydown', (e) => { if (e.repeat) e.preventDefault(); }));
      pick.list = list;
      body = [h('h2', null, r.title), h('p', { role: 'alert' }, r.note), list];
    } else if (s.quote && s.quote.scope === 'debate') {
      const key = 'q' + s.quote.key.seq;
      if (panelKey !== key) { consent = consentPanel(s.quote); panelKey = key; }
      body = [consent.el];
    } else if (d.status === 'pricing') body = [pricingPanel()];
    else {
      panelKey = '';
      const over = d.status === 'finished' || d.status === 'stopped';
      // Over: the result and what to do next come first; the long rounds follow.
      body = [over ? verdictLine() : null, over ? afterBox() : null, over ? judgeBox() : null, rounds(), over ? null : judgeBox(), over ? null : afterBox(),
        d.status === 'running' ? stopBox() : null,
        d.status === 'idle' ? h('div', { class: 'row' }, button({ label: 'Back to the menu', icon: 'back', onclick: async () => { try { await act({ type: 'reset' }); go('menu'); } catch { /* shown */ } } })) : null,
        d.status === 'running' ? h('aside', { class: 'next compact', role: 'status' }, h('p', null, 'The debaters take turns, then the judge scores every round. Nothing needs your answer right now. If a turn fails, the choices appear on its card.')) : null];
    }
    root.replaceChildren(head(), ...body.filter(Boolean));
    queueLive();
    const done = d.status === 'finished' || d.status === 'stopped';
    if (done && !wasDone && pick.list) { window.scrollTo({ top: 0 }); pick.list.buttons[0].focus({ preventScroll: true }); }
    else if (keptFocus >= 0 && pick.list && pick.list.buttons[keptFocus]) pick.list.buttons[keptFocus].focus({ preventScroll: true });
    wasDone = done;
  }

  return {
    el: root,
    focus: () => { if (store.state.quote && store.state.quote.scope === 'debate' && consent) { consent.focus(); return; } const o = pick.list ? pick.list.buttons[0] : null; (o || root.querySelector('h1'))?.focus({ preventScroll: true }); },
    update(s) {
      if (s.debate.verdict && s.debate.judge.status === 'done') startReveal(s.debate.verdict);
      paint();
    },
    delta() { queueLive(); },
    dispose() { clearInterval(reveal.timer); clearLive(); },
    keys: [['t', 'Peek at the judge while it weighs'], ['Enter', 'Show the whole verdict, then take the first Next choice'], ['1 to 4', 'Pick a Next choice'], ['s', 'Save the log'], ['Esc', 'Back']],
    onKey(e) {
      const s = store.state;
      if (s.quote && consent && consent.onKey) return consent.onKey(e);
      if (e.key === 't') { peek = !peek; paint(); return true; }
      if (e.key === 'Enter' && reveal.beat < 4 && document.activeElement === document.body) { skipReveal(); return true; }
      if (s.debate.recovery && e.repeat) return true;
      if (pick.list && /^[1-9]$/.test(e.key)) { pick.list.pick(+e.key - 1); return true; }
      if (pick.list && e.key === 'Enter' && !e.repeat && document.activeElement === document.body) { pick.list.pick(0); return true; }
      if (e.key === 's' && (s.debate.status === 'finished' || s.debate.status === 'stopped')) { save(); return true; }
      return false;
    },
    back() {
      const s = store.state;
      if (s.quote && consent) { consent.decline(); return true; }
      if (s.debate.recovery) { act({ type: 'debate_decide', decision: s.debate.recovery.decisions.includes('back') ? 'back' : 'stop', key: s.debate.recovery.key }).catch(() => {}); return true; }
      const st = s.debate.status;
      if (st === 'running') { act({ type: 'debate_stop' }).catch(() => {}); return true; }
      if (st === 'idle' || st === 'finished' || st === 'stopped') { act({ type: 'reset' }).then(() => go('menu')).catch(() => {}); return true; }
      return false;
    },
  };
}
