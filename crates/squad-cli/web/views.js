// The screens before and around a run: start menu, idea, repository, design, saved picker, debate setup,
// and the two money screens (fit check, price) that the run and debate views reuse.
import { store, ui, api, act, go, leave, openReader, modeWords } from './core.js';
import { h, button, optionList, combobox, toast, money, when, display, spinner, relPath, fieldError } from './ui.js';
import { icon } from './icons.js';

const FEATURE_HINTS = [
  'Add a web front end so people can use this from a browser',
  'Let users export every result as a PDF',
  'Add single sign-on with Google and GitHub',
  'Cache the slowest calls and show how often the cache helps',
  'Add a dark mode and a settings screen',
];
const TINY_FOLDER_FILES = 5;

// ---------------------------------------------------------------- shared pieces

export function seatRecovery(problem) {
  const path = h('input', { type: 'text', placeholder: 'Absolute path to the CLI binary', 'aria-label': 'CLI binary path' });
  const choices = optionList({
    label: 'Recover ' + problem.who, selected: 0,
    items: problem.options.map((o) => ({
      label: o.label,
      act: () => act({ type: 'seat_recover', seat: problem.seat, action: o.action, path: path.value || null }),
    })),
  });
  const needsPath = problem.options.some((o) => ['enter_path', 'confirm_binary'].includes(o.action));
  return h('section', { class: 'notice', 'aria-label': 'CLI seat recovery' },
    h('h2', null, problem.title || problem.who), h('p', null, problem.detail), needsPath ? path : null,
    choices, h('p', { class: 'help' }, 'Choose a numbered button; use Tab or arrow keys and Enter. Back returns without a call.'));
}


/** Every seat's ways out, under one plain title when size is the only problem. */
export function seatRecoveries(problems) {
  const size = problems.length && problems.every((p) => p.size_only);
  return [...(size ? [h('h2', null, 'The code is too big for your plans')] : []), ...problems.map(seatRecovery)];
}

function noticeBox() {
  const box = h('p', { class: 'notice', role: 'status', hidden: true });
  let wrapper;
  const paint = (s) => {
    const problems = s?.seat_recovery || [];
    if (problems.length) {
      if (!wrapper) { wrapper = h('div'); box.replaceWith(wrapper); wrapper.append(box); }
      wrapper.replaceChildren(box, ...seatRecoveries(problems));
    } else if (wrapper) {
      wrapper.replaceWith(box); wrapper = null;
    }
    const text = problems.some((p) => p.detail && s?.notice?.includes(p.detail)) ? null : s && s.notice;
    box.textContent = text || '';
    box.hidden = !text;
    box.dataset.kind = text && /stopped|cannot|could not|failed/i.test(text) ? 'warn' : 'info';
  };
  return { box, paint };
}

function next(...lines) {
  return h('aside', { class: 'next', 'aria-label': 'What happens next' },
    h('h2', { class: 'next-title' }, 'What happens next'),
    h('ul', null, ...lines.map((l) => h('li', null, l))));
}

function submitRow(primary, back, extra) {
  return h('div', { class: 'row' }, primary, extra || null, back);
}

function textarea({ id, label, placeholder, value, rows = 4, help, onInput, onSubmit }) {
  const ta = h('textarea', { id, class: 'textarea', rows: String(rows), placeholder, 'aria-describedby': help ? id + '-help' : undefined });
  ta.value = value || '';
  ta.addEventListener('input', () => onInput && onInput(ta.value));
  ta.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.shiftKey && !e.isComposing && onSubmit) { e.preventDefault(); onSubmit(); }
  });
  const wrap = h('div', { class: 'field' },
    h('label', { class: 'label', for: id }, label),
    help ? h('p', { class: 'help', id: id + '-help' }, help) : null, ta);
  wrap.err = fieldError(ta, id + '-error');
  wrap.appendChild(wrap.err.el);
  wrap.ta = ta;
  return wrap;
}

const busy = (btn, on) => { btn.disabled = on; btn.setAttribute('aria-busy', String(on)); };

async function repoSource(q) {
  const res = await api('/api/repo/complete?q=' + encodeURIComponent(q || ''));
  return res.items || [];
}

// ---------------------------------------------------------------- menu

const MENU = [
  { key: 'plan', label: 'Plan My Idea (recommended)', icon: 'idea', hint: 'Several models each write a PRD for your idea. Combine them, then try to break the result.' },
  { key: 'repo-feature', label: 'Plan a New Feature', icon: 'feature', hint: 'Pick a repository and describe the feature. Every writer reads all of its code.' },
  { key: 'repo-review', label: 'Code Review', icon: 'review', hint: 'Pick a repository. Every writer reviews all of its code.' },
  { key: 'design', label: 'Design Review', icon: 'design', hint: 'Give a page address. Models review screenshots of it, and optionally your repository.' },
  { key: 'quick', label: 'Start Debate', icon: 'debate', hint: 'Two models argue a question and a judge scores it, with the default models.' },
  { key: 'dsetup', label: 'Custom debate', icon: 'custom', hint: 'Pick the models and the number of rounds first.' },
  { key: 'saved', label: 'Open a saved plan or debate', icon: 'saved', hint: 'Read, combine, blow up or hand off something you already made.' },
];

