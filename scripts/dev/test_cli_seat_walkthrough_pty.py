"""Real keyboard proof: SQUAD_BIN=/absolute/squad python3 -m unittest -v <this file>.

Standard library only; isolated synthetic login, no provider calls. The optional
SQUAD_P6_EVIDENCE directory receives the rendered terminal screens.
"""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import tempfile
import termios
import time
import unittest


class Screen:
    """Small VT cursor/grid reader, sufficient for crossterm's plain test output."""
    def __init__(self):
        self.rows = [[' '] * 80 for _ in range(24)]
        self.x = self.y = 0
        self.pending = ''

    def feed(self, value):
        self.pending += value
        while self.pending:
            if self.pending.startswith('\x1b['):
                match = re.match(r'\x1b\[([0-9;?]*)([ -/]*)([@-~])', self.pending)
                if not match:
                    return
                args = [int(n or 0) for n in match[1].lstrip('?').split(';')]
                cmd = match[3]
                if cmd in 'Hf':
                    self.y = max(0, (args[0] or 1) - 1)
                    self.x = max(0, (args[1] if len(args) > 1 else 1) - 1)
                elif cmd == 'J' and args[0] in (2, 3):
                    self.rows = [[' '] * 80 for _ in range(24)]
                elif cmd == 'K':
                    for x in range(self.x if args[0] == 0 else 0, 80):
                        if self.y < 24:
                            self.rows[self.y][x] = ' '
                elif cmd in 'ABCD':
                    n = args[0] or 1
                    if cmd == 'A': self.y = max(0, self.y - n)
                    if cmd == 'B': self.y += n
                    if cmd == 'C': self.x += n
                    if cmd == 'D': self.x = max(0, self.x - n)
                self.pending = self.pending[match.end():]
                continue
            if self.pending[0] == '\x1b':
                if len(self.pending) < 2:
                    return
                self.pending = self.pending[2:]
                continue
            c, self.pending = self.pending[0], self.pending[1:]
            if c == '\r': self.x = 0
            elif c == '\n': self.y += 1
            elif c >= ' ':
                if self.y < 24 and self.x < 80:
                    self.rows[self.y][self.x] = c
                self.x += 1

    def text(self):
        return '\n'.join(''.join(row) for row in self.rows)


