"""Slice B: press the n–z contextual hint keys in owned offline PTYs.

The JSON mapping is deliberately separate from the generated shared inventory.
Every case runs at both release geometries. Captures and durable evidence stay
in the caller's output directory, never in the repository.
"""
import json
from pathlib import Path
import re
import sqlite3
import time

import journeys
from harness import Run

HERE = Path(__file__).resolve().parent
MAPPING = HERE / 'tui_slice_b.json'


def screen(r):
    return r.tm('capture-pane', '-p', '-t', 'review')


def visible(r, predicate, timeout=8):
    def matches(_):
        text = screen(r)
        return predicate(text) if callable(predicate) else predicate in text
    r.wait(matches, timeout)
    return screen(r)


def help_key(r, topic=None, key='F1'):
    r.send(key, label='context-help')
    r.wait(lambda s: bool(s.get('help')) or s.get('help_open'))
    if topic:
        assert r.state()['help']['origin'] == topic, r.state()
    visible(r, 'What can I do here?')
    r.send('Escape', label='return-from-help')
    r.wait(lambda s: not s.get('help') and not s.get('help_open'))


def chat(r):
    journeys.ready(r)
    r.send('c', label='chat')
    r.wait('room.ready')


def db(r):
    return sqlite3.connect(next((r.state_dir/'data').glob('sessions/*/squad.db')))


def count(r, kind):
    with db(r) as conn:
        return conn.execute('SELECT count(*) FROM events WHERE kind=?', (kind,)).fetchone()[0]


def durable(r, kind, minimum=1):
    r.wait(lambda _: count(r, kind) >= minimum, 30)


def typeahead(r):
    chat(r)
    r.send(text='/', label='completion-prefix')
    visible(r, '/help')
    before = screen(r)
    r.send('Down', label='completion-next')
    visible(r, lambda t: t != before)
    selected = screen(r)
    r.send('Up', label='completion-previous')
    visible(r, lambda t: t != selected)
    r.send('Tab', label='complete-selected')
    r.wait(lambda s: s.get('input_length', 0) > 1)
    visible(r, '/help')
    r.send('C-u', label='clear-completion')
    r.send(text='/th', label='theme-prefix')
    visible(r, '/theme')
    r.send('Down', label='select-before-enter')
    r.send('Up', label='restore-before-enter')
    r.send('Enter', label='enter-accepts-completion')
    r.wait(lambda s: s.get('input_length', 0) > 3)
    assert r.state()['id'] == 'room.ready', 'Completion submitted a command'
    r.send('C-u', label='clear-before-escape')
    r.send(text='/th', label='prefix-before-escape')
    visible(r, '/theme')
    r.send('Escape', label='dismiss-completions')
    r.send('F1', label='verify-completion-dismissed')
    r.wait(lambda s: bool(s.get('help')))
    assert r.state()['help']['origin'] == 'composer', r.state()
    r.send('Escape', label='close-composer-help')
    assert r.state()['input_length'] == 3
    r.send('C-u', label='clear-draft')


def participants(r):
    chat(r)
    r.send('F8', label='open-model-details')
    r.wait('models.details')
    visible(r, 'member0')
    before = screen(r)
    r.send('Down', label='next-member')
    visible(r, lambda t: t != before and 'member1' in t)
    after = screen(r)
    r.send('Up', label='previous-member')
    visible(r, lambda t: t != after and 'member0' in t)
    r.send('F8', label='close-model-details')
    r.wait('room.ready')
    visible(r, lambda t: 'Model details' not in t)


def quit_cancel(r):
    chat(r)
    r.send(text='retained draft', label='unsaved-draft')
    for key in ('n', 'Escape'):
        r.send('C-c', label='quit-choices')
        r.wait('quit.confirmation')
        visible(r, 'Keep editing')
        r.send(key, label='retain-draft')
        r.wait('room.ready')
        assert r.state()['input_length'] == len('retained draft')
        visible(r, 'retained draft')
    r.send('C-u', label='clear-retained-draft')


def exit_surface(r, kind):
    chat(r)
    if kind == 'theme':
        r.command('/theme'); r.wait('theme.picker'); visible(r, 'Theme')
    elif kind == 'small':
        r.tm('resize-window', '-t', 'review', '-x', '79', '-y', '23')
        r.wait('terminal.small'); visible(r, '80')
    else:
        r.command('@all $tournament Design a synthetic bounded queue')
        s = r.settled(); assert s.get('outcome', '').startswith('Complete'), s
        r.send('v', label='read-result'); r.wait('reader.ready')
        visible(r, 'document')
        assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('C-c', label='exit-from-'+kind)
    r.wait(lambda _: (r.out/'exit-code').exists())
    assert (r.out/'exit-code').read_text() == '0'


