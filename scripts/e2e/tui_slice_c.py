"""Slice C: live contextual help and documented bindings, in owned offline PTYs.

Each registered case is run at both release geometries. No help-index navigation
is used to manufacture an origin. Frames and state receipts remain with the run.
"""
import json
from harness import cost_key
import hashlib
import re
import sqlite3
import contextlib
import http.client
import http.server
import threading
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
    if not r.setup:
        def received(s):
            for line in path.read_text()[mark:].splitlines():
                try:
                    if json.loads(line).get('input_origin') is not None:
                        return True
                except ValueError:
                    pass  # The writer may currently be appending its last row.
            return False
        r.wait(received, 8)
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
    if topic!='admission-wait':
        r.wait(lambda s:'Waiting for acknowledgement…' not in r.tm('capture-pane','-p','-t','review'),8)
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
                  'reader_scroll', 'checked', 'message_focus', 'focus_input',
                  'action_menu', 'completion_selected', 'completion_open',
                  'search_current', 'search_matches'):
        assert r.state().get(field) == before.get(field), f'{topic} changed {field}'
    # Stable origins must restore the actual rendered draft and selected row too.
    if topic not in ('debug-panel', 'model-scan', 'patch_running', 'humanstep', 'key-check'):
        r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') == prior, 5)
        assert frame(r, 'restored-' + topic) == prior, f'{topic} did not restore its rendered origin'
    else:
        restored = frame(r, 'restored-' + topic)
        assert 'What can I do here?' not in restored
        for line in prior.splitlines():
            if before.get('input_length',0)>0 and line.startswith('> '):
                assert line in restored, f'{topic} changed visible draft'


def enter_help(r, topic, palette=False):
    before=r.state().copy()
    if palette:
        key(r,'C-p',lambda s:s.get('id')=='palette')
        r.tm('send-keys','-t','review','-l','Enter')
        r.wait(lambda s:s.get('palette_filter_length')==5)
        entry=r.state().get('palette_entry')
        assert entry and entry['title']=='Open / submit' and entry['unavailable'] is None,entry
        visible(r,'Open / submit')
    key(r,'Enter',lambda s:(s.get('help') or {}).get('topic')==topic)
    assert r.state()['help']['origin']==topic
    visible(r,'What can I do here?')
    key(r,'Escape',lambda s:not s.get('help'))
    for field in ('id','message_focus','focus_input','input_length','cursor','transcript_top'):
        assert r.state().get(field)==before.get(field),f'Enter help changed {field}'
    frame(r,'enter-help-return-'+topic)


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
    visible(r, 'ROUNDS')
    help_at(r, 'settings')
    key(r, 'q')
    r.wait('room.ready')
    key(r, 'F7')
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


@case('guided', 'tui-help-guided-build tui-help-guided-break tui-binding-guidedmenus-0-setup tui-binding-guidedmenus-u0024-setup')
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



@case('help-controls', 'tui-help-commands tui-binding-commands-g-globals tui-binding-commands-tab-editor tui-binding-global-u002f-filter')
def help_controls(r):
    room(r)
    before = r.state().copy()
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
    if r.state()['help']['index']:
        key(r, 'Tab', lambda s: not s['help']['index'])
    key(r, 'Tab', lambda s: s['help']['index'])
    key(r, '/', lambda s: s['help']['filtering'])
    r.tm('send-keys', '-t', 'review', '-l', 'composer')
    r.wait(lambda s: s['help']['filter_length'] == len('composer'))
    visible(r, 'Room composer')
    key(r, 'Escape')
    key(r, 'Escape', lambda s: not s.get('help'))
    for field in ('id', 'selected', 'cursor', 'input_length', 'focus_input'):
        assert r.state().get(field) == before.get(field), 'Commands help changed ' + field
    frame(r, 'commands-origin-restored')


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
    visible(r, '> @member0')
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
    key(r, 'BSpace', lambda s: s.get('input_length') == 0)
    r.wait(lambda s: not s.get('completion_open'))
    prior_menu = frame(r, 'before-starter-menu')
    key(r, 'Tab', lambda s: s.get('completion_open'))
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') != prior_menu)
    before = r.state()['completion_selected']
    prior = r.tm('capture-pane', '-p', '-e', '-t', 'review')
    key(r, 'BTab', lambda s: s['completion_selected'] != before)
    r.wait(lambda s: r.tm('capture-pane', '-p', '-e', '-t', 'review') != prior)
    key(r, 'Enter')
    r.wait(lambda s: s['input_length'] > 1)
    key(r, 'C-a')
    key(r, 'BSpace', lambda s: s.get('input_length') == 0)


