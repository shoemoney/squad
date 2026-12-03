"""Slice C: live contextual help and documented bindings, in owned offline PTYs.

Each registered case is run at both release geometries. No help-index navigation
is used to manufacture an origin. Frames and state receipts remain with the run.
"""
import json
import re
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CASES = []


def case(name, ids, scenario='happy', setup=False, extra=None, defect=None):
    def decorate(fn):
        CASES.append((name, ids.split(), scenario, setup, extra, defect, fn))
        return fn
    return decorate


def frame(r, label):
    r.n += 1
    stem = f'{r.n:03d}-{label}'
    text = r.tm('capture-pane', '-p', '-t', 'review')
    (r.out / (stem + '.txt')).write_text(text)
    (r.out / (stem + '.ansi')).write_text(r.tm('capture-pane', '-p', '-e', '-t', 'review'))
    r.journal.emit('slice-c-frame', frame=stem, state=r.state())
    return text


def visible(r, text):
    r.wait(lambda s: text in r.tm('capture-pane', '-p', '-t', 'review'), 8)
    return frame(r, 'visible')


def key(r, value, predicate=None):
    path = r.out / 'states.jsonl'
    mark = path.stat().st_size if path.exists() else 0
    r.journal.emit('slice-c-key', key=value, before=r.state())
    r.tm('send-keys', '-t', 'review', value)
    # Room telemetry acknowledges even keys which only change focus or paint.
    # Setup callers supply a semantic state or rendered marker instead.
    r.wait(predicate or (lambda s: path.stat().st_size > mark), 8)
    return frame(r, value.replace('/', '-'))


def text(r, value):
    before = r.state().get('input_length', 0)
    r.tm('send-keys', '-t', 'review', '-l', value)
    r.wait(lambda s: s.get('input_length') == before + len(value), 8)
    frame(r, 'draft')


def room(r):
    r.launch()
    r.wait('wizard.start')
    key(r, 'c', lambda s: s.get('id') == 'room.ready')
    visible(r, 'SQUAD')


def command(r, value):
    key(r, 'C-u')
    text(r, value)
    key(r, 'Enter')


def help_at(r, topic):
    before = r.state().copy()
    prior = frame(r, 'origin-' + topic)
    key(r, 'F1', lambda s: bool(s.get('help')))
    h = r.state()['help']
    assert h['origin'] == topic and h['topic'] == topic, f'Expected {topic} at its origin; got {h}'
    # Title comes from the topic registry, not from a generic help/index marker.
    titles = {}
    for p in (ROOT / 'crates/squad-tui/src/help/content').glob('*.rs'):
        titles.update(re.findall(r'id:\s*"([^"]+)"\s*,\s*title:\s*"([^"]+)"', p.read_text()))
    visible(r, titles[topic])
    key(r, 'Escape', lambda s: not s.get('help') and not s.get('help_open'))
    for field in ('id', 'surface', 'selected', 'input_length', 'cursor', 'menu_selected',
                  'palette_selected', 'palette_filter_length', 'theme_selected',
                  'reader_scroll', 'checked'):
        assert r.state().get(field) == before.get(field), f'{topic} changed {field}'
    # Stable origins must restore the actual rendered draft and selected row too.
    restored = frame(r, 'restored-' + topic)
    assert restored == prior, f'{topic} did not restore its rendered origin'


@case('room-help', 'tui-help-composer tui-help-palette tui-help-theme-picker tui-help-sessions tui-help-settings tui-help-status-details tui-help-participants tui-help-debug-panel tui-help-search tui-help-typeahead tui-help-quit-confirm tui-binding-global-f8-participants tui-binding-global-f12-debug tui-binding-participants-q-escape tui-binding-debug-q-escape tui-binding-settings-q-escape')
def room_help(r):
    room(r)
    text(r, 'retain this draft')
    help_at(r, 'composer')
    key(r, 'C-p', lambda s: s.get('id') == 'palette')
    key(r, 'Down')
    help_at(r, 'palette')
    key(r, 'Escape')
    key(r, 'C-u')
    command(r, '/theme')
    r.wait('theme.picker')
    key(r, 'Down')
    help_at(r, 'theme-picker')
    key(r, 'Escape')
    command(r, '/sessions')
    visible(r, 'Sessions')
    help_at(r, 'sessions')
    key(r, 'Escape')
    command(r, '/set')
    visible(r, 'Settings')
    help_at(r, 'settings')
    key(r, 'q')
    r.wait('room.ready')
    command(r, '/status')
    r.wait('details.status')
    help_at(r, 'status-details')
    key(r, 'Escape')
    text(r, 'retained draft')
    key(r, 'F8', lambda s: s.get('id') == 'models.details')
    key(r, 'Down')
    help_at(r, 'participants')
    key(r, 'q', lambda s: s.get('id') == 'room.ready')
    visible(r, 'retained draft')
    key(r, 'F12')
    visible(r, 'draws')
    help_at(r, 'debug-panel')
    key(r, 'q')
    visible(r, 'retained draft')
    key(r, 'C-f', lambda s: s.get('surface') == 'search')
    help_at(r, 'search')
    key(r, 'Escape')
    key(r, 'C-u')
    text(r, '@')
    help_at(r, 'typeahead')
    key(r, 'Escape')
    key(r, 'C-u')
    text(r, 'unsaved draft')
    key(r, 'F6')
    key(r, 'q', lambda s: s.get('id') == 'quit.confirmation')
    help_at(r, 'quit-confirm')
    key(r, 'n')
    key(r, 'F6')
    key(r, 'C-u')


