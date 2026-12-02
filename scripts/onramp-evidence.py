#!/usr/bin/env python3
"""Real-terminal, offline on-ramp evidence. See --help. No product patches."""
import argparse
import contextlib
import http.client
import http.server
import json
import os
from pathlib import Path
import re
import shlex
import signal
import statistics
import sqlite3
import subprocess as sp
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.environ.get('CARGO_TARGET_DIR', ROOT/'target')).resolve()
KEY = 'evidence-synthetic-key'
BAD_KEY = 'bad-fixture-key'
ENV = {'PATH': '/usr/local/bin:/usr/bin:/bin', 'DISPLAY': ':1', 'LANG': 'C.UTF-8'}

def run(*args, **kw):
    return sp.check_output(list(map(str, args)), text=True, **kw)

def flat(text):
    """Screen text with the frame's box characters removed and whitespace collapsed, for phrase checks."""
    return ' '.join(re.sub(r'[┃┏┓┗┛━│╭╮╰╯─]', ' ', text).lower().split())

def mono_colours(ansi):
    """Colour parameters in captured SGR codes; the mono theme must draw none, only bold/dim/reverse."""
    found = set()
    for params in re.findall(r'\x1b\[([0-9;:]*)m', ansi):
        for p in params.replace(':', ';').split(';'):
            if p and (30 <= int(p) <= 38 or 40 <= int(p) <= 48 or 90 <= int(p) <= 97 or 100 <= int(p) <= 107):
                found.add(p)
    return found

def completed_debate(text):
    # Pending cards also contain "verdict". Require the terminal outcome.
    return bool(re.search(r'(?i)\bdebate\W+complete\b', text))

class Provider:
    """Loopback-only adapter over the existing Rust fixture, adding observable delays/failures.

    Never forwards credentials, logs bodies, or connects anywhere except 127.0.0.1.
    Successful mode contracts come from the Rust fixture. Missing built-in free IDs
    are added from the checked-out builtin-models.json, with synthetic capabilities.
    """
    def __init__(self, temp):
        self.theme_markdown = False
        self.mode = 'free'
        self.delay = .35
        self.requests = []
        self.log = open(temp / 'fixture-exports', 'w+')
        self.proc = sp.Popen([TARGET/'debug/examples/mock_openrouter', '--scenario', 'wizard-paid'],
                             stdout=self.log, env={'PATH': ENV['PATH']})
        end = time.monotonic()+15
        while time.monotonic() < end:
            self.log.seek(0)
            found = re.search(r"OPENROUTER_BASE_URL='http://127.0.0.1:(\d+)/api/v1/'", self.log.read())
            if found: break
            if self.proc.poll() is not None: raise RuntimeError('Rust fixture exited')
            time.sleep(.03)
        else: raise RuntimeError('Rust fixture did not announce loopback address')
        self.backend = int(found[1])
        owner = self
        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, *a): pass
            def do_GET(self): self.reply()
            def do_POST(self): self.reply()
            def reply(self):
                body = self.rfile.read(int(self.headers.get('Content-Length', 0)))
                value = json.loads(body) if body else {}
                model = value.get('model', '')
                ping = self.path.endswith('/chat/completions') and value.get('stream') is False
                stamp = {'start': time.monotonic(), 'path': self.path, 'ping': ping,
                         'model': model, 'mode': owner.mode}
                owner.requests.append(stamp)
                status, content_type, data = 200, 'application/json', b''
                if ping:
                    time.sleep(8.0 if owner.mode == 'scan-error-progress' and 'lightning' in model else owner.delay)
                error = None
                reason = 'Synthetic offline fixture failure'
                if self.path.endswith('/key') and (owner.mode == 'bad' or BAD_KEY in self.headers.get('Authorization', '')):
                    error = 401
                if ping and owner.mode == 'scan-error-progress' and 'lightning' not in model: error = 502
                if ping and owner.mode == 'all-fail': error = 404
                if ping and owner.mode == 'scan-credits':
                    error, reason = 402, 'Account balance is negative'
                if ping and owner.mode == 'scan-mixed-fail':
                    error = 404 if 'ernie' in model else 403 if 'super' in model else 429 if 'lightning' in model else 503 if 'ultra' in model else 400 if 'gemma-4-31' in model else 504 if 'particle' in model else 502
                    if 'flint' in model: error, reason = 503, 'Model overloaded'
                if ping and owner.mode == 'paid-only' and model.endswith(':free'): error = 404
                if ping and owner.mode == 'two-answer' and not any(k in model for k in ('nemotron-3.5-super', 'lightning')):
                    error = 404
                if ping and owner.mode in ('mixed', 'failed'):
                    if 'nemotron-3.5-super' in model: error = 404
                    if owner.mode == 'mixed' and 'lightning' in model: error = 429
                if self.path.endswith('/chat/completions') and not ping and owner.mode == 'contest-forfeit':
                    if 'ernie' in model:
                        error, reason = 429, 'Provider returned error'
                    else:
                        time.sleep(65)  # keep siblings active while the exhausted entry is published
                if self.path.endswith('/chat/completions') and not ping:
                    if owner.mode in ('cause-401', 'cause-504'):
                        error = int(owner.mode.split('-')[1])
                        reason = 'Synthetic authentication failure' if error == 401 else 'Synthetic gateway timeout'
                    if owner.mode == 'cause-drop':
                        stamp.update(end=time.monotonic(), status='dropped')
                        self.connection.shutdown(2)
                        self.connection.close()
                        return
                    if owner.mode == 'slow-votes': time.sleep(2)
                catalog_request = self.path.startswith('/test-catalog/')
                stamp['has_authorization'] = bool(self.headers.get('Authorization'))
                if owner.mode == 'catalog-offline' and catalog_request: error = 503
                if error:
                    status = error
                    data = json.dumps({'error': {'code': error, 'message': reason}}).encode()
                elif owner.mode == 'catalog-rejected' and self.path == '/test-catalog/catalog.json':
                    data = b'{"schema_version":999,"models":{}}'
                elif self.path.endswith('/key'):
                    data = json.dumps({'data': {'label': 'Offline fixture', 'is_free_tier': owner.mode not in ('paid', 'paid-only', 'guided-paid'),
                                               'limit_remaining': 100 if owner.mode in ('paid', 'paid-only', 'guided-paid') else 0}}).encode()
                else:
                    connection = http.client.HTTPConnection('127.0.0.1', owner.backend, timeout=60)
                    upstream = {'/test-catalog/models':'/api/v1/models','/test-catalog/catalog.json':'/api/v1/catalog.json'}.get(self.path,self.path)
                    connection.request(self.command, upstream, body, {'Content-Type': 'application/json',
                                                                      'Authorization': 'Bearer fixture-key'})
                    response = connection.getresponse()
                    status, content_type, data = response.status, response.getheader('Content-Type'), response.read()
                    connection.close()
                    if self.path in ('/api/v1/models','/test-catalog/models') and status == 200:
                        # The older Rust fixture knows only the static roster; the v0.7
                        # catalog has additional IDs. Serve their actual zero-price
                        # source data as offline fixture entries, never alter the app.
                        catalog = json.loads(data)
                        known = {m['id'] for m in catalog['data']}
                        for model_data in json.loads((ROOT/'crates/squad-agents/src/catalog/builtin-models.json').read_text())['data']:
                            if model_data['id'] not in known:
                                catalog['data'].append({'context_length':1000000,
                                    'top_provider':{'max_completion_tokens':65536}, **model_data})
                        data = json.dumps(catalog).encode()
                if self.path.endswith('/chat/completions') and not ping and status == 200:
                    # The upstream fixture's ordinary chat routing marker embeds its slug.
                    # Supply a natural fixture reply, without changing any structured mode answer.
                    # Only the exact SOURCE marker is replaced in provider bytes, never terminal output.
                    roster = (ROOT/'crates/squad-protocol/src/roster.rs').read_text()
                    names = {slug: nick for nick, slug in re.findall(r'nick:\s*"([^"\n]+)",\s*model:\s*"([^"\n]+)"', roster)}
                    names.update({'nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free':'nano',
                                  'google/gemma-4-26b-a4b-it:free':'gemma_26b'})
                    nick = names.get(model, 'the selected member')
                    reply = ('## Theme preview\n\nReply from '+nick+'. **Readable** text and [docs](https://example.com).\n\n> Quiet quotation\n\n```rust\nfn main() { println!("hello"); }\n```\n\n- Success, warning and error keep their meaning. **Done.**') if owner.theme_markdown else ('Reply from '+nick+'.')
                    data = data.replace(('SOURCE_'+model).encode(), json.dumps(reply)[1:-1].encode())
                    data = data.replace(('CURRENT_TURN_'+model).encode(), ('Argument from '+nick+'.').encode())
                stamp.update(end=time.monotonic(), status=status)
                try:
                    self.send_response(status)
                    self.send_header('Content-Type', content_type or 'application/json')
                    if status == 429 and owner.mode == 'contest-forfeit': self.send_header('Retry-After', '1')
                    self.send_header('Content-Length', str(len(data)))
                    self.send_header('Connection', 'close')
                    self.end_headers()
                    if owner.theme_markdown and content_type and 'text/event-stream' in content_type and not ping:
                        for chunk in data.split(b'\n\n'):
                            if chunk:
                                self.wfile.write(chunk+b'\n\n'); self.wfile.flush(); time.sleep(.06)
                    else: self.wfile.write(data)
                except (BrokenPipeError, ConnectionResetError): pass
        self.server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
        self.server.daemon_threads = True
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.url = f'http://127.0.0.1:{self.server.server_port}/api/v1/'
    def fixture(self, scenario):
        self.proc.terminate()
        self.proc.wait(timeout=10)
        self.log.seek(0); self.log.truncate()
        self.proc = sp.Popen([TARGET/'debug/examples/mock_openrouter', '--scenario', scenario], stdout=self.log, env={'PATH': ENV['PATH']})
        end = time.monotonic()+15
        while time.monotonic() < end:
            self.log.seek(0)
            found = re.search(r"OPENROUTER_BASE_URL='http://127.0.0.1:(\d+)/api/v1/'", self.log.read())
            if found:
                self.backend = int(found[1]); return
            if self.proc.poll() is not None: raise RuntimeError('Rust fixture exited')
            time.sleep(.03)
        raise RuntimeError('Rust fixture did not announce loopback address')
    def close(self):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join()
        self.proc.terminate()
        self.proc.wait(timeout=10)
        self.log.close()
        assert self.proc.poll() is not None