function menu() {
  const open = (key) => {
    if (key === 'repo-feature') { ui.repoMode = 'feature'; ui.repoScan = null; go('repo'); }
    else if (key === 'repo-review') { ui.repoMode = 'review'; ui.repoScan = null; go('repo'); }
    else go(key);
  };
  const list = optionList({
    label: 'Start menu', selected: 0,
    items: MENU.map((m) => ({ label: m.label, hint: m.hint, icon: m.icon, act: () => open(m.key) })),
  });
  const n = noticeBox();
  const el = h('section', { class: 'screen' },
    h('h1', null, 'What would you like to do?'),
    n.box, list,
    h('p', { class: 'fine' }, 'Nothing is spent until you approve a price. Press ', h('kbd', null, '1'), ' to ', h('kbd', null, '7'), ' to jump to an option.'));
  return {
    el, focus: () => list.focusSelected(), update: (s) => n.paint(s),
    keys: [['1 to 7', 'Pick that option'], ['Up, Down', 'Move'], ['Enter', 'Choose the highlighted option']],
    onKey(e) {
      if (/^[1-7]$/.test(e.key)) { list.pick(+e.key - 1); return true; }
      if (['ArrowDown', 'ArrowUp', 'j', 'k'].includes(e.key) && !el.contains(document.activeElement)) { list.focusSelected(); return true; }
      return false;
    },
  };
}

// ---------------------------------------------------------------- plan my idea

function plan() {
  const n = noticeBox();
  const go1 = button({ label: 'Get the price (recommended)', kind: 'primary', icon: 'coin', key: 'Enter', onclick: submit });
  const field = textarea({
    id: 'idea', label: 'Your idea', placeholder: 'Describe it in a sentence or a page…', value: ui.form.idea, rows: 5,
    onInput: (v) => { ui.form.idea = v; }, onSubmit: () => submit(),
    help: 'Enter gets the price. Shift and Enter start a new line.',
  });
  async function submit() {
    const idea = ui.form.idea.trim();
    if (!idea) { field.err.show('Type your idea first, then get the price.'); return; }
    busy(go1, true);
    try { await act({ type: 'submit', idea }); } catch { busy(go1, false); }
  }
  const back = button({ label: 'Back', icon: 'back', key: 'Esc', onclick: () => leave('menu') });
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, 'What do you want to plan?'), n.box, field,
    submitRow(go1, back),
    next('You see the price first. Nothing is sent and nothing is spent yet.', 'You approve it or cancel. Writers then draft your PRD in parallel, usually in 1 to 4 minutes.', 'Then you can combine the drafts into one Ultimate PRD, and try to break it.'));
  return { el, focus: () => field.ta.focus(), update: (s) => { n.paint(s); if (s.screen === 'idea') busy(go1, false); }, back: () => { leave('menu'); return true; }, escapeInInput: true, keys: [['Enter', 'Get the price'], ['Shift+Enter', 'New line'], ['Esc', 'Back']] };
}

// ---------------------------------------------------------------- repository (feature and review)

function modeNow() {
  const s = store.state;
  return s && s.screen === 'idea' && (s.mode === 'feature' || s.mode === 'review') ? s.mode : ui.repoMode || 'feature';
}

function repo() {
  const mode = modeNow();
  const n = noticeBox();
  const holder = h('div', { class: 'stack' });
  let scan = null; // {ok, data|error}
  let timer = 0;
  let seq = 0;
  const startPath = ui.form.repo || (store.info && store.info.repo_start) || '';
  ui.form.repo = startPath;
  const combo = combobox({
    id: 'repo-path', label: 'Repository folder', value: startPath, source: repoSource,
    help: 'Type a folder and pick from the list. Squad reads text files only, and skips secrets and build output.',
    onInput: (v) => { ui.form.repo = v; schedule(); },
    onPick: () => schedule(0),
  });
  function schedule(delay = 350) {
    clearTimeout(timer);
    scan = null; paint();
    timer = setTimeout(doScan, delay);
  }
  async function doScan() {
    const mine = ++seq;
    const path = ui.form.repo.trim();
    if (!path) { scan = { ok: false, error: 'Type a folder.' }; paint(); return; }
    try {
      const data = await api('/api/repo/scan?path=' + encodeURIComponent(path));
      if (mine === seq) { scan = { ok: true, data }; ui.repoScan = data; }
    } catch (e) {
      if (mine === seq) scan = { ok: false, error: e.message };
    }
    if (mine === seq) paint();
  }
  const back = () => { leave('menu'); return true; };
  let skippedBox = null;
  let list = null;
  async function showSkipped() {
    if (!skippedBox) return;
    skippedBox.replaceChildren(spinner('Listing files'));
    try {
      const res = await api('/api/repo/files?path=' + encodeURIComponent(ui.form.repo.trim()));
      skippedBox.replaceChildren(
        h('p', { class: 'help' }, `${res.kept.length} files kept, ${res.skipped.length} skipped.`),
        res.skipped.length === 0 ? h('p', null, 'Nothing was skipped.') : h('ul', { class: 'skiplist' }, ...res.skipped.slice(0, 200).map((f) => h('li', null, h('code', null, f.path), ' ', h('span', { class: 'dim' }, f.why)))),
        res.skipped.length > 200 ? h('p', { class: 'dim' }, `And ${res.skipped.length - 200} more.`) : null);
    } catch (e) { skippedBox.replaceChildren(h('p', { class: 'error' }, e.message)); }
  }
  async function read() {
    const path = ui.form.repo.trim();
    if (mode === 'review') {
      try { await act({ type: 'submit_code', mode: 'review', repo: path }); } catch { /* shown */ }
    } else {
      ui.repoScan = scan.data;
      go('feature');
    }
  }
  function paint() {
    const kids = [];
    let items;
    if (!scan) {
      kids.push(h('p', { class: 'scanning' }, spinner('Reading the folder')));
      items = [{ label: 'Read this repo (recommended)', icon: 'check', disabled: true }, { label: 'Change folder', icon: 'folder', act: () => combo.input.focus() }, { label: 'Back', icon: 'back', act: back }];
    } else if (!scan.ok) {
      kids.push(h('p', { class: 'error', role: 'alert' }, scan.error));
      items = [{ label: 'Read this repo (nothing to read here)', icon: 'check', disabled: true }, { label: 'Change folder (recommended)', icon: 'folder', act: () => combo.input.focus() }, { label: 'Back', icon: 'back', act: back }];
    } else {
      const d = scan.data;
      const tiny = d.files < TINY_FOLDER_FILES;
      skippedBox = h('div', { class: 'skipped', hidden: true });
      kids.push(h('div', { class: 'card scan' },
        h('div', { class: 'scan-head' }, icon('folder'), h('strong', null, d.name), h('span', { class: `tag ${d.git ? 'good' : 'warn'}` }, d.git ? 'git repository' : 'not a git repository')),
        h('dl', { class: 'stats' },
          h('div', null, h('dt', null, 'Files read'), h('dd', null, d.files.toLocaleString())),
          h('div', null, h('dt', null, 'Skipped'), h('dd', null, d.skipped.toLocaleString())),
          h('div', null, h('dt', null, 'Lines'), h('dd', null, d.lines.toLocaleString())),
          h('div', null, h('dt', null, 'Tokens, about'), h('dd', null, d.tokens_about))),
        tiny ? h('p', { class: 'warn', role: 'status' }, `Only ${d.files} text file${d.files === 1 ? '' : 's'} here. This is probably the wrong folder.`) : null,
        d.skipped > 0 ? h('div', null, button({ label: 'See what was skipped', icon: 'list', onclick: () => { skippedBox.hidden = !skippedBox.hidden; if (!skippedBox.hidden) showSkipped(); } }), skippedBox) : null));
      const readLabel = d.git ? 'Read this repo (recommended)' : tiny ? 'Read this folder anyway' : 'Read this folder anyway (recommended)';
      const changeLabel = !d.git && tiny ? 'Change folder (recommended)' : 'Change folder';
      items = [
        { label: readLabel, icon: 'check', hint: mode === 'review' ? 'Gets the price for a code review' : 'Next: describe the feature', act: read },
        { label: changeLabel, icon: 'folder', act: () => combo.input.focus() },
        { label: 'Back', icon: 'back', act: back },
      ];
    }
    const sel = items.findIndex((i) => i.label.includes('(recommended)') && !i.disabled);
    list = optionList({ items, label: 'What to do with this folder', selected: Math.max(0, sel) });
    holder.replaceChildren(...kids, list);
    // Once the folder reads fine, the next key belongs to the choices: 1 picks "Read this repo", not another letter in the path.
    const at = document.activeElement;
    if (scan && scan.ok && (!at || at === document.body || at === combo.input)) list.focusSelected();
  }
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, mode === 'review' ? 'Which repository should the squad review?' : 'Which repository is the feature for?'),
    n.box, combo, holder,
    next(mode === 'review' ? 'Squad reads the repository, then shows a price. Nothing is sent before you approve it.' : 'Next you describe the feature, then see the price. Nothing is sent before you approve it.', 'The fit check makes sure every model can hold the code. If one cannot, you pick a fix.'));
  schedule(0);
  return {
    el, focus: () => combo.input.focus(), update: (s) => { n.paint(s); }, back, escapeInInput: false, dispose() { clearTimeout(timer); seq++; },
    keys: [['1 to 3', 'Pick that choice'], ['Esc', 'Back']],
    onKey(e) { if (/^[1-9]$/.test(e.key) && list) { list.pick(+e.key - 1); return true; } return false; },
  };
}