def finish(r):
    def done(s):
        if s.get('id') == 'cost.confirmation':
            control=cost_key(r.tm('capture-pane','-p','-t','review'))
            if control and not s.get('awaiting_ack'):r.tm('send-keys','-t','review',control)
        elif s.get('id') == 'decision.admission':
            r.tm('send-keys', '-t', 'review', 'Enter')
        return s.get('id') == 'decision.ready' and not s.get('saving')
    r.wait(done, 50)
    assert r.state().get('outcome', '').startswith('Complete'), r.state()
    assert any(p.stat().st_size for p in r.results.glob('*.md'))


@case('reader', 'tui-binding-resultreader-d-resultdetails tui-binding-resultreader-end-end tui-binding-resultreader-g-end tui-binding-resultreader-g-up tui-binding-resultreader-home-up tui-help-followup-approval tui-binding-guidedmenus-w-menuchoice', scenario='large-plans')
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
    visible(r, 'Technical details')
    key(r, 'd')
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') == first)
    assert frame(r, 'restored-document') == first
    key(r, 'Escape')
    key(r, 'w', lambda s: s.get('id') == 'decision.admission')
    r.wait(lambda s: 'Calculating' not in r.tm('capture-pane', '-p', '-t', 'review'), 15)
    help_at(r, 'followup-approval')
    visible(r, 'PRD')
    key(r, 'Escape')


@case('confirm-n', 'tui-help-confirm tui-binding-global-n-cancel', extra={'SQUAD_DEBATE_CONFIRM_USD': '0.000001'})
def confirm_n(r):
    room(r)
    r.send('C-g',label='native-preflight-expert-mode')
    command(r, '@all $tournament Design a synthetic bounded queue')
    r.wait(lambda s: s.get('id') == 'cost.confirmation' and not s.get('awaiting_ack'))
    visible(r, 'Full ceiling $')
    visible(r, 'Esc/n/q Back')
    help_at(r, 'confirm')
    key(r, 'n', lambda s: s.get('id') != 'cost.confirmation')
    assert not list(r.results.glob('*.md')), 'Cancelled plan produced a report'
    draft = '@all $tournament Design a synthetic bounded queue'
    r.wait(lambda s: s.get('id') == 'room.ready' and s.get('input_length') == len(draft)
           and s.get('cursor') == len(draft))
    visible(r, '> ' + draft)
    key(r, 'C-u')


@case('confirm-q', 'tui-binding-confirm-q-cancel', extra={'SQUAD_DEBATE_CONFIRM_USD': '0.000001'})
def confirm_q(r):
    room(r)
    r.send('C-g',label='native-preflight-expert-mode')
    command(r, '@all $tournament Design a synthetic bounded queue')
    r.wait(lambda s: s.get('id') == 'cost.confirmation' and not s.get('awaiting_ack'))
    visible(r, 'Full ceiling $')
    visible(r, 'Esc/n/q Back')
    key(r, 'q', lambda s: s.get('id') != 'cost.confirmation')
    assert not list(r.results.glob('*.md'))
    draft = '@all $tournament Design a synthetic bounded queue'
    r.wait(lambda s: s.get('id') == 'room.ready' and s.get('input_length') == len(draft)
           and s.get('cursor') == len(draft))
    visible(r, '> ' + draft)
    key(r, 'C-u')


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


