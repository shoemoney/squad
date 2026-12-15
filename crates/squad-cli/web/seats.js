// Presentation for the engine's shared Save-only walkthrough. Values, validation,
// health, persistence and live reload are owned by the typed Rust commands.
import { store, act, api } from './core.js';
import { h, optionList, combobox, button, toast } from './ui.js';

export function mount() {
  const v = store.state.seats_config;
  let text = v.input ? (v.input_value || '') : '';
  const send = (command) => {
    act(command.action === 'save' ? { type: 'seats_reload' } : { type: 'seats_configure', command }, { quiet: true })
      .catch((e) => {
        toast(e.message, 'error');
        detail.textContent = v.detail;
        paint();
      });
    detail.textContent = 'Waiting for the engine. Nothing is sent to a model. Back cancels the check without saving the draft.';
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
    const choices = v.choices.filter((c) => !text || c.value === 'back' || (v.input && c.label.includes('(recommended)')) || c.label.toLowerCase().includes(text.toLowerCase()));
    if (text && !v.input && choices.every((c) => c.value === 'back')) detail.textContent = 'No match; Esc goes back';
    else detail.textContent = v.detail;
    list = optionList({ label: 'CLI seat choices', selected: 0,
      items: choices.map((c, i) => ({
        label: c.label + (i === 0 && !choices.some((choice) => choice.label.includes('(recommended')) ? ' (recommended)' : ''),
        act: () => pick(c.value),
      })) });
    listBox.replaceChildren(list);
  };
  paint();
  const filterable = v.input || ['seats', 'backend'].includes(v.step);
  const input = combobox({ id: 'seat-input', value: text, autoHighlight: false, typedEnter: true, label: v.input || 'Type to filter choices',
    placeholder: v.input || 'Search seats or backends',
    source: async (q) => {
      if (v.input?.includes('path')) {
        const res = await api('/api/seats/complete?q=' + encodeURIComponent(q));
        return res.paths;
      }
      return v.suggestions.filter((s) => s.toLowerCase().includes(q.toLowerCase()));
    },
    onInput: (q) => { text = q; paint(); },
    onPick: (q) => { text = q; },
    help: v.input?.includes('path') ? 'Type an absolute path; use arrows and Tab to complete, then Confirm path. Esc goes Back without saving.' : 'Enter uses what you typed; arrows pick a suggestion. Esc goes Back without saving.',
  });
  const submit = v.input ? button({ label: v.input?.includes('path') ? 'Confirm path' : 'Use typed model', onclick: () => send({ action: 'input', value: input.input.value }) }) : null;
  const el = h('section', { class: 'stack', 'aria-label': 'CLI seats walkthrough' },
    heading,
    detail, filterable ? input : null, submit, listBox);
  input.input.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      if (v.input && input.input.value) send({ action: 'input', value: input.input.value });
      else if (!text || v.input || v.choices.some((c) => c.value !== 'back' && c.label.toLowerCase().includes(text.toLowerCase()))) list.pick(0);
    }
  });
  return { el, back, keys: [['↑/↓ / Enter', 'Choose highlighted option'], ['1-9', 'Choose numbered option'], ['Esc', 'Back without saving']], escapeInInput: true, focus: () => list.focusSelected(),
    onKey: (e) => {
      if (/^[1-9]$/.test(e.key)) {
        list.pick(Number(e.key) - 1);
        return true;
      }
      return false;
    } };

}