// ---------------------------------------------------------------- feature description

function feature() {
  const scan = ui.repoScan || {};
  const n = noticeBox();
  let i = 0;
  const field = textarea({
    id: 'feature', label: 'Your feature', placeholder: `e.g. ${FEATURE_HINTS[0]}`, value: ui.form.feature, rows: 4,
    onInput: (v) => { ui.form.feature = v; }, onSubmit: () => submit(),
    help: 'Enter gets the price. Shift and Enter start a new line.',
  });
  const rotate = setInterval(() => {
    if (field.ta.value || document.documentElement.dataset.motion === 'reduced') return;
    i = (i + 1) % FEATURE_HINTS.length;
    field.ta.placeholder = `e.g. ${FEATURE_HINTS[i]}`;
  }, 4500);
  const earlier = scan.earlier_review ? h('label', { class: 'check' }, h('input', { type: 'checkbox', checked: ui.form.useReview, onchange: (e) => { ui.form.useReview = e.target.checked; } }), `Include your earlier code review of ${scan.name || 'this repository'} as context`) : null;
  const go1 = button({ label: 'Get the price (recommended)', kind: 'primary', icon: 'coin', key: 'Enter', onclick: submit });
  async function submit() {
    const text = ui.form.feature.trim();
    if (!text) { field.err.show('Describe the feature first, then get the price.'); return; }
    busy(go1, true);
    try { await act({ type: 'submit_code', mode: 'feature', repo: ui.form.repo.trim(), feature: text, use_earlier_review: !!ui.form.useReview }); } catch { busy(go1, false); }
  }
  const back = () => { leave('repo'); return true; };
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, `What should ${scan.name || 'this repository'} do that it cannot do now?`), n.box, field, earlier,
    submitRow(go1, button({ label: 'Back', icon: 'back', key: 'Esc', onclick: back })),
    next('You see the price first. Nothing is sent and nothing is spent yet.', 'The fit check makes sure every model can hold the code.', 'Writers then draft the plan, usually in 1 to 4 minutes.'));
  return { el, focus: () => field.ta.focus(), update: (s) => { n.paint(s); if (s.screen === 'idea') busy(go1, false); }, back, dispose: () => clearInterval(rotate), escapeInInput: true, keys: [['Enter', 'Get the price'], ['Shift+Enter', 'New line'], ['Esc', 'Back']] };
}

// ---------------------------------------------------------------- design review

