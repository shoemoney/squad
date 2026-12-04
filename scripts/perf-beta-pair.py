#!/usr/bin/env python3
"""Extend perf-event-loop's direct PTY probe with interleaved beta/release runs.

Requires pyte; production binaries, private state, the existing offline provider
and macOS egress_connect interposer. Never inherits caller provider settings.
"""
import argparse
import codecs
import ctypes
from contextlib import closing
import fcntl
import hashlib
import http.client
import http.server
import json
import os
from pathlib import Path
import pty
import re
import shlex
import shutil
import signal
import sqlite3
import socketserver
import statistics
import struct
import subprocess as sp
import tempfile
import termios
import threading
import time
import uuid
import urllib.parse

import pyte


class TaskInfo(ctypes.Structure):
    _fields_ = [(n, ctypes.c_uint64) for n in
                ('virtual', 'resident', 'user', 'system', 'threads_user', 'threads_system')]
    _fields_ += [('counters', ctypes.c_int32 * 12)]


class Timebase(ctypes.Structure):
    _fields_ = [('numer', ctypes.c_uint32), ('denom', ctypes.c_uint32)]


lib = ctypes.CDLL('/usr/lib/libproc.dylib')
base = Timebase()
ctypes.CDLL('/usr/lib/libSystem.B.dylib').mach_timebase_info(ctypes.byref(base))


def cpu(pid):
    info = TaskInfo()
    assert lib.proc_pidinfo(pid, 4, 0, ctypes.byref(info), ctypes.sizeof(info)) == ctypes.sizeof(info)
    return (info.user + info.system) * base.numer / base.denom / 1e9


