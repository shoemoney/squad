"""Slice A: contextual hint actions, exercised against an owned offline PTY.

The response gate controls readiness, never a timed delay. Every asserted key
has a before/after text capture; private session stores remain in the run folder.
"""
import hashlib
import http.client
import http.server
import json
from pathlib import Path
import re
import sqlite3
import sys
import threading
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'review-kit/v2'))
import journeys

MAPPING = Path(__file__).with_name('tui_slice_a.json')


def screen(r):
    return r.tm('capture-pane', '-p', '-t', 'review')


def transcript_body(text):
    return '\n'.join(text.splitlines()[3:-4])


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
        self.out, self.suffix, self.status = r.out, suffix, status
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
                        content_type = 'application/json'
                    else:
                        connection.request(self.command, self.path, body, {'Content-Type': 'application/json'})
                        response = connection.getresponse()
                        code, content = response.status, response.read()
                        content_type = response.getheader('Content-Type', 'application/json')
                    self.send_response(code)
                    self.send_header('Content-Type', content_type)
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
        (self.out / 'slice-a-gate.json').write_text(json.dumps({
            'held_endpoint': self.suffix, 'injected_status': self.status,
            'loopback_fixture_requests': self.calls,
        }, indent=2) + '\n')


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
        if mode in ('debug', 'forge', 'forecast', 'decide', 'bass_ackwards_prd'):
            gate.release.set()
            paste_command(r, '@member0 ' + material)
            visible(r, lambda t: 'member0 · complete' in t, 'preceding-scrollable-reply', 25)
            gate.release.clear()
        if mode == 'debug':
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

        def positions(text):
            # Titles, timers and return-live hints cannot count as document
            # movement. Compare only numbered material in the transcript body.
            body = transcript_body(text)
            return [int(value) for value in re.findall(r'SLICE-A-(\d+)', body)]

        before_positions = positions(before)
        r.send('PPage', label='mode-page-up')
        up = visible(r, lambda t: positions(t) and
                     (not before_positions or max(positions(t)) < max(before_positions)), 'earlier-material')
        up_positions = positions(up)
        r.send('NPage', label='mode-page-down')
        visible(r, lambda t: (positions(t) and max(positions(t)) > max(up_positions)) or
                (not positions(t) and not before_positions), 'later-material')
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
    r.send('Up', label='focus-original-request')
    r.send('Space', label='select-second-message')
    r.send('Enter', label='message-actions')
    visible(r, lambda t: 'Actions' in t and '(2 selected)' in t, 'actions-open')
    help_at(r, 'actions')
    r.send('Space', label='actions-deselect-request')
    visible(r, lambda t: 'Actions' in t and '(1 selected)' in t, 'actions-selection-changed')
    r.send('C-y', label='copy-selected')
    visible(r, lambda t: 'Copy requested' in t or 'Copied' in t or 'Copy not confirmed' in t, 'copy-feedback')
    import base64
    with sqlite3.connect(database(r)) as db:
        content = db.execute("SELECT json_extract(payload,'$.content') FROM events WHERE kind='message.final' ORDER BY seq DESC LIMIT 1").fetchone()[0]
    sequence = '\u001b]52;c;' + base64.b64encode(content.encode()).decode() + '\u0007'
    r.wait(lambda s: any(sequence in json.loads(line)[2]
                         for path in r.out.glob('segment-*.cast')
                         for line in path.read_text().splitlines()[1:]))
    r.send('Enter', label='actions-quote')
    visible(r, lambda t: 'Quoted 1' in t or '1 quoted reply' in t, 'quote-attached')
    r.command('@member1 SLICE-A-QUOTED')
    visible(r, lambda t: 'member1 · complete' in t, 'quoted-reply-complete', 25)
    with sqlite3.connect(database(r)) as db:
        assert db.execute("SELECT json_array_length(json_extract(payload,'$.resolvedQuotes')) FROM events WHERE kind='user.message' AND json_extract(payload,'$.body') LIKE '%SLICE-A-QUOTED%'").fetchone() == (1,)
    r.send('F12', label='debug-open')
    visible(r, lambda t: 'draws' in t or 'Diagnostics' in t, 'debug-visible')
    help_at(r, 'debug-panel')
    r.send('F12', label='debug-close')
    visible(r, lambda t: 'draws' not in t, 'debug-closed')
    r.command('/export room')
    visible(r, lambda t: 'Export' in t and '.md' in t, 'export-path')
    r.send('Escape', label='export-cancel')
    assert not (r.results / 'squad-export.md').exists()
    r.command('/export room')
    r.send('Enter', label='export-write')
    r.wait(lambda s: (r.results / 'squad-export.md').exists())
    assert 'SLICE-A-COPY' in (r.results / 'squad-export.md').read_text()
    assert 'SLICE-A-QUOTED' in (r.results / 'squad-export.md').read_text()
    visible(r, lambda t: 'export' in t.lower(), 'export-written')
    durable(r)


