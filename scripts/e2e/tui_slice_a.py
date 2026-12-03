"""Slice A: contextual hint actions, exercised against an owned offline PTY.

The response gate controls readiness, never a timed delay. Every asserted key
has a before/after text capture; private session stores remain in the run folder.
"""
import contextlib
import hashlib
import http.client
import http.server
import json
from pathlib import Path
import sqlite3
import threading
import time

import journeys

MAPPING = Path(__file__).with_name('tui_slice_a.json')


def screen(r):
    return r.tm('capture-pane', '-p', '-t', 'review')


def visible(r, predicate, label, timeout=10):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        text = screen(r)
        if predicate(text):
            r.shot(label)
            return text
        threading.Event().wait(.02)
    raise AssertionError(label + ': rendered expectation missed\n' + screen(r))


def help_at(r, topic=None):
    r.send('F1', label='hint-help')
    state = r.wait(lambda s: bool(s.get('help')) or s.get('help_open'))
    if topic:
        assert state.get('help', {}).get('topic') == topic, state
    visible(r, lambda t: 'What can I do here?' in t, 'help-rendered')
    r.send('Escape', label='help-return')
    r.wait(lambda s: not s.get('help') and not s.get('help_open'))


class Gate:
    """Hold selected loopback fixture requests until the journey releases them."""
    def __init__(self, r, suffix, status=None):
        self.release = threading.Event()
        self.reached = threading.Event()
        self.calls = []
        owner = self
        backend = r.fixture.port

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_GET(self):
                self.reply()

            def do_POST(self):
                self.reply()

            def reply(self):
                body = self.rfile.read(int(self.headers.get('Content-Length', 0)))
                owner.calls.append(self.path)
                target = self.path.endswith(suffix)
                if target:
                    owner.reached.set()
                    if not owner.release.wait(60):
                        return
                connection = http.client.HTTPConnection('127.0.0.1', backend, timeout=60)
                try:
                    if target and status:
                        code, content = status, b'{"error":{"code":402,"message":"Synthetic credits required"}}'
                    else:
                        connection.request(self.command, self.path, body, {'Content-Type': 'application/json'})
                        response = connection.getresponse()
                        code, content = response.status, response.read()
                    self.send_response(code)
                    self.send_header('Content-Type', 'application/json')
                    self.send_header('Content-Length', str(len(content)))
                    self.end_headers()
                    self.wfile.write(content)
                except (BrokenPipeError, ConnectionResetError):
                    pass
                finally:
                    connection.close()

        self.server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        r.env['OPENROUTER_BASE_URL'] = f'http://127.0.0.1:{self.server.server_port}/api/v1/'

    def close(self):
        self.release.set()
        self.server.shutdown()
        self.server.server_close()
        self.thread.join()


def database(r):
    return next((r.state_dir / 'data').glob('sessions/*/squad.db'))


def durable(r):
    with sqlite3.connect(database(r)) as db:
        assert db.execute('PRAGMA integrity_check').fetchone() == ('ok',)
        assert db.execute('SELECT count(*) FROM events').fetchone()[0] > 0


def chat(r):
    journeys.ready(r)
    r.send('c', label='chat')
    r.wait('room.ready')


def paste_command(r, text):
    r.tm('send-keys', '-t', 'review', 'C-u')
    r.tm('set-buffer', text)
    r.tm('paste-buffer', '-p', '-r', '-t', 'review')
    r.wait(lambda s: s.get('input_length') == len(text))
    r.send('Enter', label='submit-pasted-material')