@contextlib.contextmanager
def hold(r, suffix, status=None, transform=None, catalog_free=False, catalog_transform=None):
    """Hold one class of loopback fixture requests until assertions release it."""
    release = threading.Event()
    entered = threading.Event()
    port = r.fixture.port
    class Gate(http.server.BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass
        def do_GET(self):
            self.reply()
        def do_POST(self):
            self.reply()
        def reply(self):
            body = self.rfile.read(int(self.headers.get('Content-Length', 0)))
            if self.path.endswith(suffix):
                entered.set()
                release.wait(30)
            conn = http.client.HTTPConnection('127.0.0.1', port, timeout=30)
            conn.request(self.command, self.path, body, {
                'Content-Type': 'application/json',
                'Authorization': self.headers.get('Authorization', ''),
            })
            response = conn.getresponse()
            data = response.read()
            conn.close()
            if catalog_free and self.path.endswith('/models'):
                catalog = json.loads(data)
                for model in catalog['data']:
                    model['pricing'] = {'prompt': '0', 'completion': '0'}
                data = json.dumps(catalog).encode()
            if catalog_transform and self.path.endswith('/models'):
                data = catalog_transform(data)
            if status and self.path.endswith('/chat/completions'):
                data = json.dumps({'error': {'code': status, 'message': 'Synthetic credits required'}}).encode()
            elif transform and self.path.endswith('/chat/completions'):
                data = transform(body, data)
            with contextlib.suppress(BrokenPipeError, ConnectionResetError):
                self.send_response(status if status and self.path.endswith('/chat/completions') else response.status)
                self.send_header('Content-Type', 'application/json' if status else
                                 response.getheader('Content-Type', 'application/json'))
                self.send_header('Content-Length', str(len(data)))
                self.end_headers()
                self.wfile.write(data)
    class GateServer(http.server.ThreadingHTTPServer):
        # Seven reachability probes may connect together while frames render.
        request_queue_size = 64
    server = GateServer(('127.0.0.1', 0), Gate)
    server.daemon_threads = True
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    r.env['OPENROUTER_BASE_URL'] = f'http://127.0.0.1:{server.server_port}/api/v1/'
    try:
        yield entered, release
    finally:
        release.set()
        server.shutdown()
        server.server_close()
        thread.join()


@case('setup-key-check', 'tui-help-key-check', scenario='wizard-paid', setup=True)
def key_check(r):
    with hold(r, '/key') as (entered, release):
        r.launch()
        r.wait('setup.key')
        text(r, 'fixture-key')
        key(r, 'Enter', lambda s: s.get('id') == 'setup.key-check')
        assert entered.wait(5), 'Key validation never reached the offline fixture'
        help_at(r, 'key-check')
        release.set()
        r.wait('setup.consent')


@case('setup-scan-free', 'tui-help-model-scan tui-binding-scanconsent-f-select', scenario='wizard-paid', setup=True)
def scan_free(r):
    with hold(r, '/chat/completions') as (entered, release):
        r.launch()
        r.wait('setup.key')
        text(r, 'fixture-key')
        key(r, 'Enter', lambda s: s.get('id') == 'setup.consent')
        key(r, 'f', lambda s: s.get('id') == 'setup.scan')
        assert entered.wait(5), 'Free scan never reached fixture'
        help_at(r, 'model-scan')
        release.set()
        r.wait('setup.picker', 35)
        with sqlite3.connect(r.state_dir / 'data/model-ping.db') as db:
            models = [row[0] for row in db.execute('SELECT model FROM model_ping')]
        assert models and all(m.endswith(':free') or m == 'openrouter/free' for m in models), models
        frame(r, 'free-scan-results')


@case('setup-picker', 'tui-binding-scanconsent-a-confirm tui-binding-modelpicker-e-setup tui-binding-modelpicker-f-setup tui-binding-modelpicker-j-setup tui-binding-modelpicker-k-setup', scenario='wizard-paid', setup=True)
def picker(r):
    r.launch()
    r.wait('setup.key')
    text(r, 'fixture-key')
    key(r, 'Enter', lambda s: s.get('id') == 'setup.consent')
    key(r, 'a', lambda s: s.get('id') in ('setup.scan', 'setup.picker'))
    r.wait('setup.picker', 35)
    with sqlite3.connect(r.state_dir / 'data/model-ping.db') as db:
        models = [row[0] for row in db.execute('SELECT model FROM model_ping')]
    assert any(not m.endswith(':free') and m != 'openrouter/free' for m in models)
    # Keep j/k inside the viewport while retaining a ticked row to edit.
    target=min(i for i,value in enumerate(r.state()['checked']) if value)
    while r.state()['selected']>target:
        before=r.state()['selected']
        key(r,'Up',lambda state:state['selected']==before-1)
    before = r.state()['selected']
    prior = frame(r, 'selected-model')
    key(r, 'j', lambda s: s.get('selected') == before + 1)
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') != prior)
    frame(r, 'next-model')
    key(r, 'k', lambda s: s.get('selected') == before)
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') == prior)
    r.tm('send-keys', '-t', 'review', 'e')
    visible(r, 'Expert model list on')
    frame(r, 'expert-details')
    # Clear an existing selection, then f must repopulate working free models.
    r.tm('send-keys', '-t', 'review', 'Space')
    r.wait(lambda s: not s['checked'][before])
    key(r, 'f', lambda s: any(s.get('checked', [])))
    frame(r, 'working-free-selected')
    key(r, 'Enter', lambda s: s.get('id') != 'setup.picker')
    r.wait('wizard.start', 35)
    settings = r.home / 'review.settings'
    assert settings.is_file() and settings.stat().st_mode & 0o077 == 0
    # Inspect only the synthetic model assignments, never the credential line.
    model_lines = [line for line in settings.read_text().splitlines() if line.startswith('SQUAD_MODEL_')]
    assert model_lines and all(':free' in line or 'openrouter/free' in line for line in model_lines)


@case('actions', 'tui-help-actions tui-binding-actions-q-escape tui-binding-global-ctrl-y-copy', extra={'SSH_TTY': '/synthetic/e2e'})
def actions(r):
    room(r)
    command(r, '@member0 A uniquely copyable synthetic reply')
    visible(r, 'SOURCE_fixture/member0')
    key(r, 'F6')
    key(r, 'Up')
    key(r, 'Enter')
    visible(r, 'Quote')
    help_at(r, 'actions')
    key(r, 'q')
    key(r, 'F1', lambda s: bool(s.get('help')))
    assert r.state()['help']['origin'] != 'actions'
    key(r, 'Escape')
    key(r, 'C-y')
    visible(r, 'Copy requested')
    # OSC 52 must contain the actual focused content, not just a success notice.
    def output():
        return ''.join(json.loads(line)[2] for p in r.out.glob('segment-*.cast')
                       for line in p.read_text().split('\n')[1:-1])
    r.wait(lambda s: '\u001b]52;c;' in output(), 5)
    import base64
    requests = re.findall(r'\x1b\]52;c;([A-Za-z0-9+/=]+)', output())
    assert any(base64.b64decode(value).decode() == 'SOURCE_fixture/member0' for value in requests)


@case('transcript-quit', 'tui-binding-transcript-q-quit')
def transcript_quit(r):
    room(r)
    key(r, 'F6')
    key(r, 'q', lambda s: (r.out / 'exit-code').exists())
    assert (r.out / 'exit-code').read_text() == '0'


@case('error', 'tui-help-error', scenario='auth-401')
def error(r):
    room(r)
    command(r, '@member0 A synthetic error')
    r.wait(lambda s: s.get('error'), 20)
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    def error_idle(state):
        with sqlite3.connect(database) as db:
            active=db.execute("SELECT count(*) FROM work WHERE status IN ('queued','running')").fetchone()[0]
        return not active and not state.get('awaiting_ack') and 'Ctrl+C exit' in r.tm('capture-pane','-p','-t','review')
    r.wait(error_idle,20)
    help_at(r, 'error')


@case('details', 'tui-binding-global-f7-detail')
def details(r):
    room(r)
    key(r, 'F7', lambda s: s.get('id') == 'details.status')
    visible(r, 'Session:')
    key(r, 'F7', lambda s: s.get('id') == 'room.ready')


def leave_result(r):
    key(r, 'Escape')
    if r.state().get('id') == 'wizard.start':
        key(r, 'c', lambda s: s.get('id') == 'room.ready')


def seek_topic(r, topic):
    if r.state().get('focus_input'):
        key(r, 'F6')
    seen = set()
    while True:
        key(r, 'Up')
        focus = r.state().get('message_focus')
        if focus in seen:
            break
        seen.add(focus)
        key(r, 'F1', lambda s: bool(s.get('help')))
        origin = r.state()['help']['origin']
        key(r, 'Escape', lambda s: not s.get('help'))
        if origin == topic:
            help_at(r, topic)
            return
    raise AssertionError(f'No selectable {topic} origin among {len(seen)} rendered records')


def report_case(mode, topics, extra_ids=''):
    @case('report-' + mode, ' '.join('tui-help-' + t for t in topics) + ' ' + extra_ids)
    def run(r):
        from tui import MATERIAL
        room(r)
        command(r, '@all $' + mode + ' ' + MATERIAL[mode])
        if mode == 'census':
            dbpath = next((r.state_dir / 'data').glob('sessions/*/squad.db'))
            def waiting(s):
                with sqlite3.connect(dbpath) as db:
                    row = db.execute("SELECT payload FROM events WHERE kind='census.state' ORDER BY seq DESC LIMIT 1").fetchone()
                    return row and json.loads(row[0]).get('status') == 'WAITING_FOR_PLAN'
            r.wait(waiting, 30)
            command(r, '/continue')
        finish(r)
        leave_result(r)
        if mode == 'tournament':
            key(r, 'C-c', lambda s: (r.out / 'exit-code').exists())
            r.launch(resume=True)
            r.wait(lambda s: s.get('id') in ('wizard.start', 'room.ready', 'decision.ready'))
            if r.state()['id'] == 'decision.ready':
                leave_result(r)
            elif r.state()['id'] == 'wizard.start':
                key(r, 'c')
        if mode in ('crosscheck', 'survey', 'trace'):
            key(r, 'F6')
            shortcut, topic = {'crosscheck': ('F5', 'grid'), 'survey': ('F7', 'detail'),
                               'trace': ('F9', 'traceclaim')}[mode]
            if mode!='crosscheck':
                prior_card = frame(r, 'before-' + shortcut)
                key(r, shortcut)
                r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') != prior_card)
                frame(r, 'changed-' + shortcut)
            help_at(r, topic)
        for topic in topics:
            seek_topic(r, topic)
            if topic=='reports':
                enter_help(r,topic)
                enter_help(r,topic,palette=True)
    return run


report_case('crosscheck', ['crosscheckreport'], 'tui-help-grid')
report_case('survey', ['surveyreport'], 'tui-help-detail')
report_case('probe', ['probereport'])
report_case('census', ['censusreport'])
report_case('tournament', ['reports'])
report_case('trace', [], 'tui-help-traceclaim tui-binding-global-f9-trace')


@case('verdict', 'tui-help-verdict')
def verdict(r):
    room(r)
    command(r, '@member0 @member1 $debate Compare bounded queues @judge')
    finish(r)
    leave_result(r)
    seek_topic(r, 'verdict')


@case('human-step', 'tui-help-humanstep')
def human_step(r):
    from tui import MATERIAL
    room(r)
    command(r, '@all $debug ' + MATERIAL['debug'])
    r.wait(lambda s: s.get('pending_human'), 30)
    text(r, 'unsent observation')
    help_at(r, 'humanstep')


@case('case-card', 'tui-help-case')
def case_card(r):
    room(r)
    command(r, '@all $tournament Design a synthetic bounded queue')
    finish(r)
    leave_result(r)
    dbpath = next((r.state_dir / 'data').glob('sessions/*/squad.db'))
    with sqlite3.connect(dbpath) as db:
        assert db.execute("SELECT count(*) FROM events WHERE kind='case.opened'").fetchone()[0] > 0
    seek_topic(r, 'case')
    enter_help(r,'case')
    enter_help(r,'case',palette=True)


@case('grid-collapse','tui-binding-global-f5-grid')
def completed_grid_collapse(r):
    from tui import MATERIAL
    room(r);command(r,'@all $crosscheck '+MATERIAL['crosscheck'])
    finish(r);leave_result(r);key(r,'F6');help_at(r,'grid')
    before=frame(r,'completed-grid-before-f5')
    key(r,'F5')
    try:r.wait(lambda s:r.tm('capture-pane','-p','-t','review')!=before,5)
    except TimeoutError as exc:
        raise AssertionError('Completed Crosscheck grid did not change after F5') from exc


@case('patch-running', 'tui-help-patch-running')
def patch_running(r):
    with hold(r, '/chat/completions') as (entered, release):
        release.set()
        room(r)
        command(r, '@all $negative_nancy Find faults in a bounded queue')
        finish(r)
        release.clear()
        entered.clear()
        key(r, 'p')
        r.wait('decision.admission')
        r.wait(lambda s: 'Calculating' not in r.tm('capture-pane', '-p', '-t', 'review'), 15)
        key(r, 'Enter')
        assert entered.wait(5), 'Patch never reached the gated offline provider'
        help_at(r, 'patch_running')
        release.set()


@case('pick', 'tui-help-pick')
def pick(r):
    room(r)
    command(r, '@all $debate Design a bounded queue')
    r.wait(lambda s: s.get('pending_pick'), 20)
    visible(r,'Choose participants')
    help_at(r, 'pick')


@case('readiness', 'tui-help-contest-readiness', scenario='ready-unusable')
def readiness(r):
    with hold(r, '/never-hold', catalog_free=True):
        (r.home / 'review.settings').write_text('')
        r.setup = True
        launch_unobserved(r, ('--ping',))
        r.setup = False
        r.wait(lambda s: s.get('id') == 'wizard.start' or
               'Model check needs attention' in r.tm('capture-pane', '-p', '-t', 'review'), 30)
        if r.state().get('id') != 'wizard.start':
            r.tm('send-keys', '-t', 'review', 'c')
        r.wait('wizard.start', 35)
        key(r, 'c')
        command(r, '@all $tournament Design a synthetic bounded queue')
        visible(r, 'Run anyway')
        help_at(r, 'contest-readiness')


@case('transcript-controls', 'tui-binding-global-pgup-pageup tui-binding-global-pgdn-pagedown tui-binding-composer-mouse-wheel-editor tui-binding-global-shift-enter-searchprevious')
def transcript_controls(r):
    room(r)
    # Many durable lines make both paging directions observable at both sizes.
    dbpath = next((r.state_dir / 'data').glob('sessions/*/squad.db'))
    def finals():
        with sqlite3.connect(dbpath) as db:
            return db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0]
    for i in range(12):
        before_count = finals()
        command(r, '@member0 SCROLL-' + str(i) + ' synthetic repeated marker')
        r.wait(lambda s: finals() > before_count)
        visible(r, 'SOURCE_fixture/member0')
        r.wait(lambda s: not s.get('awaiting_ack'))
    key(r, 'F6')
    before = frame(r, 'live-transcript')
    key(r, 'PPage', lambda s: not s.get('transcript_follow'))
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') != before)
    previous = frame(r, 'page-up')
    key(r, 'NPage')
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') != previous)
    # SGR wheel-up at a point inside the transcript, through the actual PTY.
    before = frame(r, 'before-wheel')
    r.tm('send-keys', '-t', 'review', '-l', f'\x1b[<64;{r.w // 2};8M')
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') != before)
    frame(r, 'wheel-scrolled')
    key(r, 'C-f', lambda s: s.get('surface') == 'search')
    r.tm('send-keys', '-t', 'review', '-l', 'synthetic')
    r.wait(lambda s: s.get('search_matches', 0) >= 2)
    key(r, 'Enter', lambda s: s.get('search_current') == 1)
    # xterm modifyOtherKeys encodes Shift+Enter (tmux S-Enter is not portable).
    r.tm('send-keys', '-t', 'review', '-l', '\x1b[13;2u')
    r.wait(lambda s: s.get('search_current') == 0)
    visible(r, '1/')
    key(r, 'Escape')