def confirm(r):
    chat(r)
    r.send('C-g',label='native-preflight-expert-mode')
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
            with sqlite3.connect(database(r)) as db:
                assert db.execute('SELECT count(*) FROM work').fetchone() == (0,), 'Cancelled admission dispatched work'
                assert db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone() == (0,)
            assert not list(r.results.glob('*.md')), 'Cancelled admission saved a result'
    durable(r)


def followup(r, approval):
    journeys.ready(r)
    r.contest()

    def open_offer():
        r.send('b', label='offer-attack')
        r.wait('decision.admission')
        visible(r, lambda t: ('Continue to admission' in t or 'Run this step' in t)
                and 'Calculating price' not in t, 'followup-quote', 20)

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
        visible(r, lambda t: 'Continue to admission' not in t and 'Run this step' not in t, 'result-restored')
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
    original_shot = r.shot

    def wait_frame(label):
        # Catalog requests have a three-second product deadline. Capture the
        # actual PTY text/ANSI immediately; rasterizing each frame can consume
        # that deadline on a loaded host before the cancellation key is sent.
        r.n += 1
        stem = f'{r.n:03d}-{label}'
        (r.out / (stem + '.txt')).write_text(screen(r))
        (r.out / (stem + '.ansi')).write_text(r.tm('capture-pane', '-p', '-e', '-t', 'review'))
        state = r.state()
        r.journal.emit('capture', frame=stem, state=state, backend='text-only PTY')
        return state

    r.shot = wait_frame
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
        r.shot = original_shot
        gate.close()


def finish(r):
    """Drive only labelled human pauses; readiness comes from rendered markers."""
    end = time.monotonic() + 45
    while time.monotonic() < end:
        s, text = r.state(), screen(r)
        if s.get('id') in ('decision.ready', 'failure.ready') and not s.get('saving'):
            return s
        if s.get('id') == 'cost.confirmation':
            control=cost_key(r.tm('capture-pane','-p','-t','review'))
            if control and not s.get('awaiting_ack'):r.send(control,label='approve-plan')
        elif '/answer O1' in text:
            r.command('/answer O1 resolver returned no address')
        elif '[Enter]' in text:
            r.send('Enter', label='human-default')
        threading.Event().wait(.02)
    raise AssertionError('Human mode did not finish: ' + json.dumps(r.state()))


