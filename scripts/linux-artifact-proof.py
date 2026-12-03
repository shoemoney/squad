#!/usr/bin/env python3
"""Exercise an uninstrumented Squad release using only Python's standard library.

Run a separately owned happy mock_openrouter fixture with --members 3, then:
  python3 scripts/linux-artifact-proof.py --binary /path/to/squad \
    --root /new/proof-directory --fixture-url http://127.0.0.1:PORT/api/v1/

The root MUST NOT exist. Logs, terminal captures, reports and checks.json remain
there even on failure. No inherited configuration, credentials or proxy variables
enter Squad. Only the public catalog check accesses the Internet, without a key.
The fixture is owned by the caller; this script never stops it or builds anything.

Optional, separate destructive check of an explicitly supplied installed binary:
  python3 scripts/linux-artifact-proof.py --binary /owned/install/bin/squad \
    --root /new/uninstall-proof --uninstall --installer /path/to/install.sh
This invokes bash install.sh --uninstall --dir /owned/install/bin. It does not
reinstall the binary. Run it AFTER the main proof, never against a shared install.
"""

import argparse
import codecs
import contextlib
import errno
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import re
import select
import shutil
import sqlite3
import struct
import subprocess
import sys
import termios
import time
import unicodedata
from urllib.parse import urlsplit


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def stop(process):
    """Reap only our child, never a process group or caller's fixture."""
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=4)
        except subprocess.TimeoutExpired:
            process.kill()
    process.wait(timeout=4)