@case('retry-reply', 'tui-binding-global-t-retry', scenario='one-member-offline')
def retry_reply(r):
    room(r)
    command(r, '@member0 Retry synthetic reply')
    r.wait(lambda s: s.get('error'), 25)
    key(r, 'Escape')
    key(r, 'F6')
    key(r, 'Up')
    r.fixture.restart('happy')
    dbpath = next((r.state_dir / 'data').glob('sessions/*/squad.db'))
    with sqlite3.connect(dbpath) as db:
        starts = db.execute('SELECT count(*) FROM admission_starts WHERE sent_at IS NOT NULL').fetchone()
    key(r, 't', lambda s: s.get('id') == 'cost.confirmation')
    visible(r, 'Upper bound: $')
    visible(r, 'Y approves this exact quote')
    with sqlite3.connect(dbpath) as db:
        assert db.execute('SELECT count(*) FROM admission_starts WHERE sent_at IS NOT NULL').fetchone() == starts
    key(r, 'Y')
    visible(r, 'SOURCE_fixture/member0')
    with sqlite3.connect(dbpath) as db:
        assert db.execute('SELECT count(*) FROM superseded').fetchone()[0] == 1


def stop_stream(r, control):
    room(r)
    command(r, '@member0 Stop synthetic reply')
    visible(r, 'FIRST_TOKEN')
    key(r, 'F6')
    key(r, 'Up')
    if control=='Enter':
        visible(r,'Enter Actions')
        key(r,'Enter',lambda s:s.get('action_menu'))
        visible(r,'Enter Stop')
    key(r, control)
    dbpath = next((r.state_dir / 'data').glob('sessions/*/squad.db'))
    def stopped(s):
        with sqlite3.connect(dbpath) as db:
            return any(json.loads(p).get('status') == 'cancelled' for (p,) in db.execute("SELECT payload FROM events WHERE kind='work.state'"))
    try:
        r.wait(stopped, 3)
    except TimeoutError:
        raise AssertionError(control+' did not stop the visible running reply; Up focused the user message') from None
    r.wait(lambda s:'cancelled' in r.tm('capture-pane','-p','-t','review').lower(),8)
    frame(r,'stopped-stream-'+control)