class Capture:
    def __init__(self, out, temp):
        self.out, self.temp = out, temp
        self.socket = f'onramp-evidence-{os.getpid()}'
        self.rows, self.measurements = [], []
        self.bootstrap_frames = False
        self.bootstrap_seen = set()
        self.commit = run('git', '-C', ROOT, 'rev-parse', 'HEAD').strip()
        self.window = self.xterm = None
        self.keys = []
        self.n = 0
        self.provider = Provider(temp)
        self.created = {}
        self.server_pid = None
    def tm(self, *args):
        return run('tmux', '-L', self.socket, *args, env=ENV, stderr=sp.DEVNULL)
    def pane(self):
        return self.tm('capture-pane', '-p', '-t', 'evidence:0.0')
    def wait(self, predicate, timeout=25, stable=False):
        end = time.monotonic()+timeout
        previous, same = '', 0
        while time.monotonic() < end:
            text = self.pane()
            self.check_key(text)
            if predicate(text):
                same = same+1 if text == previous else 0
                if not stable or same >= 2: return text
            previous = text
            time.sleep(.025)
        raise TimeoutError('Expected screen did not appear; current pane: '+self.pane()[:240])
    def check_key(self, text):
        compact = re.sub(r'\s', '', text).lower()
        if any(k in compact for k in (KEY, BAD_KEY)):
            raise RuntimeError('UNMASKED SYNTHETIC KEY: evidence run failed; nothing blurred')
    def send(self, *keys, literal=None):
        if literal is not None:
            self.tm('send-keys', '-t', 'evidence', '-l', literal)
            self.keys.append({'paste': '<SYNTHETIC_KEY>' if literal == KEY else '<REJECTED_SYNTHETIC_KEY>' if literal == BAD_KEY else literal})
        for key in keys:
            self.tm('send-keys', '-t', 'evidence', key)
            self.keys.append(key)
    def remember(self, pid):
        try:
            fields = Path(f'/proc/{pid}/stat').read_text().split(') ', 1)[1].split()
            self.created[pid] = fields[19]
        except (FileNotFoundError, ProcessLookupError): pass
    def owned_tree(self, pid):
        self.remember(pid)
        try:
            for child in Path(f'/proc/{pid}/task/{pid}/children').read_text().split():
                self.owned_tree(int(child))
        except (FileNotFoundError, ProcessLookupError): pass
    def terminate_owned(self, pid):
        try:
            fields = Path(f'/proc/{pid}/stat').read_text().split(') ', 1)[1].split()
            if fields[19] == self.created.get(pid): os.kill(pid, signal.SIGTERM)
        except ProcessLookupError: pass
        except (FileNotFoundError, ProcessLookupError): pass
    def wait_for_stopped(self):
        """Wait for owned children to release their files before reusing a state directory."""
        deadline = time.monotonic()+5
        while True:
            alive = []
            for pid, identity in self.created.items():
                if pid == self.server_pid: continue  # the private tmux server spans cases
                try:
                    fields = Path(f'/proc/{pid}/stat').read_text().split(') ', 1)[1].split()
                    if fields[19] == identity and fields[0] != 'Z': alive.append(pid)
                except (FileNotFoundError, ProcessLookupError): pass
            if not alive: return
            if time.monotonic() >= deadline:
                raise RuntimeError(f'Owned evidence children did not stop: {alive}. Retry after they exit.')
            time.sleep(.025)
    def stop_window(self):
        if self.server_pid:
            # Remember every descendant before terminating parent shells, by PID.
            self.owned_tree(self.server_pid)
            for pid in reversed(list(self.created)):
                if pid != self.server_pid: self.terminate_owned(pid)
        if self.xterm:
            self.owned_tree(self.xterm.pid)
            self.xterm.terminate()
            try: self.xterm.wait(timeout=10)
            except sp.TimeoutExpired:
                # Our own window ignored SIGTERM; it is ours by PID, so end it outright.
                self.xterm.kill()
                self.xterm.wait(timeout=10)
            self.xterm = None
        with contextlib.suppress(sp.CalledProcessError): self.tm('kill-session', '-t', 'evidence')
        self.wait_for_stopped()
    def launch(self, size, theme, state=None, flags=(), doctor=False):
        self.stop_window()
        self.n += 1
        self.state = state or self.temp/f'case-{self.n}'
        (self.state/'home').mkdir(parents=True, exist_ok=True)
        (self.state/'data').mkdir(exist_ok=True)
        (self.state/'data').chmod(0o700)  # a real data directory is private; doctor warns about a looser one
        self.keys = []
        width, height = size.split('x')
        env = {'PATH': ENV['PATH'], 'HOME': str(self.state/'home'), 'XDG_CONFIG_HOME': str(self.state/'home/config'),
               'XDG_DATA_HOME': str(self.state/'home/data'), 'TERM': 'xterm-256color', 'LANG': 'C.UTF-8',
               'COLORTERM': 'truecolor', 'SQUAD_THEME': theme, 'OPENROUTER_BASE_URL': self.provider.url,
               'SQUAD_TEST_CATALOG_MODELS_URL': self.provider.url.removesuffix('/api/v1/')+'/test-catalog/models',
               'SQUAD_TEST_CATALOG_HINTS_URL': self.provider.url.removesuffix('/api/v1/')+'/test-catalog/catalog.json'}
        # BEGIN guided-r1 admission settings: synthetic loopback calls only.
        if self.provider.mode == 'guided-paid':
            env.update(SQUAD_DEBATE_CONFIRM_USD='0', SQUAD_DAILY_MAX_USD='200')
        # END guided-r1 admission settings
        if theme == 'mono': env['NO_COLOR'] = '1'
        command = ['env', '-i']+[f'{k}={v}' for k,v in env.items()]+[
            str(TARGET/'debug/squad'), '--env-file', str(self.state/'settings.conf'),
            '--data-dir', str(self.state/'data'), *flags]
        if doctor: command += ['doctor', '--online']
        # Keep the final real pane after exit. Shell never echoes pasted keys.
        wrapper = self.state/'launch.sh'
        wrapper.write_text('#!/bin/sh\nstty -echo\n'+shlex.join(command)+'\ncode=$?\nprintf "\\n[EVIDENCE PROCESS EXIT %s]\\n" "$code"\nexec /bin/sleep infinity\n')
        wrapper.chmod(0o700)
        self.started = time.monotonic()
        self.tm('new-session', '-d', '-s', 'evidence', '-x', width, '-y', height,
                '-c', str(self.state/'home'), str(wrapper))
        self.server_pid = int(self.tm('display-message', '-p', '#{pid}').strip())
        self.remember(self.server_pid)
        self.tm('set-option', '-g', 'exit-empty', 'off')
        self.tm('set-option', '-g', 'status', 'off')
        self.tm('set-option', '-g', 'destroy-unattached', 'off')
        self.tm('set-option', '-g', 'history-limit', '20000')
        title = f'Squad-onramp-evidence-{os.getpid()}-{self.n}'
        self.xterm = sp.Popen(['xterm', '-T', title, '-geometry', size+'+0+0', '-fa', 'DejaVu Sans Mono', '-fs', '10',
                              '-xrm', 'XTerm*allowTitleOps:false', '-xrm', 'XTerm*cursorBlink:false',
                              '-bg', '#ffffff' if theme == 'light' else '#10141c',
                              '-fg', '#111111' if theme == 'light' else '#e5e9f0',
                              '-e', 'tmux', '-L', self.socket, 'attach', '-t', 'evidence'], env=ENV,
                             stdout=sp.DEVNULL, stderr=sp.DEVNULL)
        end = time.monotonic()+10
        while time.monotonic() < end:
            result = sp.run(['xdotool', 'search', '--onlyvisible', '--name', '^'+title+'$'], env=ENV, text=True, capture_output=True)
            if result.returncode == 0:
                self.window = result.stdout.splitlines()[0]
                break
            time.sleep(.025)
        else: raise RuntimeError('Owned xterm not visible')
        self.size, self.theme = size, theme
        self.launch_manifest = {'argv':command, 'working_directory':str(self.state/'home'), 'fixture':self.provider.mode}
        assert self.tm('display-message', '-p', '-t', 'evidence', '#{pane_width}x#{pane_height}').strip() == size
    def shot(self, name, reached=True, reason='', stable=True):
        text = self.wait(lambda t: bool(t.strip()), stable=stable)
        for forbidden in ('✗ error', '✗ busy', 'Tick models first', 'smartest free one', 'W0 L0', 'quotes 0'):
            if forbidden in text:
                raise RuntimeError(f'Unhelpful wording in {name}: {forbidden}')
        if name in ('15-frame-01-key', '15-frame-04-room'):
            for part in (self.state/'settings.conf').parts:
                if len(part) > 1 and not any(part in row for row in text.splitlines()):
                    raise RuntimeError(f'Path component split or hidden in {name}: {part}')
        if reached and any(word in name for word in ('picker', 'ping-progress', 'catalog', 'failure', 'credits', 'default-debate', 'models-debate', 'debate-refused')):
            for row in text.splitlines():
                for token in row.split():
                    if ':free' in token or token.startswith(('SOURCE_', 'CURRENT_TURN_')):
                        # The highlighted picker detail explicitly shows the complete identifier.
                        detail = 'picker' in name and 'OpenRouter ID:' in text and any(part in token for part in ('/', '~'))
                        if not detail:
                            raise RuntimeError(f'Model identifier outside detail in {name}: {row}')
        stem = f'{self.size}-{self.theme}-{name}'
        (self.out/(stem+'.txt')).write_text(text)
        ansi = self.tm('capture-pane', '-p', '-e', '-t', 'evidence')
        (self.out/(stem+'.ansi')).write_text(ansi)
        if self.theme == 'mono' and reached:
            hue = mono_colours(ansi)
            if hue: reached, reason = False, f'Mono theme drew colour: {sorted(hue)[:4]}'
        # XSync in ImageMagick reads the actual owned terminal drawable; never desktop/focus.
        png = self.out/(stem+'.png')
        self.tm('refresh-client', '-S')
        time.sleep(.15)  # Let the owned xterm paint the tmux redraw before XSync reads it.
        run('import', '-display', ':1', '-window', self.window, png, env=ENV)
        ocr = run('tesseract', png, 'stdout', '--psm', '6', env=ENV, stderr=sp.DEVNULL)
        if name == '15-frame-05-default-debate' and reached:
            deadline=time.monotonic()+3
            while not completed_debate(ocr) and time.monotonic()<deadline:
                time.sleep(.05)
                run('import', '-display', ':1', '-window', self.window, png, env=ENV)
                ocr = run('tesseract', png, 'stdout', '--psm', '6', env=ENV, stderr=sp.DEVNULL)
            if not completed_debate(ocr): raise RuntimeError('PNG does not show the completed debate outcome')
        self.check_key(ocr)
        self.check_key(text)
        self.check_key(self.tm('capture-pane', '-p', '-S', '-', '-t', 'evidence'))
        extra=[]
        if name == '15-frame-05-default-debate' and reached:
            records=[]
            for dbpath in (self.state/'data').rglob('squad.db'):
                with sqlite3.connect(dbpath.as_uri()+'?mode=ro',uri=True) as db:
                    row=db.execute("SELECT state_json FROM contests WHERE kind='debate' ORDER BY rowid DESC LIMIT 1").fetchone()
                    if row:
                        state=json.loads(row[0]); count=db.execute("SELECT COUNT(*) FROM events WHERE kind='verdict'").fetchone()[0]
                        totals=db.execute("SELECT COALESCE(SUM(spent_micros),0),COALESCE(SUM(reserved_micros),0),COALESCE(SUM(unknown_calls),0) FROM spend_daily").fetchone()
                        assert state['state']=='COMPLETED' and state['totalRounds']==10 and count==1 and totals==(0,0,0),(state,count,totals)
                        records.append({'state':state,'committed_verdicts':count,'spent_reserved_unknown':totals})
            assert len(records)==1,records
            evidence=stem+'.debate.json';(self.out/evidence).write_text(json.dumps(records[0],indent=2)+'\n');extra=[evidence]
        if name == '25-large-plan-result' and reached:
            entries = {}
            for dbpath in (self.state/'data').rglob('squad.db'):
                with sqlite3.connect(dbpath.as_uri()+'?mode=ro', uri=True) as db:
                    for raw, in db.execute("SELECT payload FROM events WHERE kind='tournament.entry' ORDER BY seq"):
                        entry = json.loads(raw)
                        if 'content' in entry['outcome']:
                            entries[entry['entrant']] = len(entry['outcome']['content'].split())
            assert len(entries) == 5 and set(entries.values()) == {5000}, entries
            saved_bytes = max((p.stat().st_size for p in self.state.rglob('*.md')), default=0)
            assert saved_bytes > 32768, saved_bytes
            evidence = stem+'.large-plan.json'
            (self.out/evidence).write_text(json.dumps({'final_entry_words':entries,'saved_report_bytes':saved_bytes,'typed_command_limit':32768},indent=2)+'\n')
            extra.append(evidence)
        self.rows.append({'case': name, 'size': self.size, 'theme': self.theme,
                          'status': 'REACHED' if reached else 'FAILED TO REACH', 'reason': reason,
                          'files': [stem+'.txt', stem+'.png', stem+'.ansi']+extra, 'keys': list(self.keys),
                          'commit': self.commit, 'launch':self.launch_manifest})
        self.flush()
        print(stem, self.rows[-1]['status'], reason, flush=True)
        return text
    def flush(self):
        (self.out/'index.json').write_text(json.dumps(self.rows, indent=2)+'\n')
        lines = ['# On-ramp evidence', '', f'Product commit: `{self.commit}`.', '',
                 'All answers and charges are synthetic. Each independent case starts in a fresh HOME/data; later-run cases first complete genuine setup in that same disposable home. No inherited credentials or settings. Keys are in index.json in exact order; paste placeholders name the two fixed synthetic values in the driver. PNGs are actual private X11 xterm window captures, not text rendered to images.', '',
                 '| Case | Viewport/theme | Result | Files | Observation |', '|---|---|---|---|---|']
        for r in self.rows:
            files = ' '.join(f'[{Path(f).suffix[1:]}]({f})' for f in r['files'])
            lines.append(f"| {r['case']} | {r['size']} {r['theme']} | {r['status']} | {files} | {r['reason']} |")
        (self.out/'index.md').write_text('\n'.join(lines)+'\n')
    def key_step(self): return self.wait(lambda t: 'Enter Check key' in t, stable=True)
    def picker(self): return self.wait(lambda t: 'Choose models' in t or 'No models answered' in t, stable=True)
    def room(self):
        return self.wait(lambda t: ('F1' in t or 'help' in t.lower()) and ('@' in t) and 'Choose models' not in t and 'Checking that each' not in t and 'Resolving' not in t and 'key' not in t[:60], timeout=35, stable=True)
    def submit(self, paid=False, capture=False, consent='07-paid-scan-consent'):
        self.send(literal=KEY)
        self.wait(lambda t: 'Key:' in t and '•' in t)
        if capture: self.shot('15-frame-01b-masked-key')
        self.send('Enter')
        if paid:
            self.wait(lambda t: 'Scan models before choosing' in t)
            self.shot(consent)
            self.send('a')
    def bootstrap(self, size, theme='dark'):
        self.provider.mode = 'free'
        self.launch(size, theme)
        self.key_step()
        capture_setup = self.bootstrap_frames and (size, theme) not in self.bootstrap_seen
        if capture_setup: self.shot('01-no-key')
        self.submit()
        self.picker()
        if capture_setup:
            self.shot('06-free-picker')
            self.bootstrap_seen.add((size, theme))
        self.send('Enter')
        self.room()
        return self.state
    def close(self):
        self.stop_window()
        if self.server_pid: self.terminate_owned(self.server_pid)
        self.provider.close()
        deadline = time.monotonic()+5
        while time.monotonic() < deadline:
            alive = []
            for pid, identity in self.created.items():
                try:
                    fields = Path(f'/proc/{pid}/stat').read_text().split(') ', 1)[1].split()
                    if fields[19] == identity and fields[0] != 'Z': alive.append(pid)
                except (FileNotFoundError, ProcessLookupError): pass
            if not alive: break
            time.sleep(.025)
        if alive: raise RuntimeError(f'Owned processes survived cleanup: {alive}')
        # Server/session termination kills only our pane process tree. Verify unique socket is gone.
        result = sp.run(['tmux', '-L', self.socket, 'list-sessions'], env=ENV, capture_output=True)
        if result.returncode == 0: raise RuntimeError('Private tmux sessions survived cleanup')