function design() {
  const n = noticeBox();
  const urlInput = h('input', { id: 'design-url', class: 'input', type: 'text', autocomplete: 'off', spellcheck: 'false', value: ui.form.design, 'aria-describedby': 'design-url-help', placeholder: 'https://example.com',
    oninput: (e) => { ui.form.design = e.target.value; },
    onkeydown: (e) => { if (e.key === 'Enter' && !e.isComposing) { e.preventDefault(); submit(); } } });
  const urlErr = fieldError(urlInput, 'design-url-error');
  const url = h('div', { class: 'field' },
    h('label', { class: 'label', for: 'design-url' }, 'Page address'),
    h('p', { class: 'help', id: 'design-url-help' }, 'For example https://example.com or localhost:3000.'),
    urlInput, urlErr.el);
  const combo = combobox({ id: 'design-repo', label: 'Repository folder (optional)', value: ui.form.designRepo, source: repoSource,
    help: 'Add your code so the review can point at the files behind what it sees. Leave empty to review the page alone.', onInput: (v) => { ui.form.designRepo = v; } });
  const go1 = button({ label: 'Get the price (recommended)', kind: 'primary', icon: 'coin', key: 'Enter', onclick: submit });
  async function submit() {
    if (!ui.form.design.trim()) { urlErr.show('Type the address of the page first, then get the price.'); return; }
    busy(go1, true);
    try { await act({ type: 'submit_code', mode: 'design', feature: ui.form.design.trim(), repo: ui.form.designRepo.trim() }); } catch { busy(go1, false); }
  }
  const back = () => { leave('menu'); return true; };
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, 'Which page should the squad review?'), n.box, url, combo,
    submitRow(go1, button({ label: 'Back', icon: 'back', key: 'Esc', onclick: back })),
    next('Squad takes screenshots of the page with Chrome on the computer where Squad runs, then shows a price.', 'Nothing is sent to a model before you approve the price.', 'Models that cannot read images are left out and named on the price screen.'));
  return { el, focus: () => url.querySelector('input').focus(), update: (s) => { n.paint(s); if (s.screen === 'idea') busy(go1, false); }, back, escapeInInput: true, keys: [['Enter', 'Get the price'], ['Esc', 'Back']] };
}

// ---------------------------------------------------------------- saved plans and debates

function saved() {
  const listBox = h('div', { class: 'stack' }, spinner('Looking for saved plans and debates'));
  let rows = null;
  let emptyList = null;
  let query = '';
  let at = 0;
  const filter = h('input', { id: 'saved-filter', class: 'input', type: 'search', placeholder: 'Type to filter by name', autocomplete: 'off', role: 'combobox', 'aria-expanded': 'true', 'aria-controls': 'saved-list',
    oninput: (e) => { query = e.target.value.toLowerCase(); at = 0; paint(); },
    onkeydown: (e) => {
      const shown = visible();
      if (e.key === 'ArrowDown') { e.preventDefault(); at = Math.min(shown.length - 1, at + 1); paint(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); at = Math.max(0, at - 1); paint(); }
      else if (e.key === 'Enter' && shown[at] && !e.isComposing) { e.preventDefault(); openRow(shown[at]); }
    } });
  const visible = () => (rows || []).filter((r) => r.name.toLowerCase().includes(query));
  async function openRow(r) {
    if (r.debate) {
      const base = r.path.split('/').pop();
      const docs = [{ label: 'Debate log', path: `${r.path}/${base}-debate-log.md` }];
      if (r.summary) docs.push({ label: 'Summary', path: `${r.path}/${base}-debate-summary.md` });
      openReader(`Saved debate: ${r.name}`, docs[0].path, { docs });
      return;
    }
    try { await act({ type: 'open', folder: r.path }); } catch { /* shown */ }
  }
  function paint() {
    if (!rows) return;
    if (rows.length === 0) {
      emptyList = optionList({ label: 'What now', items: [{ label: 'Plan My Idea (recommended)', icon: 'idea', act: () => go('plan') }, { label: 'Back', icon: 'back', act: () => go('menu') }] });
      listBox.replaceChildren(h('p', { class: 'lead' }, 'No saved plans or debates yet in squad-prds or squad-debates.'), emptyList);
      // Hiding the focused filter does not release focus in Safari: the digit keys would be typed into it, not used as shortcuts.
      if (document.activeElement === filter) filter.blur();
      filter.parentElement && (filter.parentElement.hidden = true);
      return;
    }
    const shown = visible();
    if (shown.length === 0) {
      listBox.replaceChildren(h('p', { class: 'lead' }, `No saved plan or debate matches “${query}”. Delete a letter to widen it.`));
      return;
    }
    const ul = h('ul', { class: 'rows', id: 'saved-list', role: 'listbox', 'aria-label': 'Saved plans and debates' },
      ...shown.map((r, i) => h('li', { role: 'option', 'aria-selected': String(i === at) },
        h('button', { type: 'button', class: 'row-btn' + (i === at ? ' on' : ''), onclick: () => openRow(r), tabindex: i === at ? '0' : '-1' },
          icon(r.debate ? 'debate' : 'file'),
          h('span', { class: 'row-main' }, h('strong', null, r.name),
            h('span', { class: 'dim' }, r.debate ? `${when(r.modified)}  debate  summary ${r.summary ? 'yes' : 'no'}` : `${when(r.modified)}  ${r.mode !== 'plan' ? r.mode + '  ' : ''}${r.writers} ${modeWords('writer PRDs', r.mode)}  Ultimate ${r.ultimate ? 'yes' : 'no'}  v2 ${r.v2 ? 'yes' : 'no'}`))))));
    listBox.replaceChildren(ul, h('p', { class: 'fine' }, h('kbd', null, 'Enter'), ' opens the highlighted one (recommended). ', h('kbd', null, 'Esc'), ' goes back to the menu.'));
    const on = ul.querySelector('.on');
    if (on) on.scrollIntoView({ block: 'nearest' });
  }
  api('/api/saved').then((res) => { rows = res.runs; paint(); }).catch((e) => listBox.replaceChildren(h('p', { class: 'error', role: 'alert' }, e.message)));
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, 'Open a saved plan or debate'),
    h('div', { class: 'field' }, h('label', { class: 'label', for: 'saved-filter' }, 'Filter by name'), filter), listBox,
    h('div', { class: 'row' }, button({ label: 'Back to the menu', icon: 'back', key: 'Esc', onclick: () => go('menu') })));
  return {
    el, focus: () => filter.focus(), back: () => { go('menu'); return true; }, escapeInInput: true, keys: [['Type', 'Filter'], ['Up, Down', 'Move'], ['Enter', 'Open'], ['Esc', 'Back']],
    onKey(e) { if (emptyList && /^[1-9]$/.test(e.key)) { emptyList.pick(+e.key - 1); return true; } return false; },
  };
}