class Terminal:
    def __init__(self, command, env, cwd, profile=None):
        self.screen = pyte.Screen(120, 36)
        self.stream = pyte.Stream(self.screen)
        self.decoder = codecs.getincrementaldecoder('utf-8')('replace')
        self.lock = threading.Lock()
        self.frames = 0
        self.first = None
        self.raw = b''
        self.master, slave = pty.openpty()
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 36, 120, 0, 0))
        def session():
            os.setsid()
            fcntl.ioctl(0, termios.TIOCSCTTY, 0)
        self.start = time.perf_counter()
        child_env = dict(env, KIT2_PROFILE_STOP='1') if profile else env
        self.proc = sp.Popen(command, env=child_env, cwd=cwd, stdin=slave, stdout=slave,
                             stderr=slave, preexec_fn=session)
        os.close(slave)
        self.reader = threading.Thread(target=self.read, daemon=True)
        self.reader.start()
        self.profiler = None
        if profile:
            self.profiler = sp.Popen(['sample', str(self.proc.pid), '1', '1', '-mayDie', '-file', str(profile)],
                                     stdout=sp.DEVNULL, stderr=sp.DEVNULL)
            time.sleep(.5)
            os.kill(self.proc.pid, signal.SIGCONT)

    def read(self):
        while True:
            try:
                data = os.read(self.master, 1024 * 1024)
            except OSError:
                return
            if not data:
                return
            with self.lock:
                self.raw += data
                self.stream.feed(self.decoder.decode(data))
                self.frames = len(re.findall(rb'\x1b\[\?25[hl]', self.raw))
                # TerminalGuard hides the cursor once during setup. The next
                # cursor command terminates a Ratatui draw; ignore setup alone.
                if self.first is None and self.frames >= 2 and any(line.strip() for line in self.screen.display):
                    self.first = (time.perf_counter() - self.start) * 1000
            if b'\x1b[6n' in data:
                os.write(self.master, b'\x1b[1;1R')
            if b'\x1b[c' in data:
                os.write(self.master, b'\x1b[?1;2c')
            if b'\x1b[?u' in data:
                os.write(self.master, b'\x1b[?0u')

    def text(self):
        with self.lock:
            return '\n'.join(self.screen.display)

    def wait(self, predicate, timeout=20):
        start = time.perf_counter()
        while not predicate():
            if time.perf_counter() - start > timeout:
                raise RuntimeError('PTY timeout: ' + self.text())
            time.sleep(.001)
        return (time.perf_counter() - start) * 1000

    def send(self, text):
        os.write(self.master, text.encode())

    def close(self):
        self.send('\x03')
        # wait4 retains the kernel's per-process high-water RSS (bytes on macOS).
        timer = threading.Timer(5, lambda: os.kill(self.proc.pid, 9))
        timer.start()
        try:
            _, status, usage = os.wait4(self.proc.pid, 0)
            self.proc.returncode = os.waitstatus_to_exitcode(status)
        finally:
            timer.cancel()
        self.reader.join(timeout=2)
        if self.profiler:
            self.profiler.wait(timeout=5)
        os.close(self.master)
        return usage.ru_maxrss / 1024


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--beta', type=Path, required=True)
    parser.add_argument('--trunk', type=Path, required=True)
    parser.add_argument('--guard', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--runs', type=int, default=20)
    parser.add_argument('--lines', default='0,1000,10000')
    parser.add_argument('--max-load', type=float, help='wait before each side until 1m and 5m load are below this value')
    parser.add_argument('--cases', default='cli,terminal,store,catalog')
    parser.add_argument('--profile', action='store_true', help='separate diagnostic run: sample session listing')
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    builds = {'beta': args.beta.resolve(), 'trunk': args.trunk.resolve()}
    rows = []
    def emit(build, run, metric, value, **extra):
        row = dict(build=build, run=run, metric=metric, value=value,
                   load=os.getloadavg(), **extra)
        rows.append(row)
        with (args.out / 'raw.jsonl').open('a') as file:
            file.write(json.dumps(row) + '\n')
    manifest = {name: dict(path=str(binary), bytes=binary.stat().st_size,
                           sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
                for name, binary in builds.items()}
    (args.out / 'binaries.json').write_text(json.dumps(manifest, indent=2))
    with tempfile.TemporaryDirectory(prefix='squad-speed-') as temporary:
        root = Path(temporary)
        provider = sp.Popen([str(args.trunk.parent / 'examples/mock_openrouter'),
                             '--scenario', 'slow', '--members', '1', '--delay-ms', '50'],
                            stdout=sp.PIPE, stderr=sp.DEVNULL, text=True,
                            env={'PATH': os.environ['PATH']})
        try:
            fixture = {}
            for line in provider.stdout:
                if line.startswith('export '):
                    key, value = line[7:].strip().split('=', 1)
                    fixture[key] = shlex.split(value)[0]
                    if key == 'SQUAD_DEBATE_CONFIRM_USD':
                        break
            port = re.search(r'127.0.0.1:(\d+)', fixture['OPENROUTER_BASE_URL'])[1]
            upstream = urllib.parse.urlsplit(fixture['OPENROUTER_BASE_URL'])
            class Relay(http.server.BaseHTTPRequestHandler):
                slow = False
                def log_message(self, *_):
                    pass
                def do_GET(self):
                    self.forward()
                def do_POST(self):
                    self.forward()
                def forward(self):
                    connection = http.client.HTTPConnection('127.0.0.1', int(port))
                    body = self.rfile.read(int(self.headers.get('Content-Length', 0)))
                    connection.request(self.command, self.path, body, {'Content-Type': 'application/json'})
                    response = connection.getresponse()
                    data = response.read()
                    content_type = response.getheader('Content-Type', '')
                    with (args.out / 'relay.jsonl').open('a') as log:
                        log.write(json.dumps(dict(path=self.path, content_type=content_type,
                                                  slow=Relay.slow, bytes=len(data))) + '\n')
                    self.send_response(response.status)
                    self.send_header('Content-Type', content_type)
                    self.end_headers()
                    paced = Relay.slow and 'event-stream' in content_type
                    parts = []
                    if paced:
                        for event in data.replace(b'\r\n', b'\n').split(b'\n\n'):
                            if not event:
                                continue
                            value = None
                            if event.startswith(b'data: {'):
                                value = json.loads(event[6:])
                            content = (value or {}).get('choices', [{}])[0].get('delta', {}).get('content') if (value or {}).get('choices') else None
                            if isinstance(content, str) and content:
                                for char in content:
                                    value['choices'][0]['delta']['content'] = char
                                    parts.append(b'data: ' + json.dumps(value).encode() + b'\r\n\r\n')
                            else:
                                parts.append(event + b'\r\n\r\n')
                    else:
                        parts = [data]
                    try:
                        for part in parts:
                            self.wfile.write(part)
                            self.wfile.flush()
                            if part.startswith(b'data:') and paced:
                                time.sleep(.05)
                    except (BrokenPipeError, ConnectionResetError):
                        pass
                    finally:
                        connection.close()
            class Server(http.server.ThreadingHTTPServer):
                daemon_threads = True
                def server_bind(self):
                    socketserver.TCPServer.server_bind(self)
                    self.server_name = 'localhost'
                    self.server_port = self.server_address[1]
            relay = Server(('127.0.0.1', 0), Relay)
            threading.Thread(target=relay.serve_forever, daemon=True).start()
            fixture['OPENROUTER_BASE_URL'] = f'http://127.0.0.1:{relay.server_port}{upstream.path}'
            home = root / 'home'
            home.mkdir()
            env = dict(fixture)
            env.update(PATH=os.environ['PATH'], HOME=str(home), TERM='xterm-256color',
                       LANG='en_US.UTF-8', COLORTERM='truecolor', SQUAD_THEME='dark',
                       SQUAD_FX='off', XDG_CONFIG_HOME=str(home / 'config'),
                       XDG_DATA_HOME=str(home / 'data'))
            env.update(DYLD_INSERT_LIBRARIES=str(args.guard.resolve()),
                       KIT2_EGRESS_LOG=str(args.out.resolve() / 'egress.jsonl'),
                       KIT2_ALLOWED_DESTINATIONS=f'127.0.0.1:{relay.server_port}')
            def command(binary, data, *tail):
                return [str(binary), '--env-file', '/dev/null', '--data-dir', str(data),
                        '--no-ping', *tail]
            def cli(binary, data, *tail):
                start = time.perf_counter()
                profile = args.profile and (data.name.endswith('-catalog') or tail[0] in ('--version', '--help'))
                launch = command(binary, data, *tail)
                child_env = dict(env, KIT2_PROFILE_STOP='1') if profile else env
                child = sp.Popen(launch, env=child_env, cwd=root,
                                 stdout=sp.PIPE, stderr=sp.PIPE)
                profiler = None
                if profile:
                    profiler = sp.Popen(['sample', str(child.pid), '1', '1', '-mayDie', '-file',
                                         str(args.out.resolve() / f'{binary.parent.parent.name}-{data.name}-{tail[0]}-{time.monotonic_ns()}-sample.txt')],
                                        stdout=sp.DEVNULL, stderr=sp.DEVNULL)
                    time.sleep(.5)
                    os.kill(child.pid, signal.SIGCONT)
                stdout, stderr = child.communicate(timeout=30)
                elapsed = (time.perf_counter() - start) * 1000
                if profiler:
                    profiler.wait(timeout=10)
                if child.returncode:
                    raise RuntimeError(f'CLI exit {child.returncode}: {stderr.decode()}')
                return elapsed, stdout
            seeds = {}
            for name, binary in builds.items():
                data = root / (name + '-seed')
                cli(binary, data, 'send', '@member0 seed')
                seeds[name] = data
            # Derive synthetic markdown from canonical, provider-completed events.
            for name, data in seeds.items():
                dbpath = next(data.glob('sessions/*/squad.db'))
                with closing(sqlite3.connect(dbpath)) as db:
                    (args.out / (name + '-schema.json')).write_text(json.dumps(dict(
                        user_version=db.execute('PRAGMA user_version').fetchone()[0])))
                for lines in (1000, 10000):
                    dest = root / f'{name}-{lines}'
                    shutil.copytree(data, dest)
                    path = next(dest.glob('sessions/*/squad.db'))
                    paragraph = ['## Evidence', '', 'A **bounded** queue preserves ordering.',
                                 '```rust', 'fn answer() -> u32 { 42 }', '```',
                                 '| item | value |', '| --- | --- |', '| queue | 42 |', '']
                    body = '\n'.join((paragraph * (lines // 10))) + '\n'
                    assert len(body.splitlines()) == lines
                    with closing(sqlite3.connect(path)) as db, db:
                        seq, raw = db.execute("SELECT seq,payload FROM events WHERE kind='message.final' LIMIT 1").fetchone()
                        payload = json.loads(raw)
                        payload['content'] = body
                        db.execute('UPDATE events SET payload=? WHERE seq=?', (json.dumps(payload), seq))
                        db.execute('UPDATE history SET content=? WHERE event_seq=?', (body, seq))
                        assert db.execute('PRAGMA integrity_check').fetchone()[0] == 'ok'
            if 'catalog' in args.cases.split(','):
                for name, data in seeds.items():
                    catalog = root / (name + '-catalog')
                    shutil.copytree(data, catalog)
                    source = next(data.glob('sessions/*'))
                    for _ in range(199):
                        identity = str(uuid.uuid4())
                        dest = catalog / 'sessions' / identity
                        shutil.copytree(source, dest)
                        with closing(sqlite3.connect(dest / 'squad.db')) as db, db:
                            db.execute('UPDATE session_meta SET id=?', (identity,))
                    _, output = cli(builds[name], catalog, 'sessions', '--json')
                    assert output.count(b'"id"') >= 200
            for run in range(args.runs):
                for name, binary in builds.items():
                    while args.max_load is not None and max(os.getloadavg()[:2]) > args.max_load:
                        time.sleep(5)
                    emit(name, run, 'binary_bytes', binary.stat().st_size)
                    if 'cli' in args.cases.split(','):
                        for flag in ('--version', '--help'):
                            elapsed, _ = cli(binary, root / 'unused', flag)
                            emit(name, run, flag + '_ms', elapsed)
                    if {'terminal', 'startup'} & set(args.cases.split(',')):
                        for lines in map(int, args.lines.split(',')):
                            data = root / f'run-{name}-{run}-{lines}'
                            if lines:
                                shutil.copytree(root / f'{name}-{lines}', data)
                            profile = args.out.resolve() / f'{name}-{lines}-startup-sample.txt' if args.profile else None
                            terminal = Terminal(command(binary, data, *(['-r'] if lines else [])), env, root, profile)
                            try:
                                terminal.wait(lambda: terminal.first is not None)
                                emit(name, run, f'first_frame_{lines}_ms', terminal.first)
                                terminal.wait(lambda: 'input' in terminal.text().lower())
                                # Both revisions offer the same chat shortcut on the welcome screen.
                                if 'Just chat' in terminal.text():
                                    terminal.send('c')
                                terminal.wait(lambda: 'input' in terminal.text().lower() and 'Just chat' not in terminal.text())
                                if lines:
                                    terminal.wait(lambda: 'queue' in terminal.text())
                                emit(name, run, f'room_ready_{lines}_ms', (time.perf_counter()-terminal.start)*1000)
                                if 'startup' in args.cases.split(','):
                                    continue
                                time.sleep(1)
                                terminal.send('warmup')
                                terminal.wait(lambda: 'armup' in terminal.text())
                                terminal.send('\x15')
                                terminal.wait(lambda: 'armup' not in terminal.text())
                                key_samples = []
                                draft = ''
                                for key in range(20):
                                    marker = chr(ord('a') + key)
                                    draft += marker
                                    start = time.perf_counter()
                                    terminal.send(marker)
                                    terminal.wait(lambda: '> ' + draft in terminal.text())
                                    key_samples.append((time.perf_counter()-start)*1000)
                                terminal.send('\x15')
                                terminal.wait(lambda: draft not in terminal.text())
                                emit(name, run, f'keypress_{lines}_ms', statistics.median(key_samples), samples=key_samples)
                                if lines:
                                    scroll = []
                                    for _ in range(20):
                                        n = terminal.frames
                                        start = time.perf_counter()
                                        terminal.send('\x1b[5~')
                                        terminal.wait(lambda: terminal.frames > n)
                                        scroll.append((time.perf_counter()-start)*1000)
                                    emit(name, run, f'scroll_{lines}_ms', statistics.median(scroll), samples=scroll)
                                else:
                                    Relay.slow = True
                                    terminal.send('@member0 Explain a bounded queue\r')
                                    terminal.wait(lambda: 'SOURCE_' in terminal.text() and 'streaming' in terminal.text())
                                    start, used, n = time.perf_counter(), cpu(terminal.proc.pid), terminal.frames
                                    time.sleep(.5)
                                    elapsed, used = time.perf_counter()-start, cpu(terminal.proc.pid)-used
                                    with closing(sqlite3.connect(next(data.glob('sessions/*/squad.db')))) as db:
                                        active = db.execute('SELECT count(*) FROM attempts WHERE ended_at IS NULL').fetchone()[0]
                                    if not active:
                                        (args.out / 'failed-stream.txt').write_text(terminal.text())
                                        with closing(sqlite3.connect(next(data.glob('sessions/*/squad.db')))) as db:
                                            (args.out / 'failed-attempts.json').write_text(json.dumps(db.execute('SELECT started_at,ended_at FROM attempts').fetchall()))
                                    assert active > 0, 'stream window includes completion'
                                    window = dict(seconds=elapsed, frames=terminal.frames-n,
                                                  cpu_seconds=used, active_attempts=active)
                                    emit(name, run, 'stream_fps', (terminal.frames-n)/elapsed, **window)
                                    emit(name, run, 'stream_cpu_percent', 100*used/elapsed, **window)
                                    def completed():
                                        with closing(sqlite3.connect(next(data.glob('sessions/*/squad.db')))) as db:
                                            return db.execute("SELECT count(*) FROM events WHERE kind='message.final'").fetchone()[0] == 1
                                    terminal.wait(completed)
                                    with closing(sqlite3.connect(next(data.glob('sessions/*/squad.db')))) as db:
                                        payload = json.loads(db.execute("SELECT payload FROM events WHERE kind='message.final'").fetchone()[0])
                                        assert payload['content'] == 'SOURCE_fixture/member0'
                            finally:
                                peak = terminal.close()
                                Relay.slow = False
                                emit(name, run, f'peak_rss_{lines}_kib', peak)
                    if 'store' in args.cases.split(','):
                        probe = binary.parent / 'examples/speed_open'
                        for case in ('empty', 'populated', 'upgrade'):
                            if case == 'upgrade' and name == 'beta':
                                continue
                            path = root / f'{name}-{case}-{run}.db'
                            if case != 'empty':
                                source = next((root / f'{"beta" if case == "upgrade" else name}-10000').glob('sessions/*/squad.db'))
                                shutil.copyfile(source, path)
                            result = sp.run([str(probe), str(path)], env=env, cwd=root, capture_output=True, text=True, check=True)
                            measured = json.loads(result.stdout)
                            emit(name, run, f'store_{case}_ms', measured['open_ms'], events=measured['events'])
                    if 'catalog' in args.cases.split(','):
                        for count, data in [(0, root / f'empty-catalog-{name}-{run}'),
                                            (200, root / (name + '-catalog'))]:
                            elapsed, output = cli(binary, data, 'sessions', '--json')
                            if count:
                                assert output.count(b'"id"') >= count
                            emit(name, run, f'catalog_{count}_ms', elapsed)
                    print(f'completed {run+1}/{args.runs} {name}', flush=True)
        finally:
            if 'relay' in locals():
                relay.shutdown()
                relay.server_close()
            provider.terminate()
            provider.wait(timeout=5)
    audit = [json.loads(line) for line in (args.out / 'egress.jsonl').read_text().splitlines()]
    assert audit and any(row['kind'] == 'collector-ready' for row in audit)
    assert all(row.get('allowed', True) for row in audit), 'forbidden egress attempted'
    summary = {}
    for metric in sorted({row['metric'] for row in rows}):
        summary[metric] = {}
        for name in builds:
            values = sorted(row['value'] for row in rows if row['metric'] == metric and row['build'] == name)
            if values:
                summary[metric][name] = dict(n=len(values), median=statistics.median(values),
                                             p10=values[len(values)//10], p90=values[len(values)*9//10],
                                             minimum=min(values), maximum=max(values))
    (args.out / 'summary.json').write_text(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