def report(r, mode, topic):
    from modes_c import MATERIAL
    chat(r)
    material = '\n'.join(f'REPORT-A-{i:03d} retain an auditable record of the decision.' for i in range(90))
    r.command('@all $' + mode + ' ' + MATERIAL.get(mode, 'Design a synthetic bounded queue'))
    result = finish(r)
    assert result.get('outcome', '').startswith('Complete'), result
    r.send('Escape', label='report-room')
    if r.state().get('id') == 'wizard.start':
        r.send('c', label='report-chat')
    paste_command(r, '@member0 ' + material)
    visible(r, lambda t: 'member0 · complete' in t, 'report-scrollable-history', 25)
    r.send('F6', label='report-focus')
    if topic == 'case':
        r.send('NPage', label='case-page-attempt')
    found = False
    for _ in range(16 if topic == 'case' else 64):
        r.send('F1', label='focused-topic')
        s = r.wait(lambda s: bool(s.get('help')))
        found = s['help']['topic'] == topic
        r.send('Escape', label='topic-return')
        if found:
            break
        r.send('Down', label='next-report-row')
    assert found, 'Could not focus ' + topic

    def positions(text):
        return [int(value) for value in re.findall(r'REPORT-A-(\d+)', transcript_body(text))]

    for _ in range(512):
        current = screen(r)
        if 0 in positions(current):
            break
        r.send('PPage', label='report-earlier')
        visible(r, lambda t: transcript_body(t) != transcript_body(current) or
                0 in positions(t), 'report-page-ready')
    else:
        raise AssertionError('Report paging did not reach the first material line')
    help_at(r, topic)

    first = visible(r, lambda t: 0 in positions(t), 'report-first-page')
    before = max(positions(first))
    r.send('NPage', label='report-page-down')
    visible(r, lambda t: positions(t) and max(positions(t)) > before, 'report-body-later')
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
        r.send('F6', label='grid-focus')
        help_at(r, 'grid')
        before = screen(r)
        r.send(key, label='grid-collapse')
        visible(r, lambda t: transcript_body(t) != transcript_body(before), 'completed-grid-collapsed', 2)
        r.send(key, label='grid-expand')
        visible(r, lambda t: t == before, 'grid-restored')
        durable(r)
        return
    before = screen(r)
    r.send(key, label='panel-toggle')
    changed = visible(r, lambda t: transcript_body(t) != transcript_body(before), 'panel-changed')
    r.send(key, label='panel-restore')
    visible(r, lambda t: transcript_body(t) != transcript_body(changed), 'panel-restored')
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
        visible(r, lambda t: 'needs credits' in t.lower() and 'New check; paid checks require approval' in t, 'credits-recovery', 30)
        for key in ('Enter', 'Escape', 'q'):
            r.send('a', label='credits-link')
            visible(r, lambda t: 'https://openrouter.ai/credits' in t, 'credits-link-visible')
            r.send('F1', label='credits-help')
            visible(r, lambda t: 'Account credits' in t and 'What can I do here?' in t
                    and 'q: Back to recovery options' in t, 'credits-help-visible')
            r.send('Escape', label='credits-help-close')
            r.send(key, label='credits-back-' + key)
            visible(r, lambda t: 'https://openrouter.ai/credits' not in t and 'New check; paid checks require approval' in t, 'credits-recovery-restored')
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
    database=next((r.state_dir/'data/sessions').glob('*/squad.db'))
    # Hold a real writer transaction, without changing rows, so admission cannot
    # acknowledge before its waiting help is drawn in the owned terminal.
    with sqlite3.connect(database) as lock:
        lock.execute('BEGIN IMMEDIATE')
        try:
            r.tm('send-keys','-t','review','Enter','F1')
            state=r.wait(lambda s:bool(s.get('help')))
            assert state['help']['origin']=='admission-wait',state
            assert state['awaiting_ack'],state
            visible(r,lambda t:'Waiting for acknowledgement' in t,'admission-help-rendered')
            assert 'Cancel pending request' in screen(r),screen(r)
            r.send('C-c',label='cancel-awaiting-admission')
            assert not r.state().get('quit') and not r.state().get('help'),r.state()
        finally:lock.rollback()
    def cancelled(_):
        with sqlite3.connect(database) as db:return db.execute("SELECT count(*) FROM work WHERE status='cancelled'").fetchone()[0]>0
    r.wait(cancelled,15)
    visible(r,lambda t:'cancel' in t.lower(),'admission-cancelled')
    assert not r.state().get('quit')
    durable(r)
    r.wait(lambda s:not s.get('awaiting_ack'))
    r.send('C-c',label='quit-after-admission-cancellation')
    r.wait(lambda s:s.get('quit') is True)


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
    case('slice-a-controls', controls, extra={'SSH_TTY':'/synthetic/e2e'})
    case('slice-a-confirm', confirm, extra={'SQUAD_DEBATE_CONFIRM_USD': '0.000001'})
    for key in ('Enter', 'y', 'C-c'):
        case('slice-a-followup-' + key, lambda r, k=key: followup(r, k))
    case('slice-a-error', error_controls, 'auth-401')
    for kind in ('keycheck', 'catalogwait', 'modelscan'):
        case('slice-a-' + kind, lambda r, k=kind: setup_wait(r, k),
             'wizard-paid' if kind == 'catalogwait' else 'wizard-free', setup=True)
    for mode, topic in (('debate', 'case'), ('census', 'censusreport'), ('crosscheck', 'crosscheckreport')):
        case('slice-a-report-' + mode, lambda r, m=mode, t=topic: report(r, m, t))
    case('slice-a-detail', lambda r: panel(r, 'debate', 'F7'))
    case('slice-a-grid', lambda r: panel(r, 'crosscheck', 'F5'))
    case('slice-a-human', human)
    case('slice-a-modelcheck', modelcheck)
    case('slice-a-credits', credits)
    case('slice-a-admission', admission, 'stream-barrier')