@case('stop-reply', 'tui-binding-global-x-stop', scenario='stream-barrier')
def stop_reply(r):
    stop_stream(r,'x')


@case('stop-reply-enter','tui-binding-streaming-enter-stop',scenario='stream-barrier')
def stop_reply_enter(r):
    stop_stream(r,'Enter')


@case('redraw', 'tui-binding-global-ctrl-l-redraw')
def redraw(r):
    room(r)
    text(r, 'redraw retains draft')
    before = frame(r, 'before-redraw')
    # Corrupt the owned pane externally. Ctrl+L must repaint application content.
    pane = r.tm('display-message', '-p', '-t', 'review', '#{pane_tty}').strip()
    with open(pane, 'w') as terminal:
        terminal.write('\x1b[2J\x1b[HSLICE C REPAINT PROBE')
        terminal.flush()
    visible(r, 'SLICE C REPAINT PROBE')
    key(r, 'C-l')
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') == before)
    frame(r, 'repainted')
    key(r, 'C-u')


@case('open-key-page', 'tui-binding-wizardkey-alt-o-setup', scenario='wizard-paid', setup=True,
      extra={'SSH_CONNECTION': 'synthetic offline e2e'})
def open_key_page(r):
    r.launch()
    r.wait('setup.key')
    text(r, 'synthetic-draft')
    r.tm('send-keys', '-t', 'review', 'M-o')
    visible(r, 'https://openrouter.ai/keys')
    assert r.state()['input_length'] == len('synthetic-draft')