def paging(r, mode):
    gate = Gate(r, '/chat/completions')
    try:
        chat(r)
        material = '\n'.join(f'SLICE-A-{i:03d} authenticate requests and retain backups.' for i in range(90))
        if mode == 'debug':
            gate.release.set()
            paste_command(r, '@member0 ' + material)
            visible(r, lambda t: 'member0 · complete' in t, 'preceding-scrollable-reply', 25)
            gate.release.clear()
            material = 'Requests stall after deployment\n--\nInspect local logs only'
        if mode == 'decide':
            material += '\n--\nBuild\nBuy'
        elif mode == 'crosscheck':
            material += '\n--\nInspect local logs and prevent data loss.'
        paste_command(r, '@all $' + mode + ' ' + material)
        r.wait('contest.running')
        assert gate.reached.wait(10), 'No offline completion reached the gate'
        help_at(r, mode)
        before = screen(r)
        r.send('PPage', label='mode-page-up')
        up = visible(r, lambda t: t != before and 'SLICE-A-' in t, 'earlier-material')
        r.send('NPage', label='mode-page-down')
        visible(r, lambda t: t != up and 'SLICE-A-' in t, 'later-material')
        gate.release.set()
        r.command('/stop')
        r.wait(lambda s: s.get('id') != 'contest.running')
        durable(r)
    finally:
        gate.close()


def controls(r):
    chat(r)
    r.send('Tab', label='composer-complete')
    visible(r, lambda t: '@member0  fixture/member0' in t, 'completion-offered')
    r.send('Escape', label='completion-close')
    r.command('@member0 SLICE-A-COPY')
    visible(r, lambda t: 'member0 · complete' in t, 'reply-complete', 25)
    r.send('F6', label='focus-message')
    for _ in range(3):
        r.send('Down', label='latest-message')
    r.send('Space', label='select-message')
    visible(r, lambda t: '[x] member0' in t, 'selection-visible')
    r.send('C-y', label='copy-selected')
    visible(r, lambda t: 'Copy requested' in t or 'Copied' in t or 'Copy not confirmed' in t, 'copy-feedback')
    r.wait(lambda s: any('\u001b]52;c;' in json.loads(line)[2]
                         for path in r.out.glob('segment-*.cast')
                         for line in path.read_text().splitlines()[1:]))
    r.send('Enter', label='message-actions')
    visible(r, lambda t: 'Actions' in t and 'Quote' in t, 'actions-open')
    help_at(r, 'actions')
    r.send('Escape', label='actions-close')
    r.send('F12', label='debug-open')
    visible(r, lambda t: 'draws' in t or 'Diagnostics' in t, 'debug-visible')
    help_at(r, 'debug-panel')
    r.send('F12', label='debug-close')
    visible(r, lambda t: 'draws' not in t, 'debug-closed')
    r.send('F6', label='composer-focus')
    r.command('/export room')
    visible(r, lambda t: 'Export' in t and '.md' in t, 'export-path')
    r.send('Escape', label='export-cancel')
    assert not (r.results / 'squad-export.md').exists()
    r.command('/export room')
    r.send('Enter', label='export-write')
    r.wait(lambda s: (r.results / 'squad-export.md').exists())
    assert 'SLICE-A-COPY' in (r.results / 'squad-export.md').read_text()
    visible(r, lambda t: 'export' in t.lower(), 'export-written')
    durable(r)


def confirm(r):
    chat(r)
    command = '@all $tournament Design a synthetic bounded queue'
    for key in ('n', 'Escape', 'y'):
        r.command(command)
        r.wait('cost.confirmation')
        visible(r, lambda t: 'Approve' in t or 'Confirm' in t or 'cost' in t.lower(), 'plan-visible')
        r.send(key, label='plan-' + key)
        if key == 'y':
            r.wait(lambda s: any(r.results.glob('*.md')), 40)
            result = r.settled()
            assert result.get('outcome', '').startswith('Complete'), result
            assert any(p.stat().st_size for p in r.results.glob('*.md'))
        else:
            r.wait(lambda s: s.get('id') != 'cost.confirmation')
            visible(r, lambda t: 'Approve' not in t, 'plan-cancelled')
            visible(r, lambda t: 'Waiting for acknowledgement' not in t, 'cancellation-acknowledged')
    durable(r)


