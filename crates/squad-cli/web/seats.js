// Presentation for the engine's shared Save-only walkthrough. Values, validation,
// health, persistence and live reload are owned by the typed Rust commands.
import { store, act, api } from './core.js';
import { h, optionList, combobox, button, toast } from './ui.js';

export function mount() {
  const v = store.state.seats_config;
  let text = '';
  const send = (command) => {
    act(command.action === 'save' ? { type: 'seats_reload' } : { type: 'seats_configure', command }, { quiet: true }).catch((e) => { toast(e.message, 'error'); detail.textContent = v.detail; paint(); });
    detail.textContent = 'Waiting for the engine. Nothing is sent to a model. Back returns after the current bounded check; no draft is saved.';
    list = optionList({ label: 'CLI seat choices', selected: 0, items: [
      { label: 'Keep waiting (recommended)', act: () => {} },
      { label: 'Back / Esc', act: () => send({ action: 'back' }) },
    ] });
    listBox.replaceChildren(list);
  };
  const pick = (value) => { if (value === 'wait') return; send(value === 'back' || value === 'save'
    ? { action: value } : { action: 'choose', value }); };
  const back = () => { send({ action: 'back' }); return true; };
  const heading = h('h1', null, v.title);
  const detail = h('pre', { class: 'notice', style: 'white-space:pre-wrap;overflow-wrap:anywhere', role: 'status' }, v.detail);
  const listBox = h('div');
  let list;
  const paint = () => {
    const choices = v.choices.filter((c) => !text || c.value === 'back' || c.label.includes('(recommended)') || c.label.toLowerCase().includes(text.toLowerCase()));
    list = optionList({ label: 'CLI seat choices', selected: 0,
      items: choices.map((c) => ({ label: c.label, act: () => pick(c.value) })) });
    listBox.replaceChildren(list);
  };
  paint();
  const filterable = v.input || ['seats', 'backend'].includes(v.step);
  const input = combobox({ id: 'seat-input', label: v.input || 'Type to filter choices',
    placeholder: v.input || 'Search seats or backends',
    source: async (q) => {
      if (v.input === 'Type a path') {
        const res = await api('/api/seats/complete?q=' + encodeURIComponent(q));
        return res.paths;
      }
      return v.suggestions.filter((s) => s.toLowerCase().includes(q.toLowerCase()));
    },
    onInput: (q) => { text = q; paint(); },
    onPick: (q) => { text = q; },
    help: v.input === 'Type a path' ? 'Type an absolute path; use arrows and Tab to complete, then Confirm path. Esc goes Back without saving.' : 'Known choices filter as you type. Enter picks the focused choice; Esc goes Back without saving.',
  });
  const submit = v.input ? button({ label: v.input === 'Type a path' ? 'Confirm path' : 'Use typed model', onclick: () => send({ action: 'input', value: input.input.value }) }) : null;
  const el = h('section', { class: 'stack', 'aria-label': 'CLI seats walkthrough' },
    heading, h('p', { class: 'help' }, '1. Pick a seat. 2. Pick a CLI. 3. Confirm the path. 4. Pick a model. 5. Check the login. 6. Save.'),
    detail, filterable ? input : null, submit, listBox);
  input.input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && input.input.getAttribute('aria-expanded') !== 'true') {
      e.preventDefault();
      if (v.input && input.input.value) send({ action: 'input', value: input.input.value });
      else list.pick(0);
    }
  });
  return { el, back, keys: [['↑/↓ / Enter', 'Choose highlighted option'], ['1-9', 'Choose numbered option'], ['Esc', 'Back without saving']], escapeInInput: true, focus: () => list.focusSelected(),
    onKey: (e) => { if (/^[1-9]$/.test(e.key)) {list.pick(Number(e.key) - 1); return true;} return false; } };
}