def main():
    """Run just this slice while the merger owns whole-inventory regeneration.

    This does not waive the shared runner's staleness gate. The standalone
    report explicitly records it, and cannot claim coverage outside this file.
    """
    import argparse
    import subprocess
    import traceback
    from harness import Run, cost_key

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--only', nargs='+', help='Journey prefixes; omitted slice rows remain NOT_RUN')
    args = parser.parse_args()
    binary, out = args.binary.resolve(), args.output.resolve()
    out.mkdir(parents=True, exist_ok=False)
    root = Path(__file__).resolve().parents[2]
    started, rows = time.monotonic(), []
    check = subprocess.run([sys.executable, str(Path(__file__).with_name('tui_inventory.py')), '--check'],
                           capture_output=True, text=True)
    manifest = {
        'source_commit': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip(),
        'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
        'fixture_sha256': hashlib.sha256((binary.parent / 'examples/mock_openrouter').read_bytes()).hexdigest(),
        'driver_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        'mapping_sha256': hashlib.sha256(MAPPING.read_bytes()).hexdigest(),
        'only': args.only,
        'inventory_check_exit': check.returncode,
        'inventory_check_output': check.stdout + check.stderr,
    }

    def execute(name, ids, fn, defect=None):
        if args.only and not any(name.startswith(prefix) for prefix in args.only):
            return
        begin = time.monotonic()
        try:
            fn()
            status, error = ('XPASS' if defect else 'PASS'), None
        except Exception as exc:
            expected = {'TUI-A-CASE-FOCUS': 'Could not focus case',
                        'TUI-A-GRID-COMPLETE': 'completed-grid-collapsed: rendered expectation missed'}
            status = 'XFAIL' if defect and isinstance(exc, AssertionError) and str(exc).startswith(expected[defect]) else 'FAIL'
            error = str(exc)
            (out / (name + '-traceback.txt')).write_text(traceback.format_exc())
        rows.append(dict(journey=name, feature_ids=ids, status=status, error=error,
                         defect=defect, seconds=round(time.monotonic() - begin, 3)))
        (out / 'journeys.json').write_text(json.dumps(rows, indent=2) + '\n')
        print(status, name, error or '', flush=True)

    def kit_case(name, size, scenario, fn, extra=None, setup=False):
        r = Run(binary, out / (name + '-' + str(size[0]) + 'x' + str(size[1])), size, scenario, setup, extra)
        try:
            fn(r)
            r.restore()
        finally:
            r.close()

    register(execute, kit_case, [(80, 24), (120, 36)])
    features = []
    for identifier, group in json.loads(MAPPING.read_text()).items():
        evidence = [row for row in rows if identifier in row['feature_ids']]
        statuses = {row['status'] for row in evidence}
        status = ('NOT_FEATURE' if group.startswith('not-feature:') else
                  'NOT_RUN' if len(evidence) != 2 else
                  'PASS' if statuses == {'PASS'} else
                  'XFAIL' if statuses == {'XFAIL'} else 'FAIL')
        features.append(dict(id=identifier, test=group, status=status,
                             journeys=[row['journey'] for row in evidence]))
    result = dict(manifest=manifest, seconds=round(time.monotonic() - started, 3),
                  features=features, journeys=rows)
    (out / 'results.json').write_text(json.dumps(result, indent=2) + '\n')
    return int(any(row['status'] != 'PASS' for row in rows))


if __name__ == '__main__':
    raise SystemExit(main())