// ---------------------------------------------------------------- debates: quick and custom

function friendly(id) { return (id || '').replace(/^~/, ''); }

function quick() {
  const d = (store.state && store.state.debate_defaults) || {};
  const n = noticeBox();
  const field = textarea({ id: 'question', label: 'What should they argue about?', placeholder: 'Tabs or spaces?  Is a monorepo worth it?', value: ui.form.question, rows: 3,
    onInput: (v) => { ui.form.question = v; }, onSubmit: () => submit(),
    help: 'Write it as “X or Y”, or a yes or no question. Enter gets the price. Shift and Enter start a new line.' });
  const go1 = button({ label: 'Get the price (recommended)', kind: 'primary', icon: 'coin', key: 'Enter', onclick: submit });
  async function submit() {
    if (!ui.form.question.trim()) { field.err.show('Type the question first, then get the price.'); return; }
    busy(go1, true);
    try { await act({ type: 'debate_prepare', prompt: ui.form.question.trim() }); } catch { busy(go1, false); }
  }
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, 'Pick a fight'), n.box,
    h('p', { class: 'lead' }, `Debater A: ${friendly(d.a)}. Debater B: ${friendly(d.b)}. Judge: ${friendly(d.judge)}. ${d.rounds} rounds.`),
    field, submitRow(go1, button({ label: 'Back', icon: 'back', key: 'Esc', onclick: () => leave('menu') })),
    next('You see the price first. Nothing is sent before you approve it.', 'The two debaters take turns. The judge stays quiet until the end.', 'Then you reveal the verdict, save the log, or ask for a summary.'));
  return { el, focus: () => field.ta.focus(), update: (s) => { n.paint(s); if (s.screen === 'menu') busy(go1, false); }, back: () => { leave('menu'); return true; }, escapeInInput: true, keys: [['Enter', 'Get the price'], ['Esc', 'Back']] };
}

function dsetup() {
  const s0 = store.state;
  const d = s0.debate_defaults || {};
  const form = ui.debateForm = ui.debateForm || { a: d.a || '', b: d.b || '', judge: d.judge || '', rounds: d.rounds || 3 };
  const n = noticeBox();
  const status = h('p', { class: 'help', role: 'status' }, spinner('Loading the model list'));
  const price = (id) => {
    const m = ((store.state.debate || {}).catalog || []).find((r) => r.id === id);
    return m ? `${m.label}: $${m.prompt_per_m} in, $${m.output_per_m} out per million tokens, ${(m.context || 0).toLocaleString()} token window` : 'Not in the list. Squad will still try this id.';
  };
  const source = async (q) => {
    const cat = (store.state.debate || {}).catalog || [];
    let low = (q || '').toLowerCase();
    if (cat.some((r) => r.id.toLowerCase() === low)) low = ''; // a full id is showing: offer the whole list
    return cat.filter((r) => !low || r.id.toLowerCase().includes(low) || (r.label || '').toLowerCase().includes(low)).map((r) => r.id);
  };
  const mk = (id, key, label) => {
    const c = combobox({ id, label, value: form[key], source, openOnFocus: true, onInput: (v) => { form[key] = v; hint.textContent = price(v); } });
    const hint = h('p', { class: 'help' }, price(form[key]));
    c.appendChild(hint);
    c.refreshHint = () => { hint.textContent = price(form[key]); };
    return c;
  };
  const a = mk('dm-a', 'a', 'Debater A');
  const b = mk('dm-b', 'b', 'Debater B');
  const j = mk('dm-j', 'judge', 'Judge');
  const rounds = h('select', { id: 'rounds', class: 'select', onchange: (e) => { form.rounds = +e.target.value; } },
    ...Array.from({ length: 10 }, (_, i) => h('option', { value: i + 1, selected: i + 1 === +form.rounds }, `${i + 1} round${i ? 's' : ''}`)));
  const field = textarea({ id: 'question', label: 'What should they argue about?', placeholder: 'Tabs or spaces?', value: ui.form.question, rows: 3, onInput: (v) => { ui.form.question = v; } });
  const go1 = button({ label: 'Get the price (recommended)', kind: 'primary', icon: 'coin', onclick: submit });
  async function submit() {
    if (!ui.form.question.trim()) { field.err.show('Type the question first, then get the price.'); return; }
    if (form.a === form.b) { toast('Pick two different debaters.', 'error'); return; }
    busy(go1, true);
    try { await act({ type: 'debate_prepare', prompt: ui.form.question.trim(), a: form.a, b: form.b, judge: form.judge, rounds: +form.rounds }); } catch { busy(go1, false); }
  }
  act({ type: 'debate_catalog' }, { quiet: true }).catch(() => {});
  const el = h('section', { class: 'screen narrow' },
    h('h1', null, 'Choose the models and the rounds'), n.box, status, a, b, j,
    h('div', { class: 'field' }, h('label', { class: 'label', for: 'rounds' }, 'Rounds'), rounds), field,
    submitRow(go1, button({ label: 'Back', icon: 'back', key: 'Esc', onclick: () => leave('menu') })),
    next('You see the price first, with every model listed. Nothing is sent before you approve it.', 'Each round is one turn for A and one for B. The judge scores every round at the end.'));
  return {
    el, focus: () => a.input.focus(),
    update(s) {
      n.paint(s);
      const db = s.debate || {};
      status.replaceChildren(db.catalog_error ? `Could not load the model list: ${db.catalog_error}. You can still type model ids.` : (db.catalog || []).length ? `${db.catalog.length} models available. Type to filter.` : spinner('Loading the model list'));
      [a, b, j].forEach((c) => c.refreshHint());
      if (s.screen === 'menu') busy(go1, false);
    },
    back: () => { leave('menu'); return true; }, escapeInInput: true, keys: [['Esc', 'Back']],
  };
}