class Screen:
    """Small incremental VT text screen, sufficient for Crossterm diff output.

    Keep the original bytes as evidence too. Stripping escapes alone concatenates
    unrelated cursor-positioned fragments and cannot reliably match a TUI screen.
    """
    def __init__(self, write, rows=42, cols=140):
        self.write, self.rows, self.cols = write, rows, cols
        self.lines = [[' '] * cols for _ in range(rows)]
        self.x = self.y = 0
        self.pending = ''
        self.decoder = codecs.getincrementaldecoder('utf-8')('replace')

    def text(self):
        return '\n'.join(''.join(row).rstrip() for row in self.lines)

    def csi(self, params, final):
        nums = [int(p) if p.isdigit() else 0 for p in params.lstrip('?=>').split(';')]
        n = (nums[0] if nums else 0) or 1
        if final in 'Hf':
            self.y = min(self.rows - 1, n - 1)
            self.x = min(self.cols - 1, (nums[1] if len(nums) > 1 and nums[1] else 1) - 1)
        elif final == 'G': self.x = min(self.cols - 1, n - 1)
        elif final == 'd': self.y = min(self.rows - 1, n - 1)
        elif final == 'A': self.y = max(0, self.y - n)
        elif final == 'B': self.y = min(self.rows - 1, self.y + n)
        elif final == 'C': self.x = min(self.cols - 1, self.x + n)
        elif final == 'D': self.x = max(0, self.x - n)
        elif final == 'J':
            mode = nums[0]
            if mode in (2, 3): self.lines = [[' '] * self.cols for _ in range(self.rows)]
            elif mode == 0:
                self.lines[self.y][self.x:] = [' '] * (self.cols - self.x)
                for row in range(self.y + 1, self.rows): self.lines[row] = [' '] * self.cols
        elif final == 'K':
            mode = nums[0]
            a, b = (0, self.cols) if mode == 2 else ((0, self.x + 1) if mode == 1 else (self.x, self.cols))
            self.lines[self.y][a:b] = [' '] * (b - a)
        elif final == 'c': self.write(b'\x1b[?1;2c')  # VT100 primary device attributes
        elif final == 'n' and params == '6':
            self.write(('\x1b[%d;%dR' % (self.y + 1, self.x + 1)).encode())
        elif final == 'u' and params == '?': self.write(b'\x1b[?0u')
        elif final == 'p' and params == '?2026$': self.write(b'\x1b[?2026;2$y')

    def feed(self, data):
        text = self.pending + self.decoder.decode(data)
        self.pending = ''
        i = 0
        while i < len(text):
            char = text[i]
            if char == '\x1b':
                if i + 1 == len(text): break
                if text[i + 1] == '[':
                    match = re.match(r'\x1b\[([0-?]*[ -/]*)([@-~])', text[i:])
                    if not match: break
                    self.csi(*match.groups())
                    i += len(match.group())
                    continue
                if text[i + 1] == ']':
                    match = re.match(r'\x1b\](.*?)(?:\x07|\x1b\\)', text[i:], re.S)
                    if not match: break
                    if match.group(1) == '11;?':
                        self.write(b'\x1b]11;rgb:1010/1010/1010\x1b\\')
                    i += len(match.group())
                    continue
                i += 2
                continue
            if char == '\r': self.x = 0
            elif char == '\n':
                self.y += 1
                if self.y == self.rows:
                    self.lines.pop(0)
                    self.lines.append([' '] * self.cols)
                    self.y -= 1
            elif char == '\b': self.x = max(0, self.x - 1)
            elif char == '\t': self.x = min(self.cols - 1, (self.x // 8 + 1) * 8)
            elif ord(char) >= 32 and char != '\x7f':
                if unicodedata.combining(char):
                    if self.x: self.lines[self.y][self.x - 1] += char
                else:
                    width = 2 if unicodedata.east_asian_width(char) in ('W', 'F') else 1
                    self.lines[self.y][min(self.x, self.cols - 1)] = char
                    if width == 2 and self.x + 1 < self.cols: self.lines[self.y][self.x + 1] = ''
                    self.x = min(self.cols - 1, self.x + width)
            i += 1
        self.pending = text[i:]


class Terminal:
    def __init__(self, proof, name, args):
        self.proof, self.name = proof, name
        self.master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 42, 140, 0, 0))

        def session():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)

        command = proof.command(args)
        (proof.root / (name + '-command.json')).write_text(json.dumps(command))
        try:
            self.process = subprocess.Popen(command, env=proof.env,
                                            cwd=proof.cwd, stdin=slave, stdout=slave,
                                            stderr=slave, preexec_fn=session, close_fds=True)
        finally:
            os.close(slave)
        self.log = (proof.root / (name + '.ansi')).open('wb')
        self.screen = Screen(self.write)
        self.eof = False

    def write(self, data):
        os.write(self.master, data)

    def pump(self, timeout=.1):
        if self.eof: return
        if select.select([self.master], [], [], timeout)[0]:
            try:
                data = os.read(self.master, 65536)
            except OSError as error:
                if error.errno != errno.EIO: raise
                data = b''
            if not data:
                self.eof = True
                return
            self.log.write(data)
            self.log.flush()
            self.screen.feed(data)

    def snapshot(self, label):
        (self.proof.root / (self.name + '-' + label + '.txt')).write_text(self.screen.text())

    def wait(self, predicate, label, timeout=None):
        end = time.monotonic() + (timeout or self.proof.timeout)
        while time.monotonic() < end:
            self.pump()
            if predicate(self.screen.text()):
                self.snapshot(label)
                return
            require(self.process.poll() is None, 'PTY exited before ' + label)
        self.snapshot('deadline-' + label)
        raise TimeoutError('PTY deadline waiting for ' + label)

    def quit(self):
        self.write(b'\x03')
        end = time.monotonic() + 10
        while self.process.poll() is None and time.monotonic() < end:
            self.pump()
            if 'discard and quit' in self.screen.text().lower(): self.write(b'y')
        require(self.process.poll() == 0, 'PTY did not quit successfully with Ctrl+C')

    def close(self):
        stop(self.process)
        self.log.close()
        os.close(self.master)