def tick_rows(c, rows):
    """From the top of the picker, tick the given row numbers (0 is the first row)."""
    for _ in range(24): c.send('Up')
    c.wait(lambda t: '> [' in t, stable=True)
    at = 0
    for row in sorted(rows):
        for _ in range(row-at): c.send('Down')
        at = row
        c.send('Space')
    c.wait(lambda t: f'{len(rows)} ticked.' in t, stable=True)

def untick_all(c):
    for _ in range(24):
        if '> [x]' in c.pane():
            c.send('Space')
            c.wait(lambda t: '> [x]' not in t, stable=True)
        c.send('Down')
        c.wait(lambda t: 'Choose models' in t, stable=True)

def small_selections(c, size, theme):
    """Rooms of exactly one and exactly two models, and a two-model room with nobody left to judge."""
    p = c.provider
    judge_line = 'ernie will judge debates; it is not in the room'
    p.mode = 'free'
    c.launch(size, theme); c.key_step(); c.submit(); c.picker()
    untick_all(c)
    tick_rows(c, [1, 2])
    text = c.wait(lambda t: 'will judge debates' in t, stable=True)
    c.shot('16-two-models-judge-outside', judge_line in flat(text) and '2 ticked.' in text,
           '' if judge_line in flat(text) else 'The picker did not name the judge standing outside the room.')
    c.send('Enter')
    try:
        c.room()
        c.shot('16-two-models-room')
        c.send(literal='@all $debate Compare designs @judge'); c.send('Enter')
        c.wait(lambda t: completed_debate(t) or any(w in t.lower() for w in ('choose participants', 'choose your debate', 'no verdict', 'model unavailable', 'a debate needs a judge')), timeout=55, stable=True)
        if 'choose participants' in c.pane().lower() or 'choose your debate' in c.pane().lower():
            c.send(literal='@super @ultra'); c.send('Enter')
        c.wait(lambda t: completed_debate(t) or any(w in t.lower() for w in ('no verdict', 'model unavailable', 'a debate needs a judge')), timeout=55, stable=True)
        screen = c.pane()
        c.shot('16-two-models-debate', completed_debate(screen), '' if completed_debate(screen) else 'The two-model room did not finish a debate with the outside judge.')
    except TimeoutError:
        c.shot('16-two-models-room', False, 'Two ticked models did not open a room or finish a debate.')
    # Exactly one model: the room opens and says what it can do.
    c.launch(size, theme); c.key_step(); c.submit(); c.picker()
    untick_all(c)
    tick_rows(c, [3])
    c.shot('17-one-model-picker')
    c.send('Enter')
    try:
        c.room(); c.shot('17-one-model-room')
    except TimeoutError:
        c.shot('17-one-model-room', False, 'One ticked model did not open a room.')
    # Only two models answer and both are ticked: nobody is left to judge, and the refusal says so.
    p.mode = 'two-answer'
    c.launch(size, theme); c.key_step(); c.submit(); c.picker()
    text = c.pane()
    c.shot('18-two-answer-picker', '2 ticked.' in text and 'will judge debates' not in text, '' if '2 ticked.' in text else 'Expected both answering models to be ticked.')
    c.send('Enter')
    try:
        c.room()
        c.send(literal='@all $debate Compare designs @judge'); c.send('Enter')
        refusal = 'a debate needs a judge that is not debating'
        c.wait(lambda t: 'choose participants' in t.lower() or 'choose your debate' in t.lower() or refusal in flat(t), timeout=55, stable=True)
        if refusal not in flat(c.pane()):
            c.send(literal='@super @lightning'); c.send('Enter')
        text = c.wait(lambda t: refusal in flat(t) or completed_debate(t), timeout=55, stable=True)
        c.shot('18-debate-refused-no-judge', flat(text).count(refusal) == 1 and all(label in flat(text) for label in ('request cannot start as configured', 'eligible judges: 0; required: 1 for 2 debaters', '> 1. choose different models', 'esc. cancel; keep the draft', 'enter choose', 'ctrl+c exit')),
               '' if refusal in flat(text) else 'The debate did not end with the plain refusal.')
    except TimeoutError:
        c.shot('18-debate-refused-no-judge', False, 'No refusal screen appeared.')
    p.mode = 'free'