@case('guided-member', 'tui-binding-guidedmenus-u0040-setup')
def guided_member(r):
    r.launch()
    r.wait('wizard.start')
    key(r, '@', lambda s: s.get('id') == 'room.ready' and s.get('input_length') == 1)
    visible(r, '@member0')
    help_at(r, 'typeahead')


def launch_unobserved(r, extra_args=()):
    # Startup/catalog presentation predates structural room telemetry. Launch
    # normally, replacing only launch's initial structural wait with a rendered
    # marker wait in the caller. Recording and terminal restoration stay intact.
    original = r.wait
    r.wait = lambda *args: None
    try:
        r.launch(extra_args=extra_args)
    finally:
        r.wait = original


def rendered_help(r, title):
    prior = frame(r, 'unobserved-origin')
    r.tm('send-keys', '-t', 'review', 'F1')
    visible(r, 'What can I do here?')
    visible(r, title)
    r.tm('send-keys', '-t', 'review', 'Escape')
    r.wait(lambda s: r.tm('capture-pane', '-p', '-t', 'review') == prior)
    frame(r, 'unobserved-restored')


@case('catalog-wait', 'tui-help-catalog-wait', scenario='wizard-paid', setup=True)
def catalog_wait(r):
    with hold(r, '/models') as (entered, release):
        r.launch()
        r.wait('setup.key')
        text(r, 'fixture-key')
        r.tm('send-keys', '-t', 'review', 'Enter')
        assert entered.wait(5), 'Catalog lookup did not reach loopback fixture'
        visible(r, 'Reading model information. No model reply')
        rendered_help(r, 'Reading model information')
        release.set()
        r.wait('setup.consent', 20)