class Proof:
    def __init__(self, args):
        self.args, self.timeout = args, args.timeout
        self.binary = Path(args.binary).resolve(strict=True)
        self.root = Path(args.root).absolute()
        self.root.mkdir(mode=0o700, parents=True, exist_ok=False)
        self.cwd = self.root / 'working'
        self.cwd.mkdir()
        self.data = self.root / 'data'
        self.env = self.environment('fixture', not args.uninstall)
        self.checks = []
        self.session = self.contest = None
        self.save()

    def environment(self, name, fixture):
        home = self.root / (name + '-home')
        home.mkdir(mode=0o700)
        env = {'PATH': '/usr/local/bin:/usr/bin:/bin', 'HOME': str(home),
               'XDG_CONFIG_HOME': str(home / 'config'), 'XDG_DATA_HOME': str(home / 'data'),
               'XDG_CACHE_HOME': str(home / 'cache'), 'TMPDIR': str(self.root),
               'TERM': 'xterm-256color', 'LANG': 'C.UTF-8'}
        if fixture:
            env.update({'OPENROUTER_API_KEY': 'fixture-key',
                        'OPENROUTER_BASE_URL': self.args.fixture_url,
                        'SQUAD_JUDGE_MODEL': 'fixture/judge',
                        'SQUAD_JUDGE_FALLBACKS': ','.join('member%d' % i for i in range(self.args.members)),
                        'SQUAD_ROUNDS': '1', 'SQUAD_DAILY_MAX_USD': '200',
                        'SQUAD_DEBATE_CONFIRM_USD': '100', 'SQUAD_FX': 'off', 'SQUAD_THEME': 'dark',
                        **{'SQUAD_MODEL_MEMBER%d' % i: 'fixture/member%d' % i for i in range(self.args.members)}})
        return env

    def command(self, args, data=None, catalog=False):
        return [str(self.binary), '--env-file', '/dev/null', '--data-dir', str(data or self.data),
                '--no-ping', *([] if catalog else ['--no-catalog-update']), *args]

    def save(self):
        (self.root / 'checks.json').write_text(json.dumps({
            'schemaVersion': 1, 'binary': str(self.binary), 'checks': self.checks,
            'fixture': self.args.fixture_url, 'members': self.args.members,
            'next': 'Inspect failed check logs; rerun into a NEW root after correcting the cause.',
        }, indent=2) + '\n')

    def check(self, name, function):
        start = time.monotonic()
        row = {'check': name, 'status': 'running'}
        self.checks.append(row)
        self.save()
        try:
            row['evidence'] = function()
            row['status'] = 'pass'
        except Exception as error:
            row.update(status='fail', error='%s: %s' % (type(error).__name__, error))
        finally:
            row['seconds'] = round(time.monotonic() - start, 3)
            self.save()
        print('%s %s' % (row['status'].upper(), name), flush=True)
        return row['status'] == 'pass'

    def run(self, name, args, env=None, data=None, catalog=False, codes=(0,)):
        command = self.command(args, data, catalog)
        (self.root / (name + '-command.json')).write_text(json.dumps(command))
        with (self.root / (name + '.stdout')).open('wb') as out, (self.root / (name + '.stderr')).open('wb') as err:
            process = subprocess.Popen(command, cwd=self.cwd, env=env or self.env,
                                       stdin=subprocess.DEVNULL, stdout=out, stderr=err)
            try:
                code = process.wait(timeout=self.timeout)
            finally:
                stop(process)
        text = (self.root / (name + '.stdout')).read_text(errors='replace')
        require(code in codes, '%s exit %s; see %s.stderr' % (name, code, name))
        return text

    def doctor(self, keyed):
        env = dict(self.env)
        if not keyed: env.pop('OPENROUTER_API_KEY')
        name = 'doctor-configured' if keyed else 'doctor-missing-key'
        text = self.run(name, ['doctor', '--setup-status'], env=env, codes=(0,) if keyed else (1,))
        status = 'ready' if keyed else 'missing_api_key'
        require('SQUAD_DOCTOR_STATUS=' + status in text, 'Wrong doctor setup status')
        return {'status': status, 'log': name + '.stdout'}

    def database(self):
        databases = list(self.data.glob('sessions/*/squad.db'))
        require(len(databases) == 1, 'Expected exactly one saved session database')
        return databases[0]

    def completed(self):
        databases = list(self.data.glob('sessions/*/squad.db'))
        if len(databases) != 1: return False
        try:
            with contextlib.closing(sqlite3.connect('file:' + str(databases[0]) + '?mode=ro', uri=True)) as db:
                row = db.execute("SELECT contest_id,active,state_json FROM contests WHERE kind='tournament' ORDER BY rowid DESC LIMIT 1").fetchone()
        except sqlite3.OperationalError:
            return False
        if not row: return False
        state = json.loads(row[2])
        if not row[1] and state.get('state') == 'COMPLETE':
            self.contest = row[0]
            return True
        if not row[1]: raise AssertionError('Tournament terminal state: ' + row[2])
        return False

    def tournament(self):
        terminal = Terminal(self, 'tournament', ['--guided'])
        try:
            terminal.wait(lambda text: 'What are you here to do?' in text, 'startup')
            terminal.write(b'\x1b')
            terminal.wait(lambda text: 'What are you here to do?' not in text, 'chat')
            terminal.write(b'@all $tournament Propose a service\r')
            terminal.wait(lambda text: self.completed() and 'Now what?' in text
                          and 'Saved to ' in text and 'Saving result' not in text, 'saved-result')
            reports = [p for p in self.cwd.glob('*.md') if p.stat().st_size]
            require(reports, 'No saved TUI report in owned working directory')
            require(any(p.read_text().startswith('# ') for p in reports), 'TUI report missing Markdown title')
            terminal.quit()
        finally:
            terminal.close()
        database = self.database()
        self.session = database.parent.name
        with contextlib.closing(sqlite3.connect('file:' + str(database) + '?mode=ro', uri=True)) as db:
            require(db.execute('PRAGMA integrity_check').fetchone() == ('ok',), 'DB integrity check failed')
            rows = db.execute('SELECT status,count(*) FROM work WHERE contest_id=? GROUP BY status', (self.contest,)).fetchall()
            require(rows and all(status == 'completed' for status, _ in rows), 'Unsettled/failed tournament work: ' + repr(rows))
            state = json.loads(db.execute('SELECT state_json FROM contests WHERE contest_id=?', (self.contest,)).fetchone()[0])
            require(len(state.get('survivors', [])) == 1, 'Completed tournament lacks one survivor')
            champion = db.execute("SELECT payload FROM events WHERE kind='tournament.champion' ORDER BY seq DESC LIMIT 1").fetchone()
            require(champion is not None, 'No committed tournament.champion event')
            require(state['survivors'][0] in champion[0], 'Champion event and survivor disagree')
            require(any(self.contest in p.read_text() for p in reports), 'Saved report does not identify the completed contest')
            (self.root / 'tournament-state.json').write_text(json.dumps(state, indent=2))
        return {'session': self.session, 'contest': self.contest, 'work': rows,
                'reports': [str(p.relative_to(self.root)) for p in reports], 'database': str(database),
                'terminal': 'stdlib pty; controlling terminal; 140x42'}

    def export(self):
        output = self.root / 'exported-tournament.md'
        self.run('export', ['--resume=' + self.session, 'export', 'tournament', self.contest, '-o', str(output)])
        text = output.read_text()
        require(text.startswith('# ') and len(text) > 100, 'Export is empty or lacks a Markdown title')
        require(self.contest in text, 'Export does not identify the completed contest')
        return {'path': str(output), 'bytes': output.stat().st_size}

    def send(self):
        database = self.database()
        with contextlib.closing(sqlite3.connect('file:' + str(database) + '?mode=ro', uri=True)) as db:
            before = db.execute('SELECT COALESCE(MAX(seq),0) FROM events').fetchone()[0]
        text = self.run('headless-send', ['--resume=' + self.session, '--json', 'send', '@member0 Hello from the Linux artifact proof'])
        events = [json.loads(line) for line in text.splitlines() if line.strip()]
        require(events and not any(e.get('type') == 'error' for e in events), 'Headless send emitted error/no JSON events')
        require(any(e.get('type') == 'ack' for e in events), 'Headless send did not acknowledge submission')
        require(any(e.get('type') == 'usage.total' and e.get('calls', 0) > 0 for e in events),
                'Headless send did not finish a provider call')
        with contextlib.closing(sqlite3.connect('file:' + str(database) + '?mode=ro', uri=True)) as db:
            finals = db.execute("SELECT count(*) FROM events WHERE seq>? AND kind='message.final'", (before,)).fetchone()[0]
            require(finals > 0, 'No durable final reply from headless send')
        return {'jsonLines': len(events), 'log': 'headless-send.stdout', 'session': self.session}

    def resume(self):
        before = sorted(str(p) for p in self.data.glob('sessions/*/squad.db'))
        terminal = Terminal(self, 'resume', ['--resume=' + self.session, '--guided'])
        try:
            terminal.wait(lambda text: 'Resumed:' in text and 'Input' in text and 'SOURCE_fixture/member0' in text, 'loaded')
            terminal.quit()
        finally:
            terminal.close()
        require(before == sorted(str(p) for p in self.data.glob('sessions/*/squad.db')), 'Resume created another session')
        require(self.completed(), 'Resume lost completed tournament')
        return {'session': self.session, 'capture': 'resume-loaded.txt'}

    def mcp(self):
        with (self.root / 'mcp.stderr').open('wb') as err, (self.root / 'mcp.jsonl').open('w') as transcript:
            process = subprocess.Popen(self.command(['--resume=' + self.session, 'mcp']), cwd=self.cwd,
                                       env=self.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=err)
            pending = b''

            def write(value):
                transcript.write('> ' + json.dumps(value) + '\n'); transcript.flush()
                process.stdin.write(json.dumps(value).encode() + b'\n'); process.stdin.flush()

            def call(ident, method, params):
                nonlocal pending
                write({'jsonrpc': '2.0', 'id': ident, 'method': method, 'params': params})
                end = time.monotonic() + self.timeout
                while time.monotonic() < end:
                    while b'\n' in pending:
                        line, pending = pending.split(b'\n', 1)
                        if not line.strip(): continue
                        value = json.loads(line)
                        transcript.write('< ' + json.dumps(value) + '\n'); transcript.flush()
                        if value.get('id') == ident:
                            require('error' not in value, 'MCP RPC error: ' + repr(value))
                            return value['result']
                    if select.select([process.stdout], [], [], .1)[0]:
                        chunk = os.read(process.stdout.fileno(), 65536)
                        require(chunk, 'MCP closed stdout before response')
                        pending += chunk
                    require(process.poll() is None, 'MCP exited before response')
                raise TimeoutError('MCP deadline for ' + method)

            try:
                init = call(1, 'initialize', {'protocolVersion': '2025-11-25', 'capabilities': {},
                                             'clientInfo': {'name': 'linux-artifact-proof', 'version': '1'}})
                require(init.get('serverInfo') and init.get('protocolVersion'), 'Invalid MCP initialize response')
                write({'jsonrpc': '2.0', 'method': 'notifications/initialized'})
                listing = call(2, 'tools/list', {})
                names = [tool['name'] for tool in listing['tools']]
                require('squad_roster' in names, 'squad_roster missing from tools/list')
                roster = call(3, 'tools/call', {'name': 'squad_roster', 'arguments': {}})
                require(not roster.get('isError'), 'Roster tool returned isError')
                rendered = json.dumps(roster)
                require('fixture/member0' in rendered and 'fixture/member%d' % (self.args.members - 1) in rendered,
                        'MCP roster does not contain configured fixture members')
                process.stdin.close()
                process.wait(timeout=10)
                require(process.returncode == 0, 'MCP did not exit cleanly on EOF')
                return {'protocolVersion': init['protocolVersion'], 'tools': len(names), 'safeCall': 'squad_roster'}
            finally:
                stop(process)

    def catalog(self):
        env = self.environment('keyless-catalog', False)
        data = self.root / 'catalog-data'
        self.run('keyless-catalog', ['catalog', '--refresh'], env=env, data=data, catalog=True)
        evidence = []
        for name in ('models', 'hints'):
            path = data / 'catalog' / (name + '.json')
            require(path.is_file(), 'Actual HTTPS ' + name + ' fetch did not create a cache; fallback is not proof')
            cache = json.loads(path.read_text())
            body = json.loads(cache['body'])
            require(cache.get('fetched_at', 0) > 0 and body, 'Empty downloaded ' + name + ' cache')
            evidence.append({'cache': str(path), 'bytes': path.stat().st_size})
        require(not list(data.glob('sessions/*')), 'Keyless catalog unexpectedly allocated a room')
        return {'keyPresent': False, 'freshHome': env['HOME'], 'downloads': evidence}

    def uninstall(self):
        require(not Path(self.args.binary).is_symlink(), 'Use the real disposable installed binary, not a symlink')
        require(self.binary.name == 'squad', 'Uninstall requires an installed binary named squad')
        installer = Path(self.args.installer).resolve(strict=True)
        bash = shutil.which('bash', path=self.env['PATH'])
        require(bash, 'Installer requires bash; install it before running this separate check')
        command = [bash, str(installer), '--uninstall', '--dir', str(self.binary.parent)]
        with (self.root / 'uninstall.stdout').open('wb') as out, (self.root / 'uninstall.stderr').open('wb') as err:
            process = subprocess.Popen(command, cwd=self.cwd, env=self.env, stdin=subprocess.DEVNULL, stdout=out, stderr=err)
            try:
                require(process.wait(timeout=self.timeout) == 0, 'Installer uninstall failed; see uninstall.stderr')
            finally:
                stop(process)
        require(not self.binary.exists(), 'Installer left installed binary in place')
        return {'removed': str(self.binary), 'installer': str(installer)}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--binary', required=True)
    parser.add_argument('--root', required=True, help='New directory, must not already exist')
    parser.add_argument('--fixture-url')
    parser.add_argument('--members', type=int, choices=range(3, 13), default=3)
    parser.add_argument('--timeout', type=float, default=180, help='Per-check deadline in seconds')
    parser.add_argument('--uninstall', action='store_true', help='Only check version and uninstall the supplied installed binary')
    parser.add_argument('--installer', help='Installer script for the separate --uninstall proof')
    args = parser.parse_args()
    if args.timeout <= 0: parser.error('--timeout must be positive')
    if args.uninstall:
        if not args.installer: parser.error('--uninstall requires --installer')
    else:
        url = urlsplit(args.fixture_url or '')
        if (url.scheme != 'http' or url.hostname not in ('127.0.0.1', '::1') or not url.port
                or url.path != '/api/v1/' or url.username or url.password or url.query or url.fragment):
            parser.error('--fixture-url must be http://127.0.0.1:PORT/api/v1/ (or IPv6 loopback)')
    proof = Proof(args)
    def version():
        output = proof.run('version', ['--version']).strip()
        require(output.startswith('squad '), 'Binary did not identify itself as Squad')
        digest = hashlib.sha256()
        with proof.binary.open('rb') as binary:
            for chunk in iter(lambda: binary.read(1024 * 1024), b''): digest.update(chunk)
        return {'output': output, 'sha256': digest.hexdigest()}
    proof.check('version', version)
    def help_check():
        output = proof.run('help', ['--help'])
        require('doctor' in output and 'send' in output and 'mcp' in output, 'Incomplete CLI help')
        return {'log': 'help.stdout'}
    proof.check('help', help_check)
    if args.uninstall:
        proof.check('installed-binary-uninstall', proof.uninstall)
    else:
        proof.check('doctor-missing-key', lambda: proof.doctor(False))
        proof.check('doctor-configured', lambda: proof.doctor(True))
        if proof.check('pty-tournament', proof.tournament):
            for name, function in [('export', proof.export), ('headless-send', proof.send),
                                   ('session-resume', proof.resume), ('mcp-stdio', proof.mcp)]:
                proof.check(name, function)
        else:
            for name in ('export', 'headless-send', 'session-resume', 'mcp-stdio'):
                proof.checks.append({'check': name, 'status': 'not_run', 'reason': 'PTY tournament prerequisite failed'})
            proof.save()
        proof.check('keyless-https-catalog', proof.catalog)
        proof.checks.append({'check': 'installed-binary-uninstall', 'status': 'not_run',
                             'reason': 'Separate destructive mode: --uninstall --installer PATH with a disposable installed --binary'})
        proof.save()
    failed = any(row['status'] in ('fail', 'running') or (row['status'] == 'not_run' and row['check'] != 'installed-binary-uninstall') for row in proof.checks)
    print('Evidence: ' + str(proof.root / 'checks.json'))
    print('Next: ' + ('inspect failed logs, correct the cause, rerun with a new --root; or stop.' if failed
                      else 'retain the proof; optionally run separate --uninstall proof on a disposable install; or stop.'))
    return 1 if failed else 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError) as error:
        print('FAIL: %s. Next: correct the input/path and rerun with a new --root, or stop.' % error, file=sys.stderr)
        sys.exit(1)