def scan(r, choice):
    r.launch(); r.wait('setup.key')
    r.send(text='fixture-key', label='synthetic-credential')
    r.send('Enter', label='validate-synthetic-credential'); r.wait('setup.consent')
    visible(r, 'paid')
    help_key(r, 'scan-approval', '?')
    for key in ('Escape', 'q'):
        r.send(key, label='back-to-key')
        r.wait('setup.key')
        assert not (r.home/'review.settings').exists(), 'Back saved settings'
        r.send('Enter', label='revalidate-retained-key'); r.wait('setup.consent')
    r.send(choice, label='approved-scan' if choice == 'a' else 'free-scan')
    r.wait('setup.picker', 40)
    visible(r, 'FREE')
    with sqlite3.connect(r.state_dir/'data/model-ping.db') as conn:
        models = [v[0] for v in conn.execute('SELECT model FROM model_ping')]
    assert models, 'Scan persisted no model checks'
    paid = [m for m in models if not m.endswith(':free') and m != 'openrouter/free']
    assert bool(paid) == (choice == 'a'), models
    (r.out/'scan-proof.json').write_text(json.dumps({'choice': choice, 'models': models}, indent=2))


def paging(r, mode):
    chat(r)
    # Long synthetic material guarantees scrollable durable transcript at both sizes.
    from tui import MATERIAL
    brief = MATERIAL[mode] + '\n' + '\n'.join(f'SLICE-B-{i:03d}: bounded queue acceptance condition.' for i in range(90))
    r.tm('set-buffer', '@all $'+mode+' '+brief)
    r.tm('paste-buffer', '-p', '-r', '-t', 'review')
    r.wait(lambda s: s.get('input_length', 0) > 3000)
    r.send('Enter', label='start-'+mode)
    def done(s):
        if s.get('id') == 'cost.confirmation':
            r.tm('send-keys', '-t', 'review', 'y')
        text = screen(r)
        if mode == 'readback' and '[Enter]' in text and s.get('id') == 'contest.running':
            r.tm('send-keys', '-t', 'review', 'Enter')
        return s.get('id') == 'decision.ready' and not s.get('saving')
    r.wait(done, 60)
    assert r.state().get('outcome', '').startswith('Complete'), r.state()
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    r.send('Escape', label='leave-result-menu')
    r.send('F6', label='focus-transcript')
    before = screen(r)
    r.send('PPage', label='mode-page-up')
    up = visible(r, lambda t: t != before and 'SLICE-B-' in t)
    r.send('NPage', label='mode-page-down')
    visible(r, lambda t: t != up)
    # Keep a durable integrity receipt along with rendered before/after frames.
    with db(r) as conn:
        assert conn.execute('PRAGMA integrity_check').fetchone() == ('ok',)
    if mode in ('probe', 'survey'):
        # Focus the report card; its help is context-specific, its pager shared.
        for _ in range(20):
            r.send('F1', label='inspect-focused-topic')
            r.wait(lambda s: bool(s.get('help')))
            topic = r.state()['help']['origin']
            r.send('Escape', label='return-to-report')
            if topic == mode+'report':
                break
            r.send('Up', label='find-report')
        assert topic == mode+'report', 'Report focus unreachable: '+topic
        before = screen(r); r.send('PPage', label='make-room-for-report-page-down')
        up = screen(r); r.send('NPage', label='report-page-down')
        visible(r, lambda t: t != up)


def search(r):
    chat(r)
    r.command('@member0 SLICE-B-SEARCH SLICE-B-SEARCH SLICE-B-SEARCH')
    durable(r, 'message.final')
    r.send('C-f', label='search-reports')
    r.wait(lambda s: s.get('surface') == 'search')
    r.send(text='SLICE-B-SEARCH', label='literal-query')
    visible(r, '1/3')
    r.send('Down', label='next-match'); visible(r, '2/3')
    r.send('Up', label='previous-match'); visible(r, '1/3')
    r.send('Escape', label='close-search')


def register(execute, kit_case, sizes):
    """One runner hook; explicit IDs also let sibling mapping formats coexist."""
    cases = {
        'typeahead': ('happy', typeahead, False),
        'participants': ('happy', participants, False),
        'quit-cancel': ('happy', quit_cancel, False),
        'scan-paid': ('wizard-paid', lambda r: scan(r, 'a'), True),
        'scan-free': ('wizard-paid', lambda r: scan(r, 'f'), True),
        'search': ('happy', search, False),
    }
    for kind in ('theme', 'small', 'reader'):
        cases['exit-'+kind] = ('happy', lambda r, k=kind: exit_surface(r, k), False)
    for mode in ('negative_nancy', 'negotiate', 'probe', 'rank', 'readback', 'survey', 'tournament', 'trace', 'tune'):
        cases['paging-'+mode] = ('happy', lambda r, m=mode: paging(r, m), False)
    mapping = json.loads(MAPPING.read_text())
    for size in sizes:
        for case, (scenario, fn, setup) in cases.items():
            name = 'slice-b-'+case
            ids = [key for key, value in mapping.items() if value == name]
            execute(name+'-'+str(size), ids,
                    lambda n=name, z=size, s=scenario, f=fn, u=setup: kit_case(n, z, s, f, setup=u))