def followup(r, approval):
    journeys.ready(r)
    r.contest()

    def open_offer():
        r.send('b', label='offer-attack')
        r.wait('decision.admission')
        visible(r, lambda t: 'Continue to admission' in t and 'Calculating price' not in t, 'followup-quote', 20)

    for key in ('Escape', 'q'):
        open_offer()
        help_at(r, 'followup-approval')
        selected = r.state()['menu_selected']
        r.send('Down', label='next-choice')
        r.wait(lambda s: s.get('menu_selected') != selected)
        down = screen(r)
        r.send('Up', label='previous-choice')
        r.wait(lambda s: s.get('menu_selected') == selected)
        assert screen(r) != down, 'Up did not restore the highlighted choice'
        r.send(key, label='followup-back-' + key)
        r.wait('decision.ready')
        visible(r, lambda t: 'Continue to admission' not in t, 'result-restored')
    open_offer()
    r.send(approval, label='followup-' + approval)
    if approval == 'C-c':
        r.wait(lambda s: s.get('quit') is True)
    else:
        r.wait(lambda s: len(list(r.results.glob('*.md'))) >= 2, 45)
        result = r.settled()
        assert result.get('outcome', '').startswith('Complete'), result
        assert len(list(r.results.glob('*.md'))) >= 2, 'Follow-up did not save its report'
    durable(r)


def error_controls(r):
    chat(r)
    r.command('@member0 SLICE-A-FAIL')
    r.wait(lambda s: s.get('error'), 25)
    help_at(r, 'error')
    r.send('F6', label='error-focus')
    visible(r, lambda t: 'TRANSCRIPT' in t, 'error-transcript')
    r.send('Escape', label='error-dismiss')
    r.wait(lambda s: not s.get('error'))
    visible(r, lambda t: 'SLICE-A-FAIL' in t, 'error-dismissed-draft-retained')
    durable(r)


def setup_wait(r, kind):
    suffix = '/key' if kind == 'keycheck' else '/models' if kind == 'catalogwait' else '/chat/completions'
    gate = Gate(r, suffix)
    try:
        r.launch()
        r.wait('setup.key')
        r.send(text='fixture-key', label='synthetic-key')
        r.send('Enter', label='validate-key')
        assert gate.reached.wait(15), 'Setup did not reach ' + suffix
        marker = 'Checking your key' if kind == 'keycheck' else 'Reading model information' if kind == 'catalogwait' else 'Checking'
        visible(r, lambda t: marker.lower() in t.lower(), 'setup-wait')
        r.send('F1', label='wait-help')
        visible(r, lambda t: 'What can I do here?' in t, 'wait-help-rendered')
        r.send('Escape', label='wait-help-close')
        visible(r, lambda t: 'What can I do here?' not in t and marker.lower() in t.lower(), 'wait-restored')
        r.send('C-c', label='cancel-check')
        if kind in ('keycheck', 'catalogwait'):
            r.wait('setup.key')
            visible(r, lambda t: 'key' in t.lower(), 'key-entry-restored')
        else:
            visible(r, lambda t: 'Checking' not in t, 'scan-cancelled')
        assert not (r.home / 'review.settings').exists(), 'Cancelled setup saved settings'
    finally:
        gate.close()


def finish(r):
    """Drive only labelled human pauses; readiness comes from rendered markers."""
    end = time.monotonic() + 45
    while time.monotonic() < end:
        s, text = r.state(), screen(r)
        if s.get('id') in ('decision.ready', 'failure.ready') and not s.get('saving'):
            return s
        if s.get('id') == 'cost.confirmation':
            r.send('y', label='approve-plan')
        elif '/answer O1' in text:
            r.command('/answer O1 resolver returned no address')
        elif '[Enter]' in text:
            r.send('Enter', label='human-default')
        threading.Event().wait(.02)
    raise AssertionError('Human mode did not finish: ' + json.dumps(r.state()))