class WalkthroughPTY(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not os.environ.get('SQUAD_BIN'):
            raise RuntimeError('SQUAD_BIN is required: build squad and set its absolute path; PTY proof cannot skip')

    def run_session(self, setup=False, invalid=False, cancel=False, keep=False, auth_mode="oauth", shadow=False, paths=False, unsupported=False, disable=False, debate=None):
        with tempfile.TemporaryDirectory(prefix='squad-seats-pty-') as root:
            root = Path(root)
            home, work, outside = (root / n for n in ('home', 'work', 'outside'))
            for directory in (home, work, outside): directory.mkdir()
            auth = home / '.config/muse/auth.json'
            auth.parent.mkdir(parents=True)
            auth.write_text(json.dumps({'providers': {'meta': {'mechanism': auth_mode}}}))
            binary = outside / 'fake-muse'
            binary.write_text('''#!/usr/bin/python3
# https://api.meta.ai/muse-launcher.sh
import sys,json
args=sys.argv[1:]
if args==['--version']: print('Muse Code 1.4.28 (1.4.28-R10562.1)'); sys.exit(0)
if args==['--help']: print('--disable-shell --disable-write --contributor-mode'); sys.exit(0)
if args==['usage','--json']: print(json.dumps({'allowance':{'tier':'Muse Code Power Usage'}})); sys.exit(0)
if args==['config','status','--json']: print(json.dumps({'schema_version':1,'sources':[{'source_class':'system_file','plane':'policy','state':'absent'}]})); sys.exit(0)
sys.exit(17)
''')
            if cancel:
                binary.write_text(binary.read_text().replace("import sys,json", "import sys,json,time").replace("if args==['--version']:", "if args==['--version']: time.sleep(60);"))
            if unsupported:
                binary.write_text(binary.read_text().replace('Muse Code 1.4.28 (1.4.28-R10562.1)', 'Muse Code 0.0.1'))
            binary.chmod(0o700)
            if paths:
                candidate = outside / 'muse'
                candidate.write_bytes(binary.read_bytes()); candidate.chmod(0o700)
            (outside / '.muse-version').write_text('fixture')
            (outside / 'muse-bin-fixture').write_text('synthetic payload')
            env = {'PATH': '/usr/bin:/bin', 'HOME': str(home), 'XDG_CONFIG_HOME': str(home / '.config'), 'TERM': 'xterm-256color', 'NO_COLOR': '1'}
            if paths: env['PATH'] = str(outside) + ':' + env['PATH']
            if disable:
                saved_file = home / '.config/squad/seats.env'
                saved_file.parent.mkdir(parents=True, exist_ok=True)
                saved_file.write_text('SQUAD_SEAT_GEMINI=muse\nSQUAD_DEBATE_SEAT_A=muse\n')
            if shadow:
                config = home / '.config/squad/.env'
                config.parent.mkdir(parents=True, exist_ok=True)
                config.write_text('SQUAD_SEAT_GEMINI=openrouter # shadow fixture\n')
            if not setup: env['OPENROUTER_API_KEY'] = 'synthetic-terminal-key'
            if invalid: env['SQUAD_SEAT_GEMINI'] = 'invalid-seat-backend'
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
            args = [os.environ['SQUAD_BIN']] + (['setup'] if setup else [])
            proc = subprocess.Popen(args, cwd=work, env=env, stdin=slave, stdout=slave, stderr=slave, start_new_session=True)
            os.close(slave)
            screen = Screen()
            raw = bytearray()

            def pump():
                if select.select([master], [], [], .05)[0]:
                    try: data = os.read(master, 65536)
                    except OSError: return
                    raw.extend(data)
                    screen.feed(data.decode('utf-8', 'replace'))

            def wait(text):
                end = time.monotonic() + 15
                while time.monotonic() < end:
                    pump()
                    if text in screen.text(): return
                self.fail('Missing screen: ' + text + '\n' + screen.text())

            def send(value):
                os.write(master, value)
                until = time.monotonic() + .15
                while time.monotonic() < until: pump()

            def capture(name):
                if os.environ.get('SQUAD_P6_EVIDENCE'):
                    out = Path(os.environ['SQUAD_P6_EVIDENCE']); out.mkdir(parents=True, exist_ok=True)
                    (out / (name + '-80x24.txt')).write_text(screen.text() + '\n')

            file = home / '.config/squad/seats.env'
            try:
                if setup:
                    wait('OpenRouter'); send(b'synthetic-setup-key\r')
                    if invalid:
                        proc.wait(timeout=15)
                        self.assertEqual(proc.returncode, 0)
                        self.assertTrue((home / '.config/squad/.env').exists())
                        self.assertFalse(file.exists())
                        return
                else:
                    wait('Plan My Idea'); send(b'S')
                wait('Optional CLI seats'); capture('tui-home')
                if disable:
                    before = file.read_bytes()
                    send(b'2'); wait('Disable listed CLI seats and Save'); capture('tui-disable-confirm')
                    send(b'\x1b'); wait('Optional CLI seats'); self.assertEqual(file.read_bytes(), before)
                    return
                if keep:
                    send(b'\r'); wait('All seats stay on OpenRouter. Nothing was written.')
                    self.assertFalse(file.exists())
                    send(b'\r')
                    self.assertEqual(proc.wait(timeout=10), 0)
                    self.assertTrue((home / '.config/squad/.env').exists())
                    return
                send(b'2')
                wait('1. Pick a seat'); capture('tui-seats'); send((debate.encode() + b'\r') if debate else b'1')
                wait('2. Pick a CLI'); capture('tui-backends')
                if paths:
                    send(b'clau\r'); wait('3. Confirm the path'); capture('tui-path-missing')
                    send(b'\r'); wait('Install the qualified'); capture('tui-install')
                    send(b'\x1b'); wait('2. Pick a CLI')
                send(b'muse\r')
                wait('3. Confirm the path')
                if paths: capture('tui-path-found')
                send(str(binary).encode() + b'\r')
                if unsupported:
                    wait('3. Install an admitted version'); capture('tui-unsupported')
                    send(b'1'); wait('6. Save'); send(b'\x1b'); wait('2. Pick a CLI')
                    send(b'\x1b'); wait('1. Pick a seat'); self.assertFalse(file.exists())
                    return
                if cancel:
                    wait('Checking CLI seat'); send(b'\x1b'); wait('2. Pick a CLI')
                    self.assertFalse(file.exists())
                    return
                wait('3. Confirm the interpreter'); capture('tui-interpreter'); send(b'\r'); wait('4. Pick a model'); capture('tui-model'); send(b'fixture-model'); capture('tui-model-typed'); send(b'\r')
                wait('5. Check the login'); send(b'1')
                if auth_mode != 'oauth':
                    wait('Sign in with your plan' if auth_mode == 'api_key' else 'Check again (after you sign in)')
                    capture('tui-api-billing' if auth_mode == 'api_key' else 'tui-logged-out')
                    self.assertFalse(file.exists())
                    auth.write_text(json.dumps({'providers': {'meta': {'mechanism': 'oauth'}}}))
                    if auth_mode == 'api_key':
                        send(b'1'); wait('muse login'); send(b'1')
                    else: send(b'1')
                wait('6. Save'); capture('tui-save'); self.assertFalse(file.exists())
                send(b'\x1b'); wait('5. Check the login'); self.assertFalse(file.exists())
                send(b'1'); wait('6. Save'); send(b'1')
                if shadow:
                    wait('Show me the line to remove'); capture('tui-shadow-first'); send(b'1'); wait('Keep it and return to Save')
                    capture('tui-shadow')
                    self.assertEqual(screen.text().count('Keep it and return to Save'), 1)
                    self.assertFalse(file.exists())
                    send(b'1'); wait('6. Save'); send(b'1')
                wait('Seats saved')
                capture('tui-saved')
                saved = file.read_text()
                self.assertIn('SQUAD_CLI_MUSE_MODEL="fixture-model"', saved)
                self.assertIn('SQUAD_CLI_MUSE_SHA256=', saved)
                if debate:
                    role = {'Debater A':'A','Debater B':'B','Debate judge':'JUDGE'}[debate]
                    self.assertIn('SQUAD_DEBATE_SEAT_' + role + '="muse"', saved)
                send(b'\x1b')
                if setup: self.assertEqual(proc.wait(timeout=10), 0)
                else: wait('Plan My Idea')
                self.assertEqual(file.read_text(), saved)
            finally:
                proc.terminate()
                try: proc.wait(timeout=5)
                except subprocess.TimeoutExpired: proc.kill(); proc.wait()
                os.close(master)

    def test_terminal_post_health_escape_then_save(self):
        self.run_session()

    def test_setup_walkthrough_post_health_escape_then_save(self):
        self.run_session(setup=True)

    def test_optional_setup_failure_preserves_key_and_exits_successfully(self):
        self.run_session(setup=True, invalid=True)

    def test_setup_back_cancels_inflight_confirmation(self):
        self.run_session(setup=True, cancel=True)

    def test_setup_first_enter_keeps_openrouter_without_writing(self):
        self.run_session(setup=True, keep=True)

    def test_terminal_shadow_line_choices_and_save(self):
        self.run_session(shadow=True)

    def test_terminal_api_billing_model_and_plan_recheck(self):
        self.run_session(auth_mode='api_key')

    def test_terminal_logged_out_model_and_plan_recheck(self):
        self.run_session(auth_mode='missing')

    def test_path_found_missing_and_install_decisions(self):
        self.run_session(paths=True)

    def test_unsupported_openrouter_escape_back_twice(self):
        self.run_session(unsupported=True)

    def test_disable_confirm_back_keeps_saved_debate_seats(self):
        self.run_session(disable=True)


    def test_terminal_debate_seats_assign_save_and_keep_escape_atomic(self):
        for role in ['Debater A', 'Debater B', 'Debate judge']:
            with self.subTest(role=role):
                self.run_session(debate=role)

    def test_setup_debate_judge_assigns_after_key_setup(self):
        self.run_session(setup=True, debate='Debate judge')
