"""Published-binary rehearsal: owned tmux, rendered markers and quiescent screens.

Polling intervals only sample the screen. They never decide that an app action
has completed: every transition requires its named marker and stable text.
"""
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import sqlite3
import subprocess
import sys
import threading
import time
import uuid

import provider

HERE = Path(__file__).resolve().parent


class Run:
    def __init__(self, binary, out, size, capture=False):
        self.binary, self.out, self.size = Path(binary), Path(out), size
        self.out.mkdir(parents=True, mode=0o700)
        self.home = self.out / 'home'
        self.home.mkdir(mode=0o700)
        self.results = self.out / 'results'
        self.results.mkdir()
        self.data = self.out / 'data'
        self.socket = 'squad-demo-' + uuid.uuid4().hex
        self.window = None
        self.service = provider.server()
        self.thread = threading.Thread(target=self.service.serve_forever, daemon=True)
        self.thread.start()
        self.env = {'PATH': os.environ['PATH'], 'HOME': str(self.home), 'XDG_CONFIG_HOME': str(self.home / 'config'),
                    'XDG_DATA_HOME': str(self.home / 'data'), 'TERM': 'xterm-256color', 'COLORTERM': 'truecolor',
                    'OPENROUTER_API_KEY': 'synthetic-demo-credential',
                    'OPENROUTER_BASE_URL': f'http://127.0.0.1:{self.service.server_port}/api/v1/',
                    'SQUAD_JUDGE_MODEL': 'fixture/judge', 'SQUAD_JUDGE_FALLBACKS': 'member0,member1,member2,member3',
                    'SQUAD_DAILY_MAX_USD': '200', 'SQUAD_DEBATE_CONFIRM_USD': '1000', 'SQUAD_ROUNDS': '1',
                    'SQUAD_FX': 'off', 'SQUAD_THEME': 'dark', 'SQUAD_REVIEW_STATE': str(self.out / 'states.jsonl'),
                    **{f'SQUAD_MODEL_MEMBER{i}': f'fixture/member{i}' for i in range(4)}}
        try:
            self.tm('new-session', '-d', '-s', 'demo', '-x', str(size[0]), '-y', str(size[1]))
            self.tm('set-option', '-g', 'status', 'off')
            self.tm('set-option', '-g', 'remain-on-exit', 'on')
            self.tm('set-option', '-s', 'escape-time', '10')
            if capture and sys.platform == 'darwin':
                sys.path.insert(0, str(HERE.parent / 'review-kit/v2'))
                import mac_capture
                self.window = mac_capture.launch(shlex.join([shutil.which('tmux'), '-L', self.socket, 'attach', '-t', 'demo']), *size)
                subprocess.run(['osascript', '-e', f'tell application "Terminal" to set background color of selected tab of (first window whose id is {self.window}) to {{3000,4000,6000}}'], check=True)
                (self.out / 'native-metadata.json').write_text(json.dumps(mac_capture.metadata(self.window), indent=2))
        except BaseException:
            self.close()
            raise

    def tm(self, *args):
        return subprocess.check_output(['tmux', '-L', self.socket, *args], text=True)

    def screen(self):
        return self.tm('capture-pane', '-p', '-t', 'demo')

    def wait(self, marker, timeout=100, changed_from=None):
        predicate = marker if callable(marker) else lambda text: marker in text
        end = time.monotonic() + timeout
        previous, since = None, time.monotonic()
        while time.monotonic() < end:
            text = self.screen()
            if text != previous:
                previous, since = text, time.monotonic()
            if text != changed_from and predicate(text) and time.monotonic() - since >= .25:
                return text
            if (self.out / 'exit-status').exists():
                raise RuntimeError('App exited before marker: ' + str(marker))
            time.sleep(.025)
        self.shot('deadline')
        raise TimeoutError('Rendered marker not reached: ' + str(marker))

    def shot(self, name):
        (self.out / (name + '.txt')).write_text(self.screen().rstrip() + '\n')
        if self.window is not None:
            import mac_capture
            mac_capture.capture(self.window, self.out / (name + '.png'))

    def key(self, key):
        self.tm('send-keys', '-t', 'demo', key)

    def transition(self, key, marker, timeout=100):
        before = self.screen()
        self.key(key)
        return self.wait(marker, timeout, changed_from=before)

    def launch(self, command=None):
        (self.out / 'exit-status').unlink(missing_ok=True)
        if command is None:
            command = [str(self.binary), '--env-file', '/dev/null', '--data-dir', str(self.data),
                       '--no-ping', '--no-catalog-update', '--theme', 'dark']
        wrapper = self.out / 'launch.private.sh'
        wrapper.write_text('#!/bin/sh\n' + shlex.join(['env', '-i', *[f'{k}={v}' for k, v in self.env.items()], *command]) +
                           '\ndemo_rc=$?\nprintf "%s" "$demo_rc" > ' + shlex.quote(str(self.out / 'exit-status')) + '\n')
        wrapper.chmod(0o700)
        self.tm('respawn-pane', '-k', '-t', 'demo', '-c', str(self.results), str(wrapper))

    def quit(self):
        self.key('C-c')
        end = time.monotonic() + 10
        while not (self.out / 'exit-status').exists():
            text = self.screen()
            if 'discard and quit' in text:
                self.key('y')
            if time.monotonic() > end:
                raise TimeoutError('Owned app did not quit')
            time.sleep(.025)
        if (self.out / 'exit-status').read_text() != '0':
            raise RuntimeError('Owned app exited unsuccessfully')

    def close(self):
        try:
            if self.window is not None:
                import mac_capture
                mac_capture.close(self.window)
        finally:
            subprocess.run(['tmux', '-L', self.socket, 'kill-server'], check=False, stdout=subprocess.DEVNULL)
            self.service.shutdown()
            self.service.server_close()
            self.thread.join()