@case('guided', 'tui-help-guided-build tui-help-guided-break tui-binding-guidedmenus-0-setup tui-binding-guidedmenus-u0024-setup tui-binding-guidedmenus-u0040-setup')
def guided(r):
    r.launch()
    r.wait('wizard.start')
    key(r, 'p', lambda s: s.get('id') == 'wizard.modes')
    key(r, 'Down')
    help_at(r, 'guided-build')
    key(r, '0', lambda s: s.get('id') == 'wizard.start')
    key(r, 'b', lambda s: s.get('id') == 'wizard.modes')
    key(r, 'Down')
    help_at(r, 'guided-break')
    key(r, '0', lambda s: s.get('id') == 'wizard.start')
    key(r, '$', lambda s: s.get('input_length') == 1)
    visible(r, '$')
    key(r, 'Escape')
    key(r, 'C-u')
    key(r, 'Escape', lambda s: s.get('id') == 'wizard.start')
    key(r, '@', lambda s: s.get('input_length') == 1)
    visible(r, '@')
    key(r, 'Escape')
    key(r, 'C-u')


@case('help-controls', 'tui-help-commands tui-binding-commands-g-globals tui-binding-commands-tab-editor tui-binding-global-u002f-filter')
def help_controls(r):
    room(r)
    command(r, '/help')
    r.wait(lambda s: bool(s.get('help')))
    # /help's own contextual page is the composer. Commands is explicitly
    # addressable; its bindings belong to the help viewer, not a room panel.
    key(r, 'Escape')
    command(r, '/help commands')
    r.wait(lambda s: (s.get('help') or {}).get('topic') == 'commands')
    visible(r, 'Commands')
    key(r, 'g', lambda s: s['help']['globals'])
    visible(r, 'Global')
    key(r, 'g', lambda s: not s['help']['globals'])
    key(r, 'Tab', lambda s: s['help']['index'])
    visible(r, 'Topics')
    key(r, '/', lambda s: s['help']['filtering'])
    r.tm('send-keys', '-t', 'review', '-l', 'composer')
    r.wait(lambda s: s['help']['filter_length'] == len('composer'))
    visible(r, 'Room composer')
    key(r, 'Escape')
    key(r, 'Escape', lambda s: not s.get('help'))


@case('composer', 'tui-binding-composer-esc-editor tui-binding-composer-ctrl-r-editor tui-binding-composer-shift-up-editor tui-binding-composer-shift-down-editor tui-binding-composer-shift-tab-editor tui-binding-global-tab-complete')
def composer(r):
    room(r)
    command(r, '@member0 Remember synthetic history')
    dbpath = next((r.state_dir / 'data').glob('sessions/*/squad.db'))
    def final(s):
        with sqlite3.connect(dbpath) as db:
            return db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0] > 0
    r.wait(final)
    text(r, 'draft preserved')
    key(r, 'M-Up')
    visible(r, 'Remember synthetic history')
    key(r, 'Escape', lambda s: s.get('input_length') == len('draft preserved'))
    visible(r, 'draft preserved')
    key(r, 'C-u')
    key(r, 'F6')
    key(r, 'C-r', lambda s: s.get('input_length') == len('@member0 '))
    visible(r, '@member0')
    key(r, 'C-u')
    text(r, 'abc')
    key(r, 'C-j')
    text(r, 'def')
    key(r, 'S-Up')
    r.tm('send-keys', '-t', 'review', '-l', 'X')
    r.wait(lambda s: s.get('input_length') == 4)
    visible(r, 'abcX')
    key(r, 'C-u')
    text(r, 'abc')
    key(r, 'C-j')
    text(r, 'def')
    key(r, 'Home')
    key(r, 'Up')
    key(r, 'S-Down')
    # Replacement length depends on the selected span, so send literally.
    r.tm('send-keys', '-t', 'review', '-l', 'Y')
    r.wait(lambda s: s.get('input_length') == 4)
    visible(r, 'Ydef')
    key(r, 'C-a')
    r.tm('send-keys', '-t', 'review', '-l', '@')
    r.wait(lambda s: s.get('input_length') == 1)
    key(r, 'Tab')
    before = frame(r, 'suggestions')
    key(r, 'BTab')
    assert frame(r, 'previous-suggestion') != before, 'Shift+Tab did not change suggestion'
    key(r, 'Enter')
    assert r.state()['input_length'] > 1
    key(r, 'C-a')
    key(r, 'BSpace', lambda s: s.get('input_length') == 0)


