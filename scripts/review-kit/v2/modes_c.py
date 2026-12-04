"""Text-only, structural-state journeys for the six modes-c review modes.

Run under drive.sh's loopback-only namespace (see modes-a report). Uses only
synthetic fixture exports, a private HOME and --env-file /dev/null.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor, as_completed
import hashlib
import json
import os
import re
from pathlib import Path
import shlex
import sqlite3
import subprocess
import sys
import time

from core import Journal, Segments
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from provider import Provider

MODES = ['debug', 'trace', 'probe', 'crosscheck', 'readback', 'tune']
BREAK = ['blow_it_up', 'negative_nancy', 'grill'] + MODES
MATERIAL = {
    'debug': 'Requests stall after deployment\n--\nInspect local logs only',
    'trace': 'How long are records retained?\n--\nRecords are retained for thirty days.',
    'probe': 'A machine rattles after startup. Investigate without opening the case.',
    'crosscheck': 'Keep jobs in a bounded queue. Authenticate requests. Retain daily backups.\n--\nPrevent data loss and recover failed jobs.',
    'readback': 'The service retains records. The operator deletes backups. The client retries requests.',
    'tune': 'Answer in one concise sentence\n--\nSummarize a support ticket',
}


class Journey:
    def __init__(self, args, mode, case, size):
        self.args, self.mode, self.case = args, mode, case
        self.cols, self.rows = map(int, size.split('x'))
        self.out = Path(args.output).resolve() / f'{mode}-{case}-{size}'
        self.out.mkdir(parents=True, exist_ok=False)
        for name in ('home', 'data', 'results'):
            (self.out/name).mkdir()
        self.journal = Journal(self.out/'events.jsonl')
        self.provider = Provider(Path(args.provider).resolve(), self.out, 'modes-a')
        self.provider.review_kind = mode
        self.socket = f'modes-c-{os.getpid()}'
        self.n, self.previous, self.offset, self.state = 0, None, 0, {}
        self.pending_help = False
        self.segments = Segments(self.journal, self.out, self.tm, self.cols, self.rows)

    def tm(self, *args):
        return subprocess.check_output(['tmux', '-L', self.socket, *map(str, args)],
                                       text=True, stderr=subprocess.DEVNULL)

    def capture(self, label, force=False):
        text = self.tm('capture-pane', '-p', '-t', 'review')
        if text != self.previous or force:
            self.n += 1
            stem = f'{self.n:04d}-{label}'
            (self.out/f'{stem}.txt').write_text(text)
            self.journal.emit('capture', frame=stem, state=self.state)
            self.previous = text
        return text

    def observe(self):
        path = self.out/'state.jsonl'
        if path.exists():
            with path.open() as f:
                f.seek(self.offset)
                while True:
                    start = f.tell()
                    line = f.readline()
                    if not line.endswith('\n'):
                        self.offset = start
                        break
                    self.state = json.loads(line)['state']
                    self.offset = f.tell()
        return self.state

    def wait(self, predicate, label, timeout=90):
        deadline = time.monotonic()+timeout
        while time.monotonic() < deadline:
            state = self.observe()
            text = self.capture(label)
            pending = (self.mode == 'debug' and '/answer O1' in text or
                       self.mode == 'readback' and 'READ IT BACK' in text and 'waiting for you' in text)
            if pending and self.args.pending_help and not self.pending_help:
                self.pending_help = True
                self.send('F1', label='pending-mode-help')
                self.send('NPage', label='pending-help-page')
                self.send('Escape', label='close-pending-help')
            if self.mode == 'debug' and '/answer O1' in text and state.get('id') != 'decision.ready':
                self.command('/answer O1 resolver returned no address')
            if self.mode == 'readback' and 'READ IT BACK' in text and 'waiting for you' in text and state.get('id') != 'decision.ready':
                self.command('/continue' if self.args.leave_open else '1a 2a 3a')
            state = self.observe()
            text = self.capture(label)
            if predicate(state, text):
                time.sleep(.15)
                return self.capture(label, True)
            time.sleep(.08)
        self.capture('TIMEOUT', True)
        raise TimeoutError(f'{self.mode}/{self.case}: {label}: {self.state}')

    def send(self, key=None, text=None, label='key'):
        self.journal.emit('dispatch', key=key, text=text)
        self.tm('send-keys', '-t', 'review', *(['-l', text] if text is not None else [key]))
        time.sleep(.15)
        self.observe()
        return self.capture(label, True)

    def launch(self, resume=False):
        path=self.out/'state.jsonl'
        if path.exists():path.rename(self.out/('state-'+str(time.monotonic_ns())+'.jsonl'))
        self.state = {}
        self.offset = 0
        env = {'PATH': os.environ['PATH'], 'HOME': str(self.out/'home'),
               'XDG_CONFIG_HOME': str(self.out/'home/config'),
               'XDG_DATA_HOME': str(self.out/'home/data'), 'TERM': 'xterm-256color',
               'LANG': 'C.UTF-8', 'SQUAD_REVIEW_STATE': str(self.out/'state.jsonl'),
               **self.provider.exports}
        command = ['env', '-i', *[f'{k}={v}' for k,v in env.items()],
                   str(Path(self.args.binary).resolve()), '--env-file', '/dev/null',
                   '--data-dir', str(self.out/'data')]
        if resume:
            command += ['-r']
        else:
            self.tm('new-session', '-d', '-s', 'review', '-x', self.cols, '-y', self.rows,
                    '-c', self.out/'results', 'sleep infinity')
            self.tm('set-option', '-g', 'status', 'off')
            self.tm('set-option', '-g', 'remain-on-exit', 'on')
        self.tm('respawn-pane', '-k', '-t', 'review', '-c', self.out/'results', shlex.join(command))
        self.segments.attach('review', Path(__file__).resolve().parents[1]/'record.py', sys.executable)
        self.journal.emit('launch', resume=resume)

    def wait_for_exit(self):
        self.wait(lambda state, text: state.get('quit') is True and
                  self.tm('display-message', '-p', '-t', 'review', '#{pane_dead}').strip() == '1',
                  'quit', 10)
        return self.tm('display-message', '-p', '-t', 'review', '#{pane_dead_status}').strip()

    def command(self, text):
        if self.observe().get('surface') == 'decision':
            self.send('Escape', label='command-from-room')
        self.send('C-u', label='clear-command-draft')
        self.tm('set-buffer', text)
        self.tm('paste-buffer', '-p', '-r', '-t', 'review')
        time.sleep(.15)
        self.capture('command', True)
        return self.send('Enter', label='command-submit')

    def run(self):
        result = {'mode': self.mode, 'case': self.case,
                  'size': f'{self.cols}x{self.rows}', 'completed': False}
        try:
            self.launch()
            self.wait(lambda s,t: s.get('id') == 'wizard.start', 'start')
            self.send('Down', label='break-category')
            self.send('Enter', label='break-menu')
            self.wait(lambda s,t: s.get('id') == 'wizard.modes', 'modes')
            for _ in range(BREAK.index(self.mode)):
                self.send('Down', label='select-mode')
            self.send('Enter', label='mode-input')
            self.wait(lambda s,t: s.get('id') == 'wizard.input', 'input')
            self.send('F1', label='input-help')
            result['input_help'] = self.observe().get('help')
            self.send('Escape', label='close-help')
            # Literal lines via bracketed paste avoid accidental Enter submits.
            if self.case == 'wrong':
                wrong = {'trace': 'How long are records retained?',
                         'tune': 'Make this prompt better',
                         'crosscheck': 'Prevent data loss and recover failed jobs.'}[self.mode]
                self.tm('set-buffer', wrong)
                self.tm('paste-buffer', '-p', '-r', '-t', 'review')
                self.capture('wrong-material', True)
                self.send('Enter', label='wrong-participants')
                self.send('Enter', label='wrong-start')
                time.sleep(.3)
                self.observe()
                result['wrong_input_state'] = self.state
                self.capture('wrong-explanation', True)
                if self.state.get('id') == 'wizard.participants':
                    self.send('Escape', label='wrong-material-preserved')
                    result['wrong_preserved'] = wrong in self.previous
                    self.send('C-u', label='replace-wrong-material')
                else:
                    # A goal-only Crosscheck is accepted as a plan. Record that
                    # interpretation and finish it, rather than pretending refusal.
                    result['wrong_accepted'] = True
            if not result.get('wrong_accepted'):
                self.tm('set-buffer', MATERIAL[self.mode])
                self.tm('paste-buffer', '-p', '-r', '-t', 'review')
                time.sleep(.15)
                self.capture('material', True)
                self.send('Enter', label='participants')
                self.wait(lambda s,t: s.get('id') == 'wizard.participants', 'participants')
                self.provider.mode = {'rate': 'member-429', 'format': 'member-format',
                                      'cancel': 'cancelled'}.get(self.case, 'happy')
                self.send('Enter', label='start-work')
            if self.case == 'cancel':
                self.wait(lambda s,t: s.get('id') == 'contest.running' and any(r.get('stream') and r.get('mode') == 'cancelled' for r in self.provider.requests), 'running')
                if self.args.wait_enter:
                    self.send('Enter', label='wait-default')
                self.send('C-c', label='cancel-work')
                self.observe()
                if self.state.get('surface') == 'cancellation':
                    self.send('Enter', label='confirm-cancel')
                if self.args.wait_enter:
                    self.send('Escape', label='dismiss-wait-error')
                self.provider.mode = 'happy'
            self.wait(lambda s,t: s.get('id') == 'decision.ready' and s.get('surface') == 'decision' and 'Now what?' in t and 'Saving result' not in t,
                      'result', 150)
            result['default_action'] = self.state.get('action')
            result['result'] = self.capture('result-menu', True)
            if self.case != 'cancel':
                self.send('Enter', label='result-default')
                self.send('Escape', label='back-from-default')
            self.send('F1', label='result-help')
            result['result_help'] = self.observe().get('help')
            self.send('/', label='help-search')
            query = 'requirements backward' if self.mode == 'bass_ackwards_prd' else self.mode
            self.send(text=query, label='help-mode-query')
            self.send('Enter', label='mode-help')
            result['mode_help'] = self.observe().get('help')
            for _ in range(4):
                self.send('NPage', label='mode-help-page')
            self.send('F1', label='close-result-help')
            if '[v]' in result['result']:
                self.send('v', label='read-result')
            if self.observe().get('surface') == 'reader':
                for _ in range(60):
                    before = self.previous
                    after = self.send('NPage', label='read-page')
                    if before == after:
                        break
                self.send('Enter', label='reader-default-back')
                result['read'] = True
            else:
                result['read'] = False
            # Slash leaves the result menu and uses the regular command path.
            self.command('/save')
            time.sleep(.4)
            self.capture('saved', True)
            self.command(f'/export {self.mode}')
            time.sleep(.4)
            self.send('Enter', label='export-save')
            time.sleep(.4)
            self.capture('exported', True)
            self.send('Escape', label='dismiss')
            quit_screen = self.send('C-c', label='quit-idle')
            if 'Discard unsaved draft?' in quit_screen:
                self.send('y', label='confirm-discard')
            result['quit_status'] = self.wait_for_exit()
            assert result['quit_status'] == '0', f'Quit failed: {result["quit_status"]}'
            before_resume = sum(bool(r.get('stream')) for r in self.provider.requests)
            self.launch(True)
            self.wait(lambda s,t: s.get('id') in ('decision.ready', 'room.ready') and not s.get('quit'), 'resumed', 30)
            time.sleep(.8)
            self.observe()
            self.capture('resume-session', True)
            result['resume_state'] = self.state
            assert sum(bool(r.get('stream')) for r in self.provider.requests) == before_resume, 'Resume restarted provider work'
            with sqlite3.connect(next((self.out/'data').rglob('squad.db'))) as db:
                result['contests'] = [dict(zip(('kind', 'active', 'state'), row)) for row in db.execute(
                    "SELECT kind, active, COALESCE(json_extract(state_json,'$.state'),json_extract(state_json,'$.status')) FROM contests")]
            assert result['contests'] and not any(c['active'] for c in result['contests']), 'Work remains active after settling/resume'
            if self.case in ('rate', 'format'):
                injected = [r for r in self.provider.requests if r.get('mode') == {'rate':'member-429','format':'member-format'}[self.case]
                            and r.get('stream') and r.get('model') == 'fixture/member0']
                assert injected, 'Requested member fault was not exercised'
            result['files'] = [{'name': p.name, 'bytes': p.stat().st_size, 'title': p.read_text().splitlines()[0]}
                               for p in sorted((self.out/'results').glob('*.md'))]
            assert any(f['name'] == 'squad-export.md' for f in result['files']), 'Export was not saved'
            assert all(f['title'].startswith('# ') for f in result['files'] if f['name'] != 'squad-export.md'), 'Saved result does not start with a title'
            result['completed'] = True
        except Exception as error:
            result['error'] = str(error)
            self.capture('error', True)
        finally:
            result['requests'] = self.provider.requests
            (self.out/'summary.json').write_text(json.dumps(result, indent=2))
            self.tm('kill-server')
            self.provider.close()
            self.journal.close()
            (self.out/'provider.log').unlink(missing_ok=True)
        return result


def run_one(job):
    args, mode, case, size = job
    return Journey(args, mode, case, size).run()


def main():
    p = argparse.ArgumentParser()
    p.add_argument('--binary', required=True)
    p.add_argument('--provider', required=True)
    p.add_argument('--output', required=True)
    p.add_argument('--workers', type=int, default=1)
    p.add_argument('--pending-help', action='store_true')
    p.add_argument('--leave-open', action='store_true')
    p.add_argument('--wait-enter', action='store_true', help='Probe the displayed Wait default before cancelling')
    p.add_argument('--modes', nargs='+', default=MODES)
    p.add_argument('--cases', nargs='+', default=['happy', 'rate', 'format', 'cancel'])
    p.add_argument('--sizes', nargs='+', default=['80x24', '120x36'])
    args = p.parse_args()
    out = Path(args.output).resolve()
    out.mkdir(parents=True, exist_ok=False)
    manifest = {name: hashlib.sha256(Path(getattr(args,name)).read_bytes()).hexdigest()
                for name in ('binary', 'provider')}
    manifest['driver_sha256'] = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    manifest['source'] = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
    (out/'manifest.json').write_text(json.dumps(manifest, indent=2))
    jobs = [(args, mode, case, size) for mode in args.modes
            for size in args.sizes for case in args.cases]
    with ProcessPoolExecutor(max_workers=args.workers) as pool:
        for future in as_completed([pool.submit(run_one, job) for job in jobs]):
            result = future.result()
            print(result['mode'], result['size'], result['case'], result['completed'],
                  result.get('error', ''), flush=True)



if __name__ == '__main__':
    main()