def checkpoint(run, name):
    target = run.out / 'checkpoints' / name
    shutil.copytree(run.data, target, ignore=shutil.ignore_patterns('*.db', '*-wal', '*-shm'))
    for source in run.data.rglob('*.db'):
        with closing(sqlite3.connect(f'file:{source}?mode=ro', uri=True)) as src, closing(sqlite3.connect(target / source.relative_to(run.data))) as dst:
            src.backup(dst)
    return target


RESULTS = [('BlowUp', 'Congratulations!'), ('Patch', 'Blow it up tested the plan'),
           ('Nancy', 'Champion patched the plan'), ('Prd', 'Negative Nancy revised and tested the plan'),
           ('Read', 'PRD saved:')]


def settled(run, expected):
    # A saved path and the expected result are required. "Saving result" is
    # explicitly excluded: a menu can appear before its durable file exists.
    return run.wait(lambda text: expected in text and 'Now what?' in text
                    and ('Saved to ' in text or 'PRD saved:' in text) and 'Saving result' not in text)


def prepare(binary, out, size, capture=False):
    from prepare import launcher
    run = Run(binary, out, size, capture)
    try:
        run.launch()
        run.wait('What are you here to do?')
        # A rendered root proves startup finished; development builds emit a
        # structural state before that screen. No timeout guesses capability.
        channel = run.out / 'states.jsonl'
        state_channel = bool(channel.exists() and channel.stat().st_size)
        driver = 'rendered-screen'
        print(f'DRIVER {driver} · development state channel {"available" if state_channel else "absent"} · {size[0]}x{size[1]} · Python loopback fixture', flush=True)
        run.shot('01-root')
        run.transition('Enter', 'Tournament')
        run.transition('Enter', 'Enter the question or goal')
        brief = 'Design a public status page for a model-routing API'
        run.tm('send-keys', '-t', 'demo', '-l', brief)
        run.wait(brief)
        run.transition('Enter', lambda text: 'everyone' in text.lower() or 'Everyone' in text)
        run.key('Enter')
        run.wait('Shorter plans for all')
        run.shot('02-shorter-plans')
        run.key('Enter')
        checkpoints = {}
        for index, (action, result) in enumerate(RESULTS):
            settled(run, result)
            run.shot(f'{index + 3:02d}-{action}')
            target = checkpoint(run, action)
            name = 'resume.sh' if action == 'Read' else f'resume-{action}.sh'
            launcher(binary, target, run.env, run.out / name, run.results)
            checkpoints[action] = str(target)
            if action == 'Read':
                break
            next_marker = ('Use an extractive summary' if action == 'Prd' else
                           lambda text: any(label in text for label in ('Continue to admission', 'Run this step')))
            run.transition('Enter', next_marker)
            run.shot(f'admission-{action}')
            run.key('Enter')
        run.transition('Enter', 'Result ·')
        run.shot('08-reader')
        run.transition('End', 'End of document')
        run.shot('09-reader-end')
        run.transition('d', 'Run details')
        run.shot('10-run-details')
        run.transition('Escape', 'Result ·')
        run.transition('Escape', 'Now what?')
        run.quit()
        # Verify actual generated launchers, each with a newly owned provider.
        verified = []
        for action, result in RESULTS:
            name = 'resume.sh' if action == 'Read' else f'resume-{action}.sh'
            run.launch([str(run.out / name)])
            settled(run, result)
            expected = {'BlowUp': '[b]', 'Patch': '[p]', 'Nancy': '[n]', 'Prd': '[w]', 'Read': '[v]'}[action]
            if '> ' + expected not in run.screen():
                raise AssertionError('Wrong highlighted checkpoint action: ' + action)
            run.shot('resumed-' + action)
            if action == 'Nancy':
                run.transition('F7', 'patching instead')
                run.shot('resumed-failover')
                run.transition('Escape', 'Now what?')
            run.quit()
            verified.append(name)
        manifest = {'kind': 'offline fixture; synthetic replies and prices', 'driver': driver,
                    'state_channel': state_channel, 'daily_max_usd': 200,
                    'provider': str(HERE / 'provider.py'), 'binary': str(binary),
                    'binary_sha256': hashlib.sha256(Path(binary).read_bytes()).hexdigest(),
                    'size': list(size), 'theme': 'dark', 'data': checkpoints['Read'],
                    'resume': str(run.out / 'resume.sh'), 'checkpoints': checkpoints, 'verified_launchers': verified,
                    'prd': [str(p) for p in run.results.glob('*prd*.md')]}
        (run.out / 'demo.json').write_text(json.dumps(manifest, indent=2) + '\n')
        print('PASS five checkpoint launchers · saved PRD · ' + str(run.out), flush=True)
    finally:
        run.close()