@case('startup-credits', 'tui-help-startup tui-help-account-credits')
def startup_credits(r):
    with hold(r, '/never-hold', status=402):
        (r.home / 'review.settings').write_text('')
        r.setup = True
        launch_unobserved(r, ('--ping',))
        r.setup = False
        visible(r, 'Model check needs attention')
        visible(r, 'credits')
        rendered_help(r, 'Startup checklist')
        r.tm('send-keys', '-t', 'review', 'a')
        visible(r, 'Add OpenRouter credits')
        rendered_help(r, 'Account credits')


def low_ready(r, choice):
    ready_model = 'baidu/ernie-5.5-flash-preview:free'
    # Current fixture catalog ID, outside the pre-proven default roster.
    shaky_model = 'google/gemma-4-31b-it:free'
    def mixed(body, data):
        request = json.loads(body)
        response = json.loads(data)
        content = response.get('choices', [{}])[0].get('message', {}).get('content', '')
        if content.startswith('{') and request['model'] != ready_model:
            response['choices'][0]['message']['content'] = ('```json\n' + content + '\n```'
                if request['model'] == shaky_model else 'not JSON')
        return json.dumps(response).encode()
    with hold(r, '/never-hold', transform=mixed):
        r.launch()
        r.wait('setup.key')
        text(r, 'fixture-key')
        key(r, 'Enter', lambda s: s.get('id') == 'setup.scan')
        r.wait('setup.picker', 35)
        frame(r, 'low-ready-origin')
        visible(r, 'Fewer than three ready models')
        with sqlite3.connect(r.state_dir/'data/model-ping.db') as db:
            checks=[]
            for (raw,) in db.execute('SELECT response FROM model_ping'):
                try:checks.append(json.loads(raw))
                except ValueError:pass
        if choice=='s':
            assert any(check.get('status')=='shaky' for check in checks), 'Fixture produced no shaky readiness result'
        else:
            assert sum(check.get('status')=='ready' for check in checks)==1, 'Use-ready fixture needs exactly one ready model'
        before = r.state()['checked']
        assert sum(before) == 0, 'Fixture must start with the unproven ready model unselected'
        r.tm('send-keys', '-t', 'review', choice)
        visible(r, 'Space')
        if choice == 's':
            r.wait(lambda s: sum(s['checked']) > sum(before))
        else:
            r.wait(lambda s: sum(s['checked']) == 1)
            visible(r, '1 ticked')
        frame(r, 'low-ready-' + choice)


@case('include-shaky', 'tui-binding-modelpicker-s-setup', scenario='wizard-free', setup=True)
def include_shaky(r):
    low_ready(r, 's')