def finish(r):
    def done(s):
        if s.get('id') == 'cost.confirmation':
            r.tm('send-keys', '-t', 'review', 'y')
        elif s.get('id') == 'decision.admission':
            r.tm('send-keys', '-t', 'review', 'Enter')
        return s.get('id') == 'decision.ready' and not s.get('saving')
    r.wait(done, 50)
    assert r.state().get('outcome', '').startswith('Complete'), r.state()
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


@case('reader', 'tui-binding-resultreader-d-resultdetails tui-binding-resultreader-end-end tui-binding-resultreader-g-end tui-binding-resultreader-g-up tui-binding-resultreader-home-up tui-help-followup-approval tui-binding-guidedmenus-w-menuchoice', scenario='large-32k')
def reader(r):
    room(r)
    command(r, '@all $tournament Design a synthetic bounded queue')
    finish(r)
    key(r, 'v', lambda s: s.get('id') == 'reader.ready')
    key(r, 'End')
    r.wait(lambda s: s.get('reader_scroll', 0) > 0)
    visible(r, 'End of document')
    end = r.state()['reader_scroll']
    key(r, 'Home', lambda s: s['reader_scroll'] == 0)
    first = frame(r, 'reader-first')
    key(r, 'G', lambda s: s['reader_scroll'] == end)
    visible(r, 'End of document')
    key(r, 'g', lambda s: s['reader_scroll'] == 0)
    assert frame(r, 'g-first') == first
    key(r, 'd')
    assert frame(r, 'technical-details') != first
    key(r, 'd')
    assert frame(r, 'restored-document') == first
    key(r, 'Escape')
    key(r, 'w', lambda s: s.get('id') == 'decision.admission')
    help_at(r, 'followup-approval')
    visible(r, 'PRD')
    key(r, 'Escape')


@case('confirm-n', 'tui-help-confirm tui-binding-global-n-cancel', extra={'SQUAD_DEBATE_CONFIRM_USD': '0.000001'})
def confirm_n(r):
    room(r)
    command(r, '@all $tournament Design a synthetic bounded queue')
    r.wait('cost.confirmation')
    help_at(r, 'confirm')
    key(r, 'n', lambda s: s.get('id') != 'cost.confirmation')
    assert not list(r.results.glob('*.md')), 'Cancelled plan produced a report'
    visible(r, 'Design a synthetic bounded queue')


@case('confirm-q', 'tui-binding-confirm-q-cancel', extra={'SQUAD_DEBATE_CONFIRM_USD': '0.000001'})
def confirm_q(r):
    room(r)
    command(r, '@all $tournament Design a synthetic bounded queue')
    r.wait('cost.confirmation')
    key(r, 'q', lambda s: s.get('id') != 'cost.confirmation')
    assert not list(r.results.glob('*.md'))
    visible(r, 'Design a synthetic bounded queue')


@case('export', 'tui-help-exportpath')
def export(r):
    room(r)
    command(r, '/export room')
    visible(r, 'Export')
    help_at(r, 'exportpath')
    key(r, 'Enter', lambda s: any(r.results.glob('*.md')))
    assert (r.results / 'squad-export.md').stat().st_size > 0


@case('small', 'tui-help-toosmall')
def small(r):
    room(r)
    text(r, 'draft after resize')
    r.tm('resize-window', '-t', 'review', '-x', '79', '-y', '23')
    r.wait('terminal.small')
    help_at(r, 'toosmall')
    r.tm('resize-window', '-t', 'review', '-x', str(r.w), '-y', str(r.h))
    r.wait('room.ready')
    visible(r, 'draft after resize')
    key(r, 'C-u')


def register(execute, kit_case, sizes):
    for size in sizes:
        for name, ids, scenario, setup, extra, defect, fn in CASES:
            execute('slice-c-' + name + '-' + str(size), ids,
                    lambda n=name, z=size, s=scenario, f=fn, e=extra, u=setup:
                    kit_case('slice-c-' + n, z, s, f, e, u), defect)