def report(r, mode, topic):
    from modes_c import MATERIAL
    chat(r)
    r.command('@all $' + mode + ' ' + MATERIAL.get(mode, 'Design a synthetic bounded queue'))
    result = finish(r)
    assert result.get('outcome', '').startswith('Complete'), result
    r.send('Escape', label='report-room')
    if r.state().get('id') == 'wizard.start':
        r.send('c', label='report-chat')
    r.send('F6', label='report-focus')
    for _ in range(8):
        r.send('PPage', label='report-earlier')
    before = screen(r)
    r.send('NPage', label='report-page-down')
    visible(r, lambda t: t != before, 'report-later')
    found = False
    for _ in range(16):
        r.send('F1', label='focused-topic')
        s = r.wait(lambda s: bool(s.get('help')))
        found = s['help']['topic'] == topic
        r.send('Escape', label='topic-return')
        if found:
            break
        r.send('Down', label='next-report-row')
    assert found, 'Could not focus ' + topic
    assert any(p.stat().st_size for p in r.results.glob('*.md'))
    durable(r)


def panel(r, mode, key):
    chat(r)
    r.command('@all $' + mode + ' Design a synthetic bounded queue')
    result = finish(r)
    assert result.get('outcome', '').startswith('Complete'), result
    r.send('Escape', label='panel-room')
    if r.state().get('id') == 'wizard.start':
        r.send('c', label='panel-chat')
    r.send('Escape', label='dismiss-notices')
    r.send('End', label='panel-live')
    if key == 'F5':
        before = screen(r)
        r.send(key, label='grid-collapse')
        visible(r, lambda t: t != before, 'completed-grid-collapsed', 2)
        r.send(key, label='grid-expand')
        visible(r, lambda t: t == before, 'grid-restored')
        durable(r)
        return
    before = screen(r)
    r.send(key, label='panel-toggle')
    changed = visible(r, lambda t: t != before, 'panel-changed')
    r.send(key, label='panel-restore')
    visible(r, lambda t: t != changed, 'panel-restored')
    durable(r)


def human(r):
    chat(r)
    r.command('@all $debug DNS lookup fails for the production hostname')
    visible(r, lambda t: '/answer O1' in t, 'human-question', 30)
    help_at(r, 'humanstep')
    r.command('/answer O1 resolver returned no address')
    result = finish(r)
    assert result.get('outcome', '').startswith('Complete'), result
    durable(r)


def modelcheck(r):
    chat(r)
    r.command('/ping')
    r.wait('details.status')
    visible(r, lambda t: 'Model ping check' in t, 'model-check-result')
    r.send('C-c', label='quit-model-check')
    r.wait(lambda s: s.get('quit') is True)


def credits(r):
    gate = Gate(r, '/chat/completions', status=402)
    gate.release.set()
    try:
        # Startup owns the terminal before the room's structural channel exists.
        # Keep the normal fixture key but enable startup ping in the owned launcher.
        r.setup = True
        (r.home / 'review.settings').touch(mode=0o600)
        wait = r.wait
        r.wait = lambda *args, **kwargs: None
        try:
            r.launch()
        finally:
            r.wait = wait
        visible(r, lambda t: 'credits' in t.lower() and 'retry' in t.lower(), 'credits-recovery', 30)
        for key in ('Enter', 'Escape', 'q'):
            r.send('a', label='credits-link')
            visible(r, lambda t: 'https://openrouter.ai/credits' in t, 'credits-link-visible')
            r.send('F1', label='credits-help')
            visible(r, lambda t: 'Account credits' in t and 'What can I do here?' in t, 'credits-help-visible')
            r.send('Escape', label='credits-help-close')
            r.send(key, label='credits-back-' + key)
            visible(r, lambda t: 'https://openrouter.ai/credits' not in t and 'retry' in t.lower(), 'credits-recovery-restored')
        r.send('a', label='credits-before-quit')
        visible(r, lambda t: 'https://openrouter.ai/credits' in t, 'credits-before-exit')
        r.send('C-c', label='credits-quit')
        end = time.monotonic() + 5
        while not (r.out / 'exit-code').exists() and time.monotonic() < end:
            threading.Event().wait(.02)
        assert (r.out / 'exit-code').exists(), 'Credits Ctrl+C did not exit'
    finally:
        gate.close()