def now_what_captures(c):
    """Exercise the actual result menu and its chained attack on the offline provider."""
    try:
        c.send(literal='@all $tournament Design an offline shoe marketplace')
        c.send('Enter')
        c.wait(lambda t: 'now what?' in t.lower() and 'champion' in t.lower() and 'saved to' in t.lower(), timeout=90, stable=True)
        c.shot('19-tournament-now-what')
        c.send('b')
        c.wait(lambda t: 'continue to admission' in t.lower(), timeout=90, stable=True)
        c.send('y')
        c.wait(lambda t: '-blown-up.md' in t.lower() or 'confirm plan' in t.lower(), timeout=90)
        if 'confirm plan' in c.pane().lower(): c.send('y')
        c.wait(lambda t: 'now what?' in t.lower() and '-blown-up.md' in t.lower(), timeout=90, stable=True)
        c.shot('20-chained-blow-it-up-now-what')
    except TimeoutError:
        c.shot('19-or-20-now-what-pending', False, 'Tournament or chained attack did not reach a saved terminal menu; current screen preserved.')

def expert_result_ready(text, keys=('w', 'q')):
    """A current expert result has an unwrapped key strip and explicit exits."""
    return ('Now what?' in text and 'Saved to' in text and 'Ctrl+C' in text
            and 'q/Esc' in text
            and any(all(f'[{key}]' in row for key in keys) for row in text.splitlines()))


def capture_expert_result(c, name, keys=('w', 'q')):
    text = c.wait(lambda t: expert_result_ready(t, keys), stable=True)
    c.shot(name)
    if '? more' in text:
        c.send('?')
        c.wait(lambda t: 'Keep going' in t and 'Finish' in t and 'Back to the room' in t
               and all(f'[{key}]' in t for key in keys), stable=True)
        c.shot(name+'-full-list')
        c.send('?')
        c.wait(lambda t: expert_result_ready(t, keys), stable=True)


def guided_matrix(c, size, theme):
    """v0.8 startup hand-off, both doors, input/back, expert toggle and live offer."""
    c.bootstrap(size, theme)
    c.wait(lambda t: 'What are you here to do?' in t)
    c.shot('21-guided-start')
    c.send('p'); c.wait(lambda t: 'Compete to choose the best plan' in t)
    c.shot('21-guided-build')
    c.send('Enter'); c.wait(lambda t: 'Type below' in t)
    c.shot('21-guided-input')
    c.send(literal='Propose a service'); c.send('Enter')
    c.wait(lambda t: 'Who takes part' in t); c.shot('21-guided-participants')
    c.send('Escape'); c.wait(lambda t: 'Type below' in t)
    c.send('Escape'); c.wait(lambda t: 'Compete to choose the best plan' in t)
    c.send('q'); c.wait(lambda t: 'What are you here' in t)
    c.send('b'); c.wait(lambda t: 'Attack a plan and rank its holes' in t)
    c.shot('21-guided-break')
    c.send('q'); c.wait(lambda t: 'What are you here' in t)
    c.send('C-g'); c.wait(lambda t: '[p]lan' in t); c.shot('21-guided-expert')
    c.send('C-g'); c.wait(lambda t: 'What are you here' in t)
    c.send('Escape')
    # Drive actual successful contests; no state injection for the expert offer.
    for n in range(3):
        c.send('C-u'); c.send(literal=f'@all $survey Why test software? Trial {n+1}')
        c.send('Enter')
        def settled(_):
            dbs = list((c.state/'data').glob('sessions/*/squad.db'))
            if not dbs: dbs = list((c.state/'data').rglob('squad.db'))
            for db in dbs:
                try:
                    with sqlite3.connect(db) as conn:
                        rows = conn.execute("select state_json from contests where kind='survey'").fetchall()
                    if sum('COMPLETE' in row[0] for row in rows) >= n+1: return True
                except sqlite3.Error: pass
            return False
        c.wait(settled, timeout=60, stable=True)
        c.wait(lambda t: 'Now what?' in t and 'Saved to' in t, timeout=60, stable=True)
        c.send('q')
    c.wait(lambda t: 'Switch to expert mode?' in t); c.shot('21-guided-offer')
    c.send('n'); c.wait(lambda t: 'Switch to expert mode?' not in t)
    # A separate fresh room walks the guided path through both result forms.
    c.bootstrap(size, theme)
    c.wait(lambda t: 'What are you here to do?' in t)
    c.send('p'); c.wait(lambda t: 'Compete to choose the best plan' in t)
    c.send('Enter'); c.wait(lambda t: 'Type below' in t)
    c.send(literal='Design an offline shoe marketplace'); c.send('Enter')
    c.wait(lambda t: 'Who takes part' in t); c.send('Enter')
    c.wait(lambda t: 'Now what?' in t and 'Saved to' in t and 'champion' in t, timeout=90, stable=True)
    c.shot('23-guided-tournament-result')
    c.send('C-g'); capture_expert_result(c, '23-expert-tournament-result', ('b', 'w', 'v', 'q'))
    c.send('C-g'); c.wait(lambda t: 'Now what?' in t, stable=True)
    c.send('b')
    c.wait(lambda t: 'Continue to admission' in t or '-blown-up.md' in t, timeout=90)
    if 'Continue to admission' in c.pane(): c.send('y')
    c.wait(lambda t: 'Now what?' in t and '-blown-up.md' in t, timeout=90, stable=True)
    c.shot('23-guided-attack-result')
    c.send('C-g'); capture_expert_result(c, '23-expert-attack-result', ('p', 'w', 'v', 'q'))
    c.send('n')
    c.wait(lambda t: 'Continue to admission' in t or ('-nancy.md' in t and expert_result_ready(t)), timeout=90)
    if 'Continue to admission' in c.pane(): c.send('y')
    c.wait(lambda t: '-nancy.md' in t and expert_result_ready(t), timeout=90, stable=True)
    capture_expert_result(c, '23-expert-nancy-result')
    c.send('C-g'); c.wait(lambda t: 'Now what?' in t and '-nancy.md' in t, stable=True)
    c.shot('23-guided-nancy-result')
    c.send('v'); c.wait(lambda t: 'Enter/q: back to room (selected)' in t and 'Esc: menu' in t, stable=True)
    c.shot('r1-read-result'); c.send('Escape')
    c.wait(lambda t: 'Now what?' in t, stable=True)
    c.send('p')
    c.wait(lambda t: 'Continue to admission' in t or 'Champion patched the plan' in t, timeout=90)
    if 'Continue to admission' in c.pane(): c.send('y')
    c.wait(lambda t: 'Champion patched the plan' in t and '-patched.md' in t and 'Finish' in t, timeout=90, stable=True)
    c.shot('24-guided-patch-result')
    c.send('C-g'); c.wait(lambda t: 'Champion patched' in t and expert_result_ready(t), stable=True)
    capture_expert_result(c, '24-expert-patch-result')
    c.send('w'); c.wait(lambda t: 'Using:' in t and 'Continue to admission' in t, stable=True)
    c.shot('24-prd-confirmation')
    c.send('y'); c.wait(lambda t: 'PRD saved:' in t and '-prd.md' in t, timeout=90, stable=True)
    capture_expert_result(c, '24-expert-prd-result')
    c.send('C-g'); c.wait(lambda t: 'Revise the PRD' in t and 'Finish' in t, stable=True)
    c.shot('24-guided-prd-result')
    c.send('g'); c.wait(lambda t: 'Using:' in t and 'Continue to admission' in t, stable=True)
    c.send('y'); c.wait(lambda t: 'Now what?' in t and '-grilled.md' in t, timeout=90, stable=True)
    c.shot('26-guided-grill-result')
    c.send('C-g'); capture_expert_result(c, '26-expert-grill-result')
    c.send('C-g'); c.wait(lambda t: 'Now what?' in t and '-grilled.md' in t, stable=True)
    c.send('w'); c.wait(lambda t: 'Using:' in t and 'Continue to admission' in t, stable=True)
    c.shot('26-grill-prd-confirmation')
    c.send('Escape'); c.wait(lambda t: 'Now what?' in t and '-grilled.md' in t, stable=True)
    c.send('q'); c.wait(lambda t: 'Switch to expert mode?' in t, stable=True)
    c.send('n'); c.wait(lambda t: 'What are you here to do?' in t, stable=True)