// ---------------------------------------------------------------- the money screens

/** Waiting for a price. */
export function pricingPanel() {
  const list = optionList({ label: 'Next', items: [{ label: 'Wait for the price (recommended)', hint: 'Usually a few seconds. Nothing has been sent and nothing is spent.', icon: 'wait' }] });
  return h('section', { class: 'card panel', 'aria-live': 'polite' },
    h('h2', null, 'Getting the price'), h('p', { class: 'lead' }, spinner('Asking the models for their prices. Nothing is spent yet.')),
    h('p', { class: 'help' }, 'Next: you see what every call can cost at most, and a typical figure. Then you approve it or cancel.'), list);
}

const AFTER = {
  debate: 'After you approve: the debaters take turns, then the judge scores it. This usually takes a few minutes.',
  summary: 'After you approve: the summary usually takes under a minute, then you can save it.',
};
const TITLES = {
  members: 'Before anything is spent', combine: 'Before the combine is spent', retry: 'Before the retry is spent',
  blow: 'Before Blow it up is spent', debate: 'Before the debate is spent', summary: 'Before the summary is spent',
};

/** The headline typical cost: two decimals ("$0.43"); the table keeps its finer figures. */
function typicalText(t) {
  if (/^less than /.test(t)) return 'under $0.01';
  const n = parseFloat(String(t).replace(/[^0-9.]/g, ''));
  if (!Number.isFinite(n)) return t;
  return n > 0 && n < 0.005 ? 'under $0.01' : '$' + n.toFixed(2);
}

/** A plain line when the worst case is more than what is left of today's cap. Display only: the engine enforces the cap. */
function capLine(q) {
  const d = store.state && store.state.daily;
  if (!d || !(d.cap_usd > 0) || q.free) return null;
  const left = Math.max(0, d.cap_usd * 1e6 - (d.spent_micros || 0));
  if (!(q.total_micros > left)) return null;
  return h('p', { class: 'warn cap-line', role: 'status' }, `This can stop at your $${d.cap_usd.toFixed(2)} daily cap: ${money(left)} left today.`);
}

/** The price screen: the decision first (total, Approve), the per-call detail after it. `q` is the pending quote. */
export function consentPanel(q) {
  const scope = q.scope;
  const kind = q.kind;
  const approveType = scope === 'debate' ? 'debate_approve' : 'approve';
  const declineType = scope === 'debate' ? 'debate_decline' : 'decline';
  const review = store.state && (store.state.mode === 'review' || store.state.mode === 'design') && scope !== 'debate';
  // Shown on plans too: a free OpenRouter model among them is a writer that is not on a plan.
  const lines = q.money ? q.lines.filter((l) => !/ plan$/.test(l.model)) : q.lines;
  const rows = lines.map((l) => h('tr', null, h('th', { scope: 'row' }, l.label), h('td', { class: 'num' }, l.micros ? l.usd : 'free'), h('td', { class: 'dim model' }, l.model)));
  const repairs = (q.contingent || []).reduce((sum, l) => sum + l.micros, 0);
  if (q.contingent && q.contingent.length && !q.money) rows.push(h('tr', null, h('th', { scope: 'row' }, 'repairs'), h('td', { class: 'num' }, money(repairs)), h('td', { class: 'dim' }, `only if ${review ? 'a review' : 'a PRD'} is missing sections; one cheap-model repair each`)));
  let sending = false;
  const approve = async () => {
    if (approveBtn.disabled || sending) return;
    sending = true;
    approveBtn.disabled = true;
    try { await act({ type: approveType, key: q.key }); } catch { sending = false; approveBtn.disabled = false; }
  };
  const decline = async () => { try { await act({ type: declineType, key: q.key }); } catch { /* shown */ } };
  const approveLabel = kind === 'retry' ? (q.free ? 'Call it again, free (recommended)' : 'Approve this price and call it again (recommended)') : q.free ? 'Start, free (recommended)' : 'Approve this price and start (recommended)';
  // Ask me first: the price covers a short question call, then the combine. Skipping prices the combine alone.
  const asking = !!q.asking && kind === 'combine';
  const skip = async () => {
    if (sending) return;
    sending = true;
    list.buttons.forEach((b) => { b.disabled = true; });
    try { await act({ type: 'prepare_combine' }); } catch { sending = false; list.buttons.forEach((b) => { b.disabled = b === approveBtn && performance.now() - mountedAt < 700; }); }
  };
  const list = optionList({ label: 'Approve or cancel', selected: 0, items: [
    { label: asking ? (q.free ? 'Start and ask me first, free (recommended)' : 'Approve and ask me first (recommended)') : approveLabel, icon: 'check', hint: 'Enter', act: approve },
    ...(asking ? [{ label: 'Skip the questions, just combine', icon: 'skip', hint: 'You see the price of the combine alone', act: skip }] : []),
    { label: 'Cancel. Nothing is sent.', icon: 'x', hint: 'Esc', act: decline },
  ] });
  const approveBtn = list.buttons[0];
  // A key still held down from the last screen must never approve: the button stays off for 700 ms, ignores key repeat,
  // and only then takes focus.
  approveBtn.disabled = true;
  approveBtn.addEventListener('keydown', (e) => { if (e.repeat) e.preventDefault(); });
  const heading = h('h2', { id: 'consent-title', tabindex: '-1' }, TITLES[kind] || 'Before anything is spent');
  const mountedAt = performance.now();
  setTimeout(() => {
    if (sending) return;
    approveBtn.disabled = false;
    const a = document.activeElement;
    if (!a || a === document.body || a === heading) approveBtn.focus();
  }, 700);
  const detail = h('div', { class: 'price-detail' },
    rows.length ? h('h3', null, 'What each call can cost at most') : null,
    !rows.length ? null : h('table', { class: 'prices' }, h('caption', { class: 'sr-only' }, 'What each call can cost at most'), h('thead', null, h('tr', null, h('th', null, 'Call'), h('th', { class: 'num' }, 'Up to'), h('th', null, 'Model'))), h('tbody', null, ...rows)),
    q.extra && !q.money ? h('p', null, h('strong', null, q.extra.label), `: ${q.extra.micros ? q.extra.usd : 'free'} extra, included in this price. Each extra try is held against your daily cap as it happens; Squad stops if the cap would be passed.`) : null,
    ...(q.notes || []).map((t) => h('p', { class: 'help' }, t)));
  // Plan flows get their sentence from the server, which knows the mode and the seats.
  const after = q.after || AFTER[kind] || AFTER.debate;
  // All on plans: one money line says it, so the totals and the worst-case words go.
  const onPlans = q.money;
  const el = h('section', { class: 'card panel consent', 'aria-labelledby': 'consent-title' },
    heading,
    h('p', { class: 'lead' }, modeWords(q.title)),
    ...(q.skipped || []).map(([nick, why]) => h('p', { class: 'warn' }, h('strong', null, display(nick)), ` skipped: ${why}`)),
    onPlans ? h('p', { class: 'lead' }, onPlans) : h('div', { class: 'totals' },
      h('div', null, h('span', { class: 'dim' }, 'Worst-case total, retries included'), h('strong', { class: 'big' }, q.free ? 'free' : q.total)),
      q.typical ? h('div', null, h('span', { class: 'dim' }, 'Typical cost, about'), h('strong', { class: 'big soft' }, typicalText(q.typical))) : null),
    capLine(q),
    asking ? h('p', { class: 'ask-first' }, 'The Squad Leader takes about 30 seconds to find where the writers disagreed, then asks you up to 5 questions.') : null,
    list,
    onPlans ? null : h('p', { class: 'help' }, 'Worst case: the prompt plus every allowed output token at the listed prices. You are usually charged far less.'),
    h('p', { class: 'after' }, after),
    detail);
  return {
    el, focus: () => (approveBtn.disabled ? heading : approveBtn).focus({ preventScroll: true }),
    onKey(e) {
      if (e.key === 'Enter' && !e.repeat && performance.now() - mountedAt > 700 && !el.contains(document.activeElement)) { approve(); return true; }
      if (/^[1-9]$/.test(e.key) && +e.key <= list.buttons.length) { list.pick(+e.key - 1); return true; }
      return false;
    },
    decline,
  };
}