def admission(r):
    chat(r)
    r.send(text='@member0 SLICE-A-ADMISSION', label='admission-draft')
    # Queue help with submission so it observes the real pre-acknowledgement
    # state even when the local database acknowledges in less than one frame.
    r.journal.emit('dispatch', key='Enter F1', before=r.state())
    r.tm('send-keys', '-t', 'review', 'Enter', 'F1')
    state = r.wait(lambda s: bool(s.get('help')))
    assert state['help']['origin'] == 'admission-wait', state
    visible(r, lambda t: 'Waiting for acknowledgement' in t, 'admission-help-rendered')
    r.send('C-c', label='quit-awaiting-admission')
    r.wait(lambda s: s.get('quit') is True)


def register(execute, kit_case, sizes):
    mapping = json.loads(MAPPING.read_text())

    def case(name, fn, scenario='happy', extra=None, setup=False, defect=None):
        def checked(r):
            r.env['COLORFGBG'] = '15;0'
            (r.out / 'slice-a-driver.json').write_text(json.dumps({
                path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                for path in (Path(__file__), MAPPING)
            }, indent=2) + '\n')
            fn(r)
            if not (r.out / 'exit-code').exists() and not r.state().get('quit'):
                r.send('C-c', label='case-exit')
                if r.state().get('id') == 'quit.confirmation':
                    r.send('y', label='discard-synthetic-draft')
                elif r.state().get('id') == 'setup.quit':
                    r.send('q', label='discard-synthetic-setup')
            end = time.monotonic() + 5
            while not (r.out / 'exit-code').exists() and time.monotonic() < end:
                threading.Event().wait(.02)
            assert (r.out / 'exit-code').exists(), 'Owned candidate did not exit'
        ids = [identifier for identifier, group in mapping.items() if group == name]
        for size in sizes:
            execute(name + '-' + str(size), ids,
                    lambda n=name, z=size, f=checked, s=scenario, e=extra, u=setup: kit_case(n, z, s, f, e, u), defect)

    for mode in ('bass_ackwards_prd', 'blow_it_up', 'census', 'crosscheck', 'debate', 'debug', 'decide', 'forecast', 'forge', 'grill'):
        case('slice-a-paging-' + mode, lambda r, m=mode: paging(r, m))
    case('slice-a-controls', controls)
    case('slice-a-confirm', confirm, extra={'SQUAD_DEBATE_CONFIRM_USD': '0.000001'})
    for key in ('Enter', 'y', 'C-c'):
        case('slice-a-followup-' + key, lambda r, k=key: followup(r, k))
    case('slice-a-error', error_controls, 'auth-401')
    for kind in ('keycheck', 'catalogwait', 'modelscan'):
        case('slice-a-' + kind, lambda r, k=kind: setup_wait(r, k),
             'wizard-paid' if kind == 'catalogwait' else 'wizard-free', setup=True)
    for mode, topic in (('debate', 'case'), ('census', 'censusreport'), ('crosscheck', 'crosscheckreport')):
        case('slice-a-report-' + mode, lambda r, m=mode, t=topic: report(r, m, t),
             defect='TUI-A-CASE-FOCUS' if mode == 'debate' else None)
    case('slice-a-detail', lambda r: panel(r, 'debate', 'F7'))
    case('slice-a-grid', lambda r: panel(r, 'crosscheck', 'F5'), defect='TUI-A-GRID-COMPLETE')
    case('slice-a-human', human)
    case('slice-a-modelcheck', modelcheck)
    case('slice-a-credits', credits)
    case('slice-a-admission', admission)