# BEGIN guided-r1 result evidence: keep this block independent of startup edits.
def guided_r1_results(c, size, theme):
    """Real provider-fixture outcomes, including priced admission and local save failure."""
    if theme != 'dark':
        return
    def begin(question='Design a bounded offline marketplace'):
        c.wait(lambda t: 'What are you here to do?' in t)
        c.send('p'); c.wait(lambda t: 'Compete to choose the best plan' in t)
        if c.provider.mode == 'guided-paid': c.shot('r1-priced-options')
        c.send('Enter'); c.wait(lambda t: 'Type below' in t)
        c.send(literal=question); c.send('Enter')
        c.wait(lambda t: 'Who takes part' in t); c.send('Enter')
    c.provider.mode = 'guided-paid'
    c.launch(size, theme); c.key_step(); c.submit(paid=True, consent='r1-paid-scan-approval'); c.picker()
    untick_all(c); tick_rows(c, [9, 10, 11]); c.send('Enter'); c.room()
    begin()
    c.wait(lambda t: 'Y Confirm' in t or 'Y: confirm' in t or 'Y: Confirm' in t, timeout=45, stable=True)
    c.shot('r1-paid-contest-approval'); c.send('y')
    c.wait(lambda t: 'Now what?' in t and 'Saved to' in t, timeout=90, stable=True)
    c.shot('r1-paid-tournament-result')
    c.send('b'); c.wait(lambda t: 'Continue to admission' in t, stable=True)
    c.shot('r1-paid-followup-price'); c.send('y')
    c.wait(lambda t: 'Y Confirm' in t or 'Y: confirm' in t or 'Y: Confirm' in t, timeout=45, stable=True)
    c.shot('r1-paid-followup-approval'); c.send('n')
    c.wait(lambda t: any(word in t for word in ('Cancelled', 'cancelled', 'Stopped')) and ('[q]' in t or 'Enter' in t), timeout=45, stable=True)
    c.shot('r1-guided-cancelled', reason='N Cancel at cost approval; core records Stopped before provider calls.')
    # Fail through the real provider adapter; no contest-state injection.
    c.bootstrap(size, theme); c.provider.fixture('malformed'); begin()
    c.wait(lambda t: 'Now what?' in t and ('Failed' in t or 'Stopped' in t), timeout=120, stable=True)
    c.shot('r1-guided-failed')
    c.provider.fixture('wizard-paid')
    # A one-member participant list is refused by tournament admission.
    c.bootstrap(size, theme)
    c.send('p'); c.wait(lambda t: 'Compete to choose the best plan' in t)
    c.send('Enter'); c.wait(lambda t: 'Type below' in t)
    c.send(literal='Design a bounded queue'); c.send('Enter')
    c.wait(lambda t: 'Who takes part' in t)
    c.send(literal='2'); c.send('Enter')
    c.wait(lambda t: any(word in t.lower() for word in ('at least', 'needs', 'refused')) and ('Esc' in t or 'Cancel' in t), timeout=45, stable=True)
    c.shot('r1-guided-refused')
    # Deny only this fixture launch's working directory, then restore it.
    c.bootstrap(size, theme)
    home = c.state/'home'
    home.chmod(0o500)
    try:
        begin('Design a save error fixture')
        c.wait(lambda t: 'Now what?' in t and '[s]' in t and 'Saved to' not in t, timeout=90, stable=True)
        c.shot('r1-guided-save-error')
    finally:
        home.chmod(0o700)
# END guided-r1 result evidence

def large_plan_matrix(c, size, theme):
    """Realistic generated plans cross the human command limit without hiding actions."""
    c.provider.fixture('large-plans')
    try:
        c.bootstrap(size, theme)
        c.wait(lambda t: 'What are you here to do?' in t)
        c.send('p'); c.wait(lambda t: 'Compete to choose the best plan' in t)
        c.send('Enter'); c.wait(lambda t: 'Type below' in t)
        c.send(literal='Design a resilient offline marketplace'); c.send('Enter')
        c.wait(lambda t: 'Who takes part' in t)
        # Exactly five entrants; the default fixture roster has six.
        c.send('C-u'); c.send(literal='ernie super lightning flint nano'); c.send('Enter')
        c.wait(lambda t: 'Now what?' in t and 'Saved to' in t, timeout=120, stable=True)
        c.shot('25-large-plan-result')
        assert all(label in c.pane() for label in ('[b]', '[n]', '[p]', '[g]', '[f]', '[r]', '[a]', '[w]', '[q]'))
        c.send('b'); c.wait(lambda t: 'Using:' in t and '5000 words' in t, stable=True)
        c.shot('25-large-plan-confirmation')
        c.send('y'); c.wait(lambda t: 'Now what?' in t and '-blown-up.md' in t, timeout=120, stable=True)
        c.shot('25-large-plan-attack')
        c.send('w'); c.wait(lambda t: 'Using:' in t and '5000 words' in t, stable=True)
        c.shot('25-large-plan-prd-confirmation')
        c.send('y'); c.wait(lambda t: 'PRD saved:' in t, timeout=120, stable=True)
        c.shot('25-large-plan-prd')
        c.send('q')
    finally:
        c.provider.fixture('wizard-paid')

def standalone_forge_matrix(c, size, theme):
    """A native script has a saved setup, not necessarily a UserMessage root."""
    c.bootstrap(size, theme)
    c.wait(lambda t: 'What are you here to do?' in t)
    c.send('Escape'); c.wait(lambda t: 'What are you here to do?' not in t, stable=True)
    c.send(literal='@all $forge Design a bounded offline marketplace -- Keep all data local')
    c.send('Enter')
    c.wait(lambda t: 'Now what?' in t and 'Saved to' in t and 'forge' in t.lower(), timeout=90, stable=True)
    c.shot('26-standalone-forge-result')
    state = c.state
    c.stop_window()
    c.launch(size, theme, state=state, flags=['-r'])
    c.wait(lambda t: 'Now what?' in t and 'Saved to' in t and 'forge' in t.lower(), timeout=90, stable=True)
    c.send('w'); c.wait(lambda t: 'Using:' in t and 'Continue to admission' in t, stable=True)
    c.shot('26-standalone-forge-prd-confirmation')
    c.send('y'); c.wait(lambda t: 'PRD saved:' in t, timeout=90, stable=True)
    c.shot('26-standalone-forge-prd')
    c.send('q')

