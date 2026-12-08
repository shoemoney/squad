"""Offline reproduction of review item 9; accepts the squad executable as argv[1]."""
import fcntl
import struct
import termios
import http.server
import os
import pathlib
import pty
import select
import signal
import sqlite3
import subprocess
import sys
import tempfile
import threading
import time


class SlowCatalog(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        time.sleep(30)
        self.send_response(200)
        self.end_headers()
        try:
            self.wfile.write(b'{"data":[]}')
        except BrokenPipeError:
            pass

    def log_message(self, *_):
        pass


with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), SlowCatalog)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 32, 100, 0, 0))
    child = subprocess.Popen(
        [sys.argv[1], '--env-file', '/dev/null', '--data-dir', str(root / 'data')],
        stdin=slave, stdout=slave, stderr=slave, cwd=root,
        preexec_fn=lambda: (os.setsid(), fcntl.ioctl(0, termios.TIOCSCTTY, 0)),
        env={'PATH': '/usr/bin:/bin', 'HOME': directory, 'TERM': 'xterm-256color',
             'OPENROUTER_API_KEY': 'offline-fixture-key',
             'OPENROUTER_BASE_URL': f'http://127.0.0.1:{server.server_port}/api/v1/',
             'SQUAD_MODEL_A': 'fixture/a', 'SQUAD_MODEL_B': 'fixture/b'},
    )
    os.close(slave)
    try:
        raw = b''
        deadline = time.monotonic() + 15
        while b'Resolving' not in raw and time.monotonic() < deadline:
            if select.select([master], [], [], 0.1)[0]:
                raw += os.read(master, 65536)
        assert b'Resolving' in raw, f'startup screen was never rendered: {raw!r}'
        child.send_signal(signal.SIGTERM)
        code = child.wait(timeout=10)
        index = sqlite3.connect(root / 'data/sessions.db')
        rows = index.execute('SELECT id FROM sessions').fetchall()
        assert code == 143, code
        assert len(rows) == 1, rows
        store = root / 'data/sessions' / rows[0][0] / 'squad.db'
        db = sqlite3.connect(store)
        has_events = db.execute("SELECT COUNT(*) FROM sqlite_master WHERE name='events'").fetchone()[0]
        messages = db.execute("SELECT COUNT(*) FROM events WHERE kind='user.message'").fetchone()[0] if has_events else 0
        assert messages == 0, messages
        print(f'REPRODUCED: exit={code}, indexed sessions={len(rows)}, messages={messages}; empty startup allocation remains')
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        os.close(master)
        server.shutdown()