/** The fit check: some models cannot hold the code. */
export function fitPanel(fit) {
  if (fit.plans) return planFolders(fit);
  const swap = (fit.swap_to || []).length > 0;
  // `swap_to` names the writer by model id; the table beside it knows the nickname.
  const nickOf = (who) => {
    const hit = fit.too_small.find((r) => r.who === who || r.model === who);
    if (hit && hit.who && !/[/~]/.test(hit.who)) return display(hit.who);
    const bare = String(who).replace(/^~/, '').replace(/^[^/]*\//, '').split(/[-_]/)[0];
    return display(bare);
  };
  const shortModel = (m) => friendly(m).replace(/^[^/]*\//, '');
  // Trimming only helps when the code is most of what each call needs.
  const trimHelps = fit.too_small.every((r) => fit.needed - fit.pack_tokens < r.context * 0.9);
  const items = [];
  let pathsBox = null;
  if (swap) items.push({ label: 'Swap in models that fit (recommended)', icon: 'retry', hint: fit.swap_to.map(([who, model]) => `${nickOf(who)} uses ${shortModel(model)}`).join('; '), act: () => act({ type: 'fit_swap' }).catch(() => {}) });
  if (fit.can_trim && trimHelps && fit.has_tests) items.push({ label: 'Leave out the tests', icon: 'skip', act: () => act({ type: 'fit_no_tests' }).catch(() => {}) });
  if (fit.can_trim && trimHelps) items.push({ label: 'Limit to some folders or files (type-ahead)', icon: 'list', act: () => { pathsBox.hidden = false; pathsBox.querySelector('input').focus(); } });
  items.push({ label: 'Cancel. Nothing is sent.', icon: 'x', act: async () => { try { await act({ type: 'reset' }); go('menu'); } catch { /* shown */ } } });
  if (!swap) { const first = items[0]; if (!first.label.startsWith('Cancel')) first.label += ' (recommended)'; }
  const list = optionList({ label: 'How to make the code fit', selected: 0, items });
  const firstFocus = () => list.focusSelected();
  let files = null;
  const filesSource = async (q) => {
    if (!files) {
      try {
        const root = (store.state.pack && store.state.pack.repo) || ui.form.repo;
        const res = await api('/api/repo/files?path=' + encodeURIComponent(root));
        files = res.kept.map((f) => f.path);
      } catch { files = []; }
    }
    const last = (q || '').split(',').pop().trim().toLowerCase();
    return files.filter((p) => !last || p.toLowerCase().includes(last)).slice(0, 12).map((p) => (q.includes(',') ? q.slice(0, q.lastIndexOf(',') + 1) + ' ' + p : p));
  };
  const paths = combobox({ id: 'fit-paths', label: 'Folders or files to keep', value: fit.typed || '', source: filesSource, openOnFocus: true, help: 'Separate with commas. Pick from the list as you type.' });
  const go1 = button({ label: 'Use only these', kind: 'primary', icon: 'check', onclick: () => {
    const picked = paths.input.value.split(',').map((p) => p.trim()).filter(Boolean);
    if (!picked.length) { toast('Type at least one folder or file.', 'error'); return; }
    act({ type: 'fit_paths', paths: picked }).catch(() => {});
  } });
  pathsBox = h('div', { class: 'stack', hidden: true }, paths, go1);
  const el = h('section', { class: 'card panel', 'aria-labelledby': 'fit-title' },
    h('h2', { id: 'fit-title' }, 'Some models cannot hold this much code'),
    h('p', { class: 'lead' }, `Each call needs about ${fit.needed.toLocaleString()} tokens: the code (${fit.pack_tokens.toLocaleString()}), the prompt and room for the answer.`),
    h('table', { class: 'prices' }, h('caption', { class: 'sr-only' }, 'Models whose window is too small'), h('thead', null, h('tr', null, h('th', null, 'Who'), h('th', null, 'Model'), h('th', { class: 'num' }, 'Window'))),
      h('tbody', null, ...fit.too_small.map((r) => h('tr', null, h('th', { scope: 'row' }, display(r.who)), h('td', { class: 'dim' }, friendly(r.model)), h('td', { class: 'num' }, r.context.toLocaleString()))))),
    fit.can_trim && fit.tests_cut > 0
      ? h('p', { class: 'help' }, `${fit.tests_cut} test files were already cut by Squad's 6 MB reading limit (${fit.has_tests ? 'some tests remain and can be left out' : 'all of the tests'}).`)
      : null,
    list, pathsBox,
    h('p', { class: 'help' }, 'Nothing has been sent. After you choose, Squad checks again and shows the price.'));
  return { el, focus: firstFocus, onKey(e) { if (/^[1-9]$/.test(e.key)) { list.pick(+e.key - 1); return true; } return false; } };
}

/** A plan seat refused the code: the terminal's folders box, with its sizes and "fits" marks. */
function planFolders(fit) {
  const line = h('p', { id: 'fit-line', role: 'status' });
  const legend = h('p', { class: 'help', hidden: true }, 'fits = small enough by itself to read in one run');
  let mine = 0;
  // The choice already called too big: asking again takes it anyway.
  let warned = null;
  let busy = false;
  const source = async (typed, listed = true) => {
    const seq = ++mine;
    warned = null;
    // What the line says belongs to the choice before this one.
    line.textContent = '';
    // Each answer reads the repository: ask once the typing pauses.
    await new Promise((done) => setTimeout(done, 120));
    if (seq !== mine) return [];
    const root = (store.state.pack && store.state.pack.repo) || ui.form.repo;
    let res;
    try {
      res = await api(`/api/repo/paths?path=${encodeURIComponent(root)}&typed=${encodeURIComponent(typed || '')}`);
    } catch (e) {
      if (seq === mine) {
        line.textContent = 'Squad could not check this choice. Change a letter to try again (recommended), or use it as it is: it is checked again before the price.';
        line.className = 'warn';
      }
      throw e;
    }
    if (seq !== mine) return [];
    line.textContent = res.line ? res.line.text : '';
    line.className = res.line && !res.line.fits ? 'warn' : '';
    const rows = res.rows.slice(0, 12); // as many as the box shows
    legend.hidden = !listed || !rows.some((r) => r.fits);
    const head = typed.slice(0, typed.lastIndexOf(',') + 1);
    return rows.map((r) => ({ value: head ? `${head} ${r.path}` : r.path, label: `${r.path}  ${r.size}${r.fits ? '  fits' : ''}` }));
  };
  const paths = combobox({ id: 'fit-paths', label: 'Folders or files to read (comma separated)', value: fit.typed || '', source: (typed) => source(typed), openOnFocus: true, help: 'Pick from the list as you type.',
    // A folder opens on what is inside it, as in the terminal; a file only updates the line.
    onPick: (picked) => {
      if (picked.endsWith('/')) paths.input.dispatchEvent(new Event('input'));
      else source(picked, false).catch(() => {});
    } });
  const use = button({ label: 'Use only these (recommended)', kind: 'primary', icon: 'check', onclick: async () => {
    if (busy) return;
    const typed = paths.input.value;
    const picked = typed.split(',').map((p) => p.trim()).filter(Boolean);
    if (!picked.length) { toast('Type at least one folder or file.', 'error'); return; }
    if (warned !== typed) {
      const seq = ++mine;
      const root = (store.state.pack && store.state.pack.repo) || ui.form.repo;
      busy = true;
      // A check that fails leaves it to the run, which checks again before the price.
      const res = await api(`/api/repo/paths?path=${encodeURIComponent(root)}&typed=${encodeURIComponent(typed)}`).catch(() => null);
      busy = false;
      // The text changed, or this screen is gone, while the check ran.
      if (seq !== mine || !el.isConnected) return;
      if (res && res.line && !res.line.fits) {
        warned = typed;
        line.textContent = `${res.line.text} Choose less (recommended), or press the button again to keep it and see the other ways.`;
        line.className = 'warn';
        return;
      }
    }
    busy = true;
    act({ type: 'fit_paths', paths: picked }).catch(() => {}).finally(() => { busy = false; });
  } });
  const cancel = button({ label: 'Cancel. Nothing is sent.', icon: 'x', onclick: async () => { mine += 1; try { await act({ type: 'reset' }); go('menu'); } catch { /* shown */ } } });
  const el = h('section', { class: 'card panel', 'aria-labelledby': 'fit-title' },
    h('h2', { id: 'fit-title' }, 'The code is too big for your plans'),
    ...fit.plans.map((text) => h('p', { class: 'lead' }, text)),
    paths, line, legend,
    h('div', { class: 'row' }, use, cancel),
    h('p', { class: 'help' }, 'Nothing has been sent. After you choose, Squad checks again and shows the price.'));
  return { el, focus: () => paths.input.focus(), onKey: () => false };
}

// ---------------------------------------------------------------- registry

const VIEWS = { menu, plan, repo, feature, design, saved, quick, dsetup };
export const has = (name) => name in VIEWS;
export function mount(name) { return VIEWS[name](); }