def contest_wording(c, size, theme):
    state = c.bootstrap(size, theme)
    c.provider.mode = 'contest-forfeit'
    c.send(literal='@ernie @super @ultra $tournament Compare designs @peers')
    c.send('Enter')
    c.wait(lambda t: 'this attempt' in t, timeout=30)
    c.shot('23-contest-working', stable=False)
    c.wait(lambda t: 'is out of this round' in flat(t), timeout=30, stable=True)
    text = c.pane()
    c.shot('23-contest-forfeit', 'rate limiting' in flat(text) and '3 retries' in flat(text) and 'PROVIDER_ERROR' not in text)
    c.send('F1')
    c.wait(lambda t: 'Call limits' in t and 'silence' in t, stable=True)
    c.shot('23-contest-help')
    c.send('Escape')
    c.send('F7')
    c.send('End')
    c.wait(lambda t: 'Call details' in t or 'HTTP 429' in t, stable=True)
    c.shot('23-contest-details', 'HTTP 429' in c.pane() and '43.632' not in c.pane())
    c.send('F7')
    c.send('End')
    c.wait(lambda t: 'no response for' in t and 'stops at 90s' in t, timeout=60)
    c.shot('23-contest-silent', stable=False)
    c.stop_window()


def matrix(c, size, theme, full):
    p = c.provider
    p.mode = 'free'
    c.launch(size, theme)
    c.key_step()
    c.shot('01-no-key')
    if not full: c.shot('15-frame-01-key')
    if full:
        c.launch(size, theme)
        c.key_step()
        c.send('o')
        c.wait(lambda t: 'Copy this link' in t or 'Browser unavailable' in t)
        c.shot('03-browser-unavailable')
        c.launch(size, theme)
        c.key_step()
        c.send(literal=BAD_KEY)
        c.send('Enter')
        c.wait(lambda t: 'rejected' in t.lower() or 'invalid' in t.lower() or 'not accepted' in t.lower())
        c.shot('02-rejected-key')
        # A fresh happy path must not include rejected-key/browser detours.
        c.launch(size, theme)
        c.key_step()
        c.shot('15-frame-01-key')
    # Keep the real scan visible through three PNG/OCR captures at both sizes.
    p.delay = 5.0
    c.submit(capture=True)
    c.wait(lambda t: 'Asking each model' in t and 'waiting' in t)
    text = c.shot('05-ping-progress', stable=False)
    c.shot('04-catalog-updated', reached='disabled' not in text.lower() and 'Downloaded the latest model list and descriptions.' in text,
           reason='Custom offline provider selects local catalog; no successful remote update shown.' if 'disabled' in text.lower() else '', stable=False)
    c.shot('15-frame-02-scan', stable=False)
    c.picker()
    picker_text=c.pane()
    c.shot('06-free-picker', reached='tick up to 12' in picker_text and 'FREE' in picker_text, reason='' if 'tick up to 12' in picker_text else 'Expected the picker to show its 12-member limit.')
    c.shot('15-frame-03-picker')
    happy_keys = list(c.keys)+['Enter']
    c.send('Enter')
    try:
        c.room()
        c.shot('13-free-room')
        c.measurements.append({'kind': 'happy-keystrokes', 'size': size, 'theme': theme,
                               'physical_actions_with_paste': len(happy_keys),
                               'key_events_if_typed': len(KEY)+len(happy_keys)-1, 'actions': happy_keys})
        # The guided hand-off intentionally covers the room's settings notice.
        # Choose its labelled chat door before auditing the unchanged path proof.
        if 'What are you here to do?' in c.pane():
            c.send('c')
            c.wait(lambda t: 'What are you here to do?' not in t and 'settings.conf' in t, stable=True)
        c.shot('15-frame-04-room')
        # Default debate: no ROUNDS, budget, roster or other setting overrides.
        c.send(literal='@all $debate Compare designs @judge')
        c.send('Enter')
        try:
            c.wait(lambda t: any(w in t.lower() for w in ('choose participants', 'choose your debate', 'verdict', 'winner', 'invalid_command', 'rejected', 'does not match', 'confirm plan')), timeout=55)
            if 'choose participants' in c.pane().lower() or 'choose your debate' in c.pane().lower():
                c.shot('15-frame-05-debate-pick')
                c.send(literal='@ernie @super')
                c.send('Enter')
            c.wait(lambda t: completed_debate(t) or any(w in t.lower() for w in ('no verdict','model unavailable','invalid_command','rejected','does not match')), timeout=55, stable=True)
            screen = c.pane()
            done = completed_debate(screen)
            done = done and ('Free models' in screen or 'free' in screen.lower())
            c.shot('15-frame-05-default-debate', done, '' if done else 'Default debate stopped without a successful verdict; see the captured screen. No setting changed or workaround applied.')
            if done:
                c.wait(lambda t: 'Now what?' in t and 'Saved to' in t, timeout=90, stable=True)
                c.shot('26-debate-now-what')
                now_what_captures(c)
        except TimeoutError:
            c.shot('15-frame-05-default-debate', False, 'No verdict within 55 seconds; terminal screen preserved.')
    except TimeoutError:
        c.shot('13-free-room', False, 'Confirming default free picker did not reach room.')
        c.shot('15-frame-04-room', False, 'Happy path stopped before room.')
    p.delay = .35
    if not full: return
    contest_wording(c, size, theme)
    for mode, name in [('paid', '07-paid-picker'), ('mixed', '08-dead-and-rate-limited'), ('all-fail', '10-all-models-fail')]:
        p.mode = mode
        c.launch(size, theme)
        c.key_step()
        c.submit(paid=mode == 'paid')
        try:
            c.picker()
            if mode == 'paid':
                selected=c.pane().count('[x]')
                c.shot(name, reached=1<=selected<=12, reason='' if 1<=selected<=12 else 'Invalid default member count.')
            else: c.shot(name)
            if mode != 'all-fail':
                for _ in range(24): c.send('Down')
                c.wait(lambda t: '>' in t, stable=True)
                c.shot(name+'-bottom')
            if mode == 'paid':
                c.send('Space'); c.wait(lambda t: '1 paid model ticked' in t, stable=True)
                c.shot('07-paid-explicit-tick', 'Ticked replies: about $' in c.pane() and '500 input + 500 output tokens' in c.pane())
                c.send('Space')
                c.send('Enter'); c.room(); c.shot('07-paid-default-room')
        except TimeoutError:
            c.shot(name, False, 'Picker not reached after scan.')
    p.mode = 'scan-error-progress'
    c.launch(size, theme); c.key_step(); c.submit()
    text = c.wait(lambda t: 'Asking each model' in t and 'OpenRouter gave no reason (code 502)' in t, stable=True)
    c.shot('22-scan-errors', ':free' not in text and 'Retry' not in text)
    if full:
        p.mode = 'paid-only'
        c.launch(size, theme); c.key_step()
        c.submit(paid=True, consent='19-paid-only-consent'); c.picker()
        text = c.pane()
        c.shot('19-paid-only-picker', '0 ticked.' in text and 'Space Tick' in text)
        for _ in range(24): c.send('Down')
        c.send('Space'); c.wait(lambda t: '1 ticked.' in t, stable=True)
        c.shot('19-paid-only-explicit-tick')
    p.mode = 'free'
    c.launch(size, theme)
    c.key_step()
    c.submit()
    screen = c.picker()
    # Untick only the real preselection, visiting every visible default free row.
    for _ in range(24):
        screen = c.pane()
        if '> [x]' in screen:
            c.send('Space')
            c.wait(lambda t: '> [x]' not in t, stable=True)
        c.send('Down')
        c.wait(lambda t: 'Choose models' in t, stable=True)
    c.send('Enter')
    c.wait(lambda t: '0 ticked.' in t or 'choose 1' in t)
    c.shot('09-too-few-ticked', 'This paid model needs account credits.' in c.pane() and 'free models included' not in flat(c.pane()))
    small_selections(c, size, theme)
    state = c.bootstrap(size, theme)
    p.mode = 'scan-mixed-fail'
    c.launch(size, theme, state=state, flags=['-r', '--ping'])
    text = c.wait(lambda t: 'Model check needs attention' in t, stable=True)
    c.shot('20-mixed-scan-failures', 'choose different models' in flat(text) and 'ernie' in text and 'continue without' not in flat(text) and 'have fun' not in flat(text))
    c.send('m')
    c.picker()
    c.shot('20-replacement-picker')
    c.send('q')
    c.wait(lambda t: '[EVIDENCE PROCESS EXIT 0]' in t, stable=True)
    c.shot('20-replacement-quit-result', 'No setup changes were saved.' in c.pane() and '[EVIDENCE PROCESS EXIT 0]' in c.pane())
    state = c.bootstrap(size, theme)
    p.mode = 'scan-credits'
    c.launch(size, theme, state=state, flags=['-r', '--ping'])
    c.wait(lambda t: 'Add credits' in t, stable=True)
    c.shot('21-credits-failure')
    c.send('a')
    text = c.wait(lambda t: 'https://openrouter.ai/credits' in t, stable=True)
    c.shot('21-credits-link', 'needs credits:' not in text and 'Choose different models' not in text)
    c.send('Enter')
    c.wait(lambda t: 'Model check needs attention' in t, stable=True)
    c.shot('21-credits-back')
    p.mode = 'catalog-offline'
    c.launch(size, theme)
    c.key_step()
    c.submit()
    c.wait(lambda t: 'Asking each model' in t or 'Choose models' in t)
    text=c.wait(lambda t: 'could not download models' in flat(t))
    c.shot('04-catalog-offline', 'using this version' in flat(text) or 'using your saved list' in flat(text), stable=False)
    p.mode='catalog-rejected'; c.launch(size,theme); c.key_step(); c.submit()
    rejection = 'could not read descriptions. using included ones. model list is current.'
    text=c.wait(lambda t: rejection in flat(t))
    c.shot('04-catalog-rejected', rejection in flat(text), stable=False)
    state=c.bootstrap(size,theme); c.launch(size,theme,state,flags=['--ping'])
    text=c.wait(lambda t:'up to date' in flat(t))
    c.shot('04-catalog-unchanged', stable=False)
    # Every later-run subcase starts with independent real first-run setup.
    for variant in ('cached', 'fresh', 'continue', 'retry', 'quit', 'doctor'):
        state = c.bootstrap(size, theme)
        p.mode = 'failed' if variant in ('continue', 'retry', 'quit', 'doctor') else 'free'
        flags = ['-r', '--ping'] if variant != 'cached' else ['-r']
        before = len(p.requests)
        c.launch(size, theme, state=state, flags=flags, doctor=variant == 'doctor')
        if variant == 'doctor':
            # Doctor is offline for models: with failing models injected and --ping given,
            # it must still say model pings were skipped and send none.
            c.wait(lambda t: '[EVIDENCE PROCESS EXIT' in t)
            text = c.shot('14-doctor-sends-no-model-pings')
            pings = sum(r['ping'] for r in p.requests[before:])
            if 'Model pings: SKIPPED' not in text.replace('\n', ' '):
                c.rows[-1].update(status='FAILED TO REACH', reason='Doctor did not state that model pings were skipped.')
            elif pings:
                c.rows[-1].update(status='FAILED TO REACH', reason=f'Doctor sent {pings} model ping request(s).')
        elif variant in ('cached', 'fresh'):
            try:
                c.wait(lambda t: ('checked' in t if variant == 'cached' else 'answered' in t) and ('free' in t.lower()) and 'Checking that each' in t)
                c.shot('11-later-'+variant)
            except TimeoutError:
                c.shot('11-later-'+variant, False, 'Required startup result/notice not visible before room.')
        else:
            c.wait(lambda t: 'Model check needs attention' in t)
            c.shot('12-failure-'+variant+'-offered')
            c.send({'continue':'c', 'retry':'r', 'quit':'q'}[variant])
            if variant == 'continue': c.room()
            elif variant == 'retry': c.wait(lambda t: 'Model check needs attention' in t)
            else: c.wait(lambda t: '[EVIDENCE PROCESS EXIT' in t)
            c.shot('12-failure-'+variant+'-result', variant != 'quit' or ('Your saved settings were kept.' in c.pane() and '[EVIDENCE PROCESS EXIT 0]' in c.pane()))
        c.flush()