@case('use-ready', 'tui-binding-modelpicker-u-setup', scenario='wizard-free', setup=True)
def use_ready(r):
    low_ready(r, 'u')


@case('guided-offer', 'tui-help-guided-offer')
def guided_offer(r):
    room(r)
    for i in range(3):
        command(r, '@all $tournament Synthetic bounded queue ' + str(i))
        finish(r)
        key(r, 'Escape')
        if i < 2 and r.state()['id'] == 'wizard.start':
            key(r, 'c')
    r.wait('wizard.expert_offer')
    key(r, 'Down')
    help_at(r, 'guided-offer')


@case('admission-wait', 'tui-help-admission-wait')
def admission_wait(r):
    room(r)
    text(r,'@all $tournament Synthetic acknowledgement queue')
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    with sqlite3.connect(database) as lock:
        lock.execute('BEGIN IMMEDIATE')
        try:
            r.tm('send-keys','-t','review','Enter','F1')
            r.wait(lambda s:bool(s.get('help')))
            h=r.state()['help']
            assert h['origin']=='admission-wait',h
            assert r.state()['awaiting_ack']
            visible(r,'Waiting for acknowledgement')
        finally:lock.rollback()
    r.wait(lambda s:not s.get('awaiting_ack'))
    r.wait(lambda s:(s.get('help') or {}).get('topic')!='admission-wait')
    before=r.state().copy()
    key(r,'Escape',lambda s:not s.get('help'))
    assert r.state()['input_length']==before['input_length']==0
    finish(r)
    frame(r,'acknowledged-once')



def register(execute, binary, output, sizes):
    (output / 'slice-c-manifest.json').write_text(json.dumps({
        'module_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'mapping_sha256': hashlib.sha256(Path(__file__).with_suffix('.json').read_bytes()).hexdigest(),
        'sizes': sizes,
        'cases': [{'name': name, 'feature_ids': ids, 'defect': defect}
                  for name, ids, _, _, _, defect, _ in CASES],
    }, indent=2) + '\n')
    def owned_case(name, size, scenario, fn, extra, setup):
        from harness import Run, cost_key
        r = Run(binary, output / (name + '-' + str(size[0]) + 'x' + str(size[1])),
                size, scenario, setup, extra)
        r.env['COLORFGBG']='15;0'
        try:
            fn(r)
            # Exit a synthetic unsaved draft through the UI so restoration can
            # check the real terminal state even in confirmation/setup cases.
            for attempt in range(4):
                if (r.out / 'exit-code').exists():
                    break
                if not r.state():
                    r.tm('send-keys', '-t', 'review', 'C-c')
                    r.wait(lambda s: (r.out / 'exit-code').exists(), 10)
                    break
                if r.setup:
                    r.tm('send-keys', '-t', 'review', 'C-c')
                    r.wait(lambda s: (r.out / 'exit-code').exists()
                           or s.get('id') == 'setup.quit', 10)
                else:
                    key(r, 'C-c')
                    if r.state().get('quit'):
                        r.wait(lambda s: (r.out / 'exit-code').exists(), 10)
                    else:
                        r.wait(lambda s: not s.get('awaiting_ack'), 10)
                if not (r.out / 'exit-code').exists() and r.state().get('id') in ('quit.confirmation', 'setup.quit'):
                    r.tm('send-keys', '-t', 'review', 'q' if setup else 'y')
                    r.wait(lambda s: (r.out / 'exit-code').exists(), 10)
            assert (r.out / 'exit-code').exists(), 'Owned app did not exit through its quit controls'
            r.restore()
        except Exception:
            frame(r, 'failure')
            import traceback
            (r.out / 'traceback.txt').write_text(traceback.format_exc())
            raise
        finally:
            r.close()
    for size in sizes:
        for name, ids, scenario, setup, extra, defect, fn in CASES:
            def checked(r, f=fn, d=defect):
                try:
                    f(r)
                except AssertionError as error:
                    expected = {
                        'TUI-A-GRID-COMPLETE': 'Completed Crosscheck grid did not change after F5',
                        'TUI-C-001': 'No selectable case origin',
                        'TUI-C-002': 'No selectable reports origin',
                        'TUI-C-003': 'Expected patch_running at its origin;',
                        'TUI-C-004': 'x did not stop the visible running reply;',
                    }
                    if d and not str(error).startswith(expected[d.split(':', 1)[0]]):
                        raise RuntimeError('Journey setup failed before the named defect: ' + str(error)) from error
                    raise
            execute('slice-c-' + name + '-' + str(size), ids,
                    lambda n=name, z=size, s=scenario, f=checked, e=extra, u=setup:
                    owned_case('slice-c-' + n, z, s, f, e, u), defect)