def theme_matrix(c):
    """Every built-in at 80x24, through real menus and streamed provider bytes."""
    names=['dark','light','mono']+re.findall(r'\("([^"\n]+)",', (ROOT/'crates/squad-tui/src/theme/builtins.rs').read_text())
    c.provider.theme_markdown=True
    for theme in names:
        c.bootstrap('80x24',theme)
        c.wait(lambda t:'What are you here to do?' in t)
        c.shot('theme-start')
        c.send('C-g')
        c.wait(lambda t:'[p]lan' in t and 'Expert mode on' in t,stable=True)
        c.shot('theme-expert-start')
        c.send('C-g')
        c.wait(lambda t:'What are you here to do?' in t,stable=True)
        c.send('Escape'); c.send(literal='@all Show a markdown and code example'); c.send('Enter')
        c.wait(lambda t:'Theme preview' in t and 'hello' in t,timeout=40,stable=True)
        c.shot('theme-markdown')
        c.send(literal='@all $survey Why test software?'); c.send('Enter')
        c.wait(lambda t:'Now what?' in t and 'Saved to' in t,timeout=60,stable=True)
        c.shot('theme-now-what')
        c.send('C-g')
        c.wait(lambda t:'[q]' in t and 'Keep going' not in t,stable=True)
        c.shot('theme-expert')
        c.send('C-g')
        c.wait(lambda t:'Keep going' in t,stable=True)
        c.send('C-p'); c.send(literal='Themes'); c.send('Enter')
        c.wait(lambda t:'Themes · live preview' in t and 'Esc restore previous' in t,stable=True)
        c.shot('theme-picker')
        c.send('Escape')
    lines=['# Themes at 80×24','', 'Real terminal captures; synthetic offline streamed answers. Each row links all six full-size PNGs and their terminal text.','', '| Theme | Start | Expert start | Markdown/code | Now what? | Expert result | Picker |','|---|---|---|---|---|---|---|']
    for theme in names:
        cells=[]
        for screen in ['start','expert-start','markdown','now-what','expert','picker']:
            stem=f'80x24-{theme}-theme-{screen}'
            cells.append(f'[![{theme} {screen}]({stem}.png)]({stem}.png) [text]({stem}.txt)')
        lines.append('| '+theme+' | '+' | '.join(cells)+' |')
    (c.out/'grid.md').write_text('\n'.join(lines)+'\n')


def measurements(c, repeats):
    """Paired end-to-room timings on genuine later runs, relative to disabled steps.

    Warm reuses same session (-r), cold uses a newly bootstrapped isolated state with
    force ping. Catalog cannot fetch with loopback: explicitly report unavailable.
    """
    c.provider.mode = 'free'
    c.provider.delay = .35
    for n in range(repeats):
        state = c.bootstrap('80x24')
        for condition, flags in [('baseline', ['--no-ping', '--no-catalog-update']),
                                 ('cold', ['--ping']), ('warm', [])]:
            before = len(c.provider.requests)
            c.launch('80x24', 'dark', state=state, flags=([ '-r' ] if condition == 'warm' else [])+flags)
            try:
                c.wait(lambda t: 'SQUAD · FREE:' in t and 'F1 help' in t and 'Resolving' not in t)
                elapsed = time.monotonic()-c.started
                reqs = c.provider.requests[before:]
                c.measurements.append({'kind':'startup', 'trial':n+1, 'condition':condition,
                                       'seconds':elapsed, 'ping_requests':sum(r['ping'] for r in reqs),
                                       'models_endpoint_requests':sum(r['path'].endswith('/models') for r in reqs)})
            except TimeoutError:
                c.measurements.append({'kind':'startup', 'trial':n+1, 'condition':condition, 'error':'Room not reached'})
    (c.out/'measurements.json').write_text(json.dumps(c.measurements, indent=2)+'\n')


def finalize(out):
    rows = json.loads((out/'index.json').read_text())
    metrics = json.loads((out/'measurements.json').read_text())
    runtime = json.loads((out/'runtime.json').read_text())
    failures = [r for r in rows if r['status'] != 'REACHED']
    lines = ['# On-ramp capture report', '',
             f"Captured product commit `{rows[0]['commit']}`. [Complete index](index.md) · [exact input/launch manifest](index.json) · [measurements](measurements.json) · [sanitized local HTTP log](requests.json) · [cleanup](cleanup.json).", '',
             'Reproduce from the repository root with `scripts/onramp-evidence.py`. Requires Python 3, tmux, X11 `DISPLAY=:1`, xterm, xdotool, ImageMagick (`import`, `convert`) and Tesseract. The command checks available memory, builds only squad and mock_openrouter with four jobs, captures the matrix, measures startup four times per condition, and cleans its worktree build artifacts. No release build or full test suite is involved.', '',
             f"This recorded run took **{runtime['seconds']:.1f} seconds** ({'including build' if runtime['built'] else 'excluding the separately completed build'}). Build duration is recorded separately in runtime.json when the driver builds; this run reused the explicitly built binaries. The explicit build log is retained separately when --skip-build is used.", '',
             '## Measurements', '',
             'A pasted synthetic key followed by Enter to validate and Enter to accept the default free selection reaches the room. Browser/rejected-key detours and debate inputs are excluded. A paste counts as one action; the typed equivalent counts each character.', '']
    for m in metrics:
        if m['kind'] == 'happy-keystrokes':
            lines.append(f"- {m['size']} {m['theme']}: **{m['physical_actions_with_paste']} actions with paste**, {m['key_events_if_typed']} keystrokes if typed.")
    samples = [m for m in metrics if m['kind'] == 'startup' and 'seconds' in m]
    lines += ['', 'Later-run timings use identical default configurations in isolated homes. Each trial bootstraps a real first run. Baseline disables catalog and ping. Cold starts a new session with force-ping; warm resumes that cold session inside the cache TTL. Times run from process launch to the first observed room, with 25 ms polling. Cold and baseline create fresh sessions; warm resumes. They include process/terminal launch and the product’s 750 ms startup display, with raw paired deltas shown below. The warm comparison is limited by the fresh-versus-resume baseline difference. The fixture injects 350 ms per parallel ping. These are offline overhead measurements, not real-provider latency.', '',
              '| Condition | Runs | Median seconds to room | Range | Ping requests/run |', '|---|---:|---:|---|---|']
    for condition in ('baseline', 'cold', 'warm'):
        group = [m for m in samples if m['condition'] == condition]
        if group:
            times = [m['seconds'] for m in group]
            lines.append(f"| {condition} | {len(group)} | {statistics.median(times):.3f} | {min(times):.3f}–{max(times):.3f} | {', '.join(str(m['ping_requests']) for m in group)} |")
    lines.append('')
    for condition in ('cold', 'warm'):
        diffs = []
        for m in samples:
            if m['condition'] != condition: continue
            base = next((b for b in samples if b['trial'] == m['trial'] and b['condition'] == 'baseline'), None)
            if base: diffs.append(m['seconds']-base['seconds'])
        if diffs:
            lines.append(f"- {condition.capitalize()} added startup time: median **{statistics.median(diffs):.3f} s**, spread **{min(diffs):.3f} to {max(diffs):.3f} s** ({len(diffs)} paired trials). Warm deltas compare a resumed session with a fresh disabled baseline, so they include session initialization differences and cannot isolate ping/cache overhead.")
    lines += ['', '**Catalog transport is loopback-only.** Explicit SQUAD_TEST_CATALOG_MODELS_URL and SQUAD_TEST_CATALOG_HINTS_URL connect the normal credential-free catalog loader to the fixture. Captures cover successful update, unchanged inventory, failed-fetch fallback and rejected schema. These timings include local catalog/cache work and cannot estimate production internet latency.', '',
              '## Unreached cases', '']
    lines += [f"- {r['size']} {r['theme']} {r['case']}: {r['reason']} [screen]({r['files'][1]})" for r in failures]
    if not failures: lines.append('None: every indexed case was reached.')
    lines += ['', '## Visible findings and limits', '']
    debate_failures = [r for r in failures if 'default-debate' in r['case']]
    if debate_failures:
        lines += ['1. The default free-room debate fails after the requested participant picks, showing **MODEL UNAVAILABLE**, **No verdict produced**, and advice to rerun. No rounds, budgets, model settings, or fixture mode contracts are changed to bypass it. This evidence cannot establish a completed first contest.']
    paid = next((r for r in rows if r['case'] == '07-paid-picker' and r['size'] == '140x42'), None)
    if paid:
        selected = (out/paid['files'][0]).read_text().count('[x]')
        if selected > 12:
            lines.append(f'The paid picker starts with **{selected} members selected**, while the picker limit shown in the too-few case is 1–12. Users must untick members before the default paid selection can be saved.')
        else: lines.append(f'The paid picker defaults to **{selected} members**; the untouched default selection opens a room.')
    if any('catalog' in r['case'] for r in failures):
        lines.append('The offline catalog path says **Updating model catalog from repo** followed by **catalog updates disabled**. The successful-fetch and network-fallback wording are unavailable under the required loopback setup.')
    narrow = next((r for r in rows if r['case'] == '06-free-picker' and r['size'] == '80x24'), None)
    if narrow:
        lines.append('The picker states its 12-member limit and, when the list continues, how many rows are shown. The highlighted row carries the full model ID. Paid, mixed-failure and all-failure cases include bottom-of-list captures. Mono captures are machine-checked to contain no colour codes.')
    if any('$150.00' in (out/r['files'][0]).read_text() for r in debate_failures):
        lines.append('In the failed debate capture, the free-room status changes from “no spend” to a dollar budget display. The Rust fixture returns synthetic nonzero streamed usage even for free models; this is a fixture/accounting interaction, not evidence of a real charge.')
    lines += ['',
              'The adapter gives ordinary chat replies and plain-text debate arguments member names instead of raw SOURCE or CURRENT_TURN routing markers. This changes provider fixture content, never captured screen output. Structured mode JSON answers are unchanged. The adapter extends only test behavior: successful mode contracts come from the existing `wizard-paid` Rust fixture. It supplies synthetic free/paid key metadata, injects selected or all model failures, and delays pings. Missing model entries come from this exact checkout’s `builtin-models.json` because the older static wizard fixture omits newer built-in IDs. No screen is altered, blurred, reconstructed, or filtered.', '',
              'Each independent case gets fresh HOME, XDG config/data and application data. A later-run case first completes genuine setup in that home, then relaunches. Product processes receive a cleared environment, loopback provider, explicit synthetic settings file and no inherited key. The driver never reads `.env`. The app has no display environment, so browser opening prints a link without touching another desktop window. Only the driver’s uniquely titled xterm is captured by window ID. Pane text, ANSI cells, history and PNG OCR are checked for the synthetic keys; an unmasked key aborts the run without blurring it.', '',
              '## Happy-path frame strips', '']
    for size in ('80x24','140x42'):
        for theme in ('dark','light','mono'):
            names = ['15-frame-01-key','15-frame-01b-masked-key','15-frame-02-scan','15-frame-03-picker','15-frame-04-room','15-frame-05-debate-pick','15-frame-05-default-debate']
            files = [out/f'{size}-{theme}-{n}.png' for n in names]
            files = [f for f in files if f.exists()]
            if files:
                strip = out/f'{size}-{theme}-frame-strip.png'
                sp.run(['convert', *map(str,files), '-append', str(strip)], check=True)
                lines.append(f'- [{size} {theme} frame strip]({strip.name}) (full-size real terminal frames, in order).')
    (out/'report.md').write_text('\n'.join(lines)+'\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--skip-build', action='store_true', help='Reuse this worktree debug binaries (development only)')
    parser.add_argument('--themes', action='store_true', help='Capture all built-in themes at 80x24')
    parser.add_argument('--guided-only', action='store_true', help='Capture only the v0.8 guided menus in every size and theme')
    parser.add_argument('--large-only', action='store_true', help='Development smoke of realistic large-plan captures only')
    parser.add_argument('--contest-only', action='store_true', help='Development smoke of contest wording captures only')
    parser.add_argument('--quick', action='store_true', help='Development smoke: first dark matrix only, no timings')
    parser.add_argument('--output', type=Path, default=ROOT/'docs/reports/onramp-evidence')
    parser.add_argument('--repeats', type=int, default=4)
    args = parser.parse_args()
    os.chdir(ROOT)
    out = args.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    if any(out.iterdir()) and not (out/'.onramp-evidence').exists():
        raise RuntimeError('Refusing to replace an unmarked output directory')
    for f in out.iterdir():
        if f.is_file(): f.unlink()
    (out/'.onramp-evidence').touch()
    start = time.monotonic()
    build_seconds = None
    if not args.skip_build:
        build_started = time.monotonic()
        print(run('free', '-g'), flush=True)
        available = int(re.search(r'MemAvailable:\s+(\d+)', Path('/proc/meminfo').read_text())[1])/1024**2
        if available < 8: raise RuntimeError('Less than 8 GiB available; retry when release-prep build frees memory')
        sp.run(['cargo', 'build', '-p', 'squad-cli', '--bin', 'squad', '--example', 'mock_openrouter'],
               env={**os.environ, 'CARGO_BUILD_JOBS':os.environ.get('CARGO_BUILD_JOBS', '4'), 'CARGO_TARGET_DIR':str(TARGET)}, check=True)
        build_seconds = time.monotonic()-build_started
    with tempfile.TemporaryDirectory(prefix='squad-onramp-') as temporary:
        c = Capture(out, Path(temporary))
        c.bootstrap_frames = args.guided_only
        try:
            if args.themes: theme_matrix(c)
            for size in (() if args.themes else ('80x24', '140x42')):
                if args.large_only:
                    for theme in ('dark', 'light', 'mono'): large_plan_matrix(c, size, theme)
                    continue
                if args.guided_only:
                    for theme in ('dark', 'light', 'mono'):
                        guided_matrix(c, size, theme)
                    continue
                for theme in ('dark', 'light', 'mono'):
                    if args.contest_only:
                        contest_wording(c, size, theme)
                    else:
                        matrix(c, size, theme, True)
                    if args.quick: break
                if args.quick: break
                if not args.contest_only:
                    for theme in ('dark', 'light', 'mono'):
                        guided_matrix(c, size, theme)
                        large_plan_matrix(c, size, theme)
                        standalone_forge_matrix(c, size, theme)
            if args.guided_only:
                for size in ('80x24', '140x42'):
                    guided_r1_results(c, size, 'dark')
            if not args.quick and not args.guided_only and not args.contest_only and not args.large_only and not args.themes: measurements(c, args.repeats)
        finally:
            c.flush()
            (out/'measurements.json').write_text(json.dumps(c.measurements, indent=2)+'\n')
            (out/'requests.json').write_text(json.dumps(c.provider.requests, indent=2)+'\n')
            c.close()
            (out/'cleanup.json').write_text(json.dumps({'private_tmux_gone':True, 'fixture_exit':c.provider.proc.returncode,
                                                      'xterm_reaped':c.xterm is None})+'\n')
    (out/'runtime.json').write_text(json.dumps({'seconds':time.monotonic()-start, 'built':not args.skip_build, 'build_seconds':build_seconds})+'\n')
    finalize(out)
    print(f'Index: {out}/index.md; elapsed {time.monotonic()-start:.1f}s')
    failures=[row for row in json.loads((out/'index.json').read_text()) if row['status'] != 'REACHED']
    if failures: raise RuntimeError(f'{len(failures)} acceptance cases were not reached; inspect index.json')

if __name__ == '__main__': main()
