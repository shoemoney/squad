#!/usr/bin/env python3
"""Pinned offline terminal review. Use drive.sh to enforce network isolation."""
import argparse
import contextlib
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import sqlite3
import signal
import subprocess as sp
import sys
import threading
import time

from provider import Provider

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SCENARIOS = ('happy', 'large-32k', 'large-64k', 'large-74k', 'auth-401', 'rate-429',
             'timeout-504', 'context-refused', 'save-failed', 'disconnect-resume', 'cancelled-contest')


def decision_ready(text):
    return 'Now what?' in text and 'Saving result' not in text


def run(*args, **kw):
    return sp.check_output(list(map(str, args)), text=True, **kw)


class Capture:
    def __init__(self, args):
        self.args = args
        self.out = args.output.resolve()
        self.out.mkdir(parents=True, exist_ok=False)
        self.socket = f'review-kit-{os.getpid()}'
        self.origin = time.monotonic()
        self.n = 0
        self.window = None
        self.xterm = None
        self.log = open(self.out/'events.jsonl', 'w')
        self.state = self.out/'state'
        self.state.mkdir()
        for folder in ('home', 'data', 'results'):
            (self.state/folder).mkdir(mode=0o700)
        self.provider = Provider(args.provider, self.out, args.scenario)
        self.emit({'type':'manifest', 'clock':'CLOCK_MONOTONIC (Python time.monotonic)',
                   'origin_seconds':self.origin, 'cast_origin':'same origin_seconds; times are relative seconds',
                   'scenario':args.scenario, 'size':args.size, 'theme':args.theme,
                   'binary':str(args.binary), 'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),
                   'source_commit':args.source_commit or json.loads((HERE/'pin.json').read_text())['commit'],
                   'driver_sha256':hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                   'recorder_sha256':hashlib.sha256((HERE/'record.py').read_bytes()).hexdigest(),
                   'provider_sha256':hashlib.sha256(args.provider.read_bytes()).hexdigest(), 'network':'private network namespace; loopback only',
                   'capture':'tmux capture-pane + ImageMagick import of owned xterm, as onramp-evidence.py',
                   'settle':'identical text+SGR pane for 0.4s; cap 15s; animation/timers may prevent settling',
                   'display':os.environ.get('DISPLAY'), 'font':'DejaVu Sans Mono 10pt'})

    def emit(self, event):
        self.log.write(json.dumps({'t':time.monotonic()-self.origin, **event})+'\n')
        self.log.flush()

    def tm(self, *args):
        return run('tmux', '-L', self.socket, *args, stderr=sp.DEVNULL)

    def pane(self, ansi=False):
        return self.tm('capture-pane', '-p', *(['-e'] if ansi else []), '-t', 'review:0.0')

    def wait(self, predicate, timeout=90):
        deadline = time.monotonic()+timeout
        while time.monotonic() < deadline:
            text = self.pane()
            if predicate(text):
                return text
            time.sleep(.05)
        self.shot('unreached', None, time.monotonic())
        raise RuntimeError('Expected screen not reached; current screen preserved in unreached.txt')

    def launch(self, resume=False):
        env = {'PATH':'/usr/local/bin:/usr/bin:/bin', 'HOME':str(self.state/'home'),
               'XDG_CONFIG_HOME':str(self.state/'home/config'), 'XDG_DATA_HOME':str(self.state/'home/data'),
               'TERM':'xterm-256color', 'COLORTERM':'truecolor', 'LANG':'C.UTF-8',
               'SQUAD_THEME':self.args.theme, **self.provider.exports}
        if self.args.theme == 'mono':
            env['NO_COLOR'] = '1'
        command = ['env','-i', *[f'{k}={v}' for k,v in env.items()], str(self.args.binary),
                   '--env-file','/dev/null','--data-dir',str(self.state/'data'), '--theme',self.args.theme]
        if resume:
            command.append('-r')
        wrapper = self.state/'launch.sh'
        wrapper.write_text('#!/bin/sh\nstty -echo\nexec '+shlex.join(command)+'\n')
        wrapper.chmod(0o700)
        if not resume:
            width, height = self.args.size.split('x')
            self.tm('new-session','-d','-s','review','-x',width,'-y',height,'-c',self.state/'results','sleep infinity')
            self.tm('set-option','-g','status','off')
            self.tm('set-option','-g','remain-on-exit','on')
            title = f'Squad-review-kit-{os.getpid()}'
            self.xterm = sp.Popen(['xterm','-T',title,'-geometry',self.args.size+'+0+0',
                                  '-fa','DejaVu Sans Mono','-fs','10','-bg','#10141c','-fg','#e5e9f0',
                                  '-xrm','XTerm*allowTitleOps:false','-xrm','XTerm*cursorBlink:false',
                                  '-e','tmux','-L',self.socket,'attach','-t','review'], stdout=sp.DEVNULL, stderr=sp.DEVNULL)
            deadline = time.monotonic()+10
            while time.monotonic() < deadline:
                result = sp.run(['xdotool','search','--onlyvisible','--name','^'+title+'$'], capture_output=True,text=True)
                if result.returncode == 0:
                    self.window = result.stdout.splitlines()[0]
                    break
                time.sleep(.05)
            else:
                raise RuntimeError('Owned xterm not visible: check DISPLAY and X11 permissions')
            ready = self.out/'recorder-ready'
            self.tm('pipe-pane','-O','-t','review', shlex.join([sys.executable,str(HERE/'record.py'),str(self.out/'session.cast'),str(self.origin),width,height,str(ready)]))
            deadline = time.monotonic()+5
            while not ready.exists():
                if time.monotonic() > deadline:
                    raise RuntimeError('Cast recorder failed to start')
                time.sleep(.02)
        self.tm('respawn-pane','-k','-t','review','-c',str(self.state/'results'),str(wrapper))
        assert self.tm('display-message','-p','-t','review','#{pane_width}x#{pane_height}').strip() == self.args.size
        self.shot('resume' if resume else 'start', '<resume>' if resume else None, time.monotonic())

    def shot(self, label, key, sent):
        previous, last_change = None, time.monotonic()
        deadline = sent+15
        settled = False
        while time.monotonic() < deadline:
            current = self.pane(True)
            if current != previous:
                previous, last_change = current, time.monotonic()
            if time.monotonic()-last_change >= .4:
                settled = True
                break
            time.sleep(.025)
        text = self.pane()
        self.n += 1
        stem = f'{self.n:03d}-{label}'
        (self.out/(stem+'.txt')).write_text(text)
        (self.out/(stem+'.ansi')).write_text(self.pane(True))
        # Same native drawable method as scripts/onramp-evidence.py.
        run('import','-window',self.window,self.out/(stem+'.png'))
        self.emit({'type':'step','key':key,'label':label,'sent_t':sent-self.origin,
                   'settled':settled,'key_to_settled_seconds':last_change-sent+.4 if settled else None,
                   'observed_seconds':time.monotonic()-sent,'frame':stem,'capture_t':time.monotonic()-self.origin})
        return text

    def send(self, key=None, text=None, label='key'):
        sent = time.monotonic()
        value = {'paste':text} if text is not None else key
        self.emit({'type':'input','key':value,'sent_t':sent-self.origin})
        if text is not None:
            self.tm('send-keys','-t','review','-l',text)
        else:
            self.tm('send-keys','-t','review',key)
        return self.shot(label,value,sent)

    def command(self, text):
        self.send(text=text,label='command')
        self.send('Enter',label='submit')

    def result(self):
        self.wait(lambda t: decision_ready(t) or 'Request cannot start' in t, 120)
        self.shot('decision',None,time.monotonic())

    def tournament(self):
        self.command('@all $tournament Design a synthetic bounded offline queue')
        # Admission may require choosing participants or confirmation.
        deadline = time.monotonic()+120
        while time.monotonic() < deadline:
            text = self.pane()
            if decision_ready(text) or 'Request cannot start' in text:
                self.shot('result',None,time.monotonic())
                return
            lower = text.lower()
            if 'choose participants' in lower or 'who takes part' in lower:
                self.command('@all')
            elif 'continue to admission' in lower or 'confirm plan' in lower:
                self.send('y',label='confirm')
            time.sleep(.1)
        raise RuntimeError('Tournament did not reach result menu')

    def verify_large_result(self):
        expected = int(self.args.scenario.removeprefix('large-').removesuffix('k'))*1024
        databases = list((self.state/'data/sessions').glob('*/squad.db'))
        assert len(databases)==1, databases
        with sqlite3.connect(f'file:{databases[0]}?mode=ro', uri=True) as db:
            entries = [json.loads(row[0])['outcome'] for row in db.execute("SELECT payload FROM events WHERE kind='tournament.entry'")]
        assert entries and all(row['status']=='completed' and not row['content'].startswith('Did not answer:') for row in entries), 'Large entries were forfeited or missing'
        plans = [len(row['content'].encode()) for row in entries]
        saved = list((self.state/'results').glob('*.md'))
        assert len(saved)==1, saved
        actual = saved[0].stat().st_size
        assert actual >= expected, f'Saved result is only {actual} bytes; expected at least {expected}'
        proof = {'saved_file':saved[0].name,'saved_bytes':actual,'minimum_saved_bytes':expected,
                 'accepted_entry_bytes':plans,'production_entry_limit_bytes':32768,'forfeits':0}
        (self.out/'large-result-proof.json').write_text(json.dumps(proof,indent=2)+'\n')
        self.emit({'type':'large-result-proof', **proof})

    def follow(self, key, label):
        self.send(key,label=label)
        deadline = time.monotonic()+120
        while time.monotonic() < deadline:
            text = self.pane()
            low = text.lower()
            if 'continue to admission' in low or 'confirm plan' in low:
                self.send('y',label='confirm')
            elif decision_ready(text):
                self.shot(label+'-result',None,time.monotonic())
                return
            elif 'cannot start' in low:
                self.shot(label+'-refusal',None,time.monotonic())
                raise RuntimeError('Follow-up refused; decision captured')
            time.sleep(.1)
        raise RuntimeError('Follow-up did not reach another result menu')

    def scenario(self):
        self.launch()
        self.wait(lambda t: 'What are you here to do?' in t or decision_ready(t))
        if 'What are you here to do?' in self.pane():
            self.send('c',label='chat-door')
        scenario = self.args.scenario
        if scenario in ('happy','large-32k','large-64k','large-74k','context-refused','save-failed'):
            if scenario == 'save-failed':
                # Exports use this fixture's working directory; deny writes only
                # here and restore permissions during cleanup.
                (self.state/'results').chmod(0o500)
            self.tournament()
            if scenario.startswith('large-'):
                self.verify_large_result()
                for key,label in [('b','blow-it-up'),('p','patch-the-holes'),('n','negative-nancy'),('w','write-prd')]:
                    self.follow(key,label)
            elif scenario == 'context-refused' and 'Now what?' in self.pane():
                self.follow('b','context-refused')
        else:
            self.provider.mode = {'auth-401':'401','rate-429':'429','timeout-504':'504',
                                  'disconnect-resume':'dropped','cancelled-contest':'cancelled'}[scenario]
            self.command('@all $tournament Design a synthetic bounded offline queue')
            if scenario == 'cancelled-contest':
                self.wait(lambda t: 'Working' in t or 'working' in t or 'this attempt' in t or '/stop cancels' in t)
                self.command('/stop')
            self.result()
            if scenario == 'disconnect-resume':
                # Crash only our own app. Keep tmux pipe and cast on the same clock.
                pid = int(self.tm('display-message','-p','-t','review','#{pane_pid}').strip())
                os.kill(pid,signal.SIGKILL)
                self.provider.mode = 'happy'
                self.emit({'type':'fault','action':'app killed after dropped provider connection; resume same data'})
                self.launch(resume=True)
                self.wait(decision_ready)
        if scenario == 'auth-401':
            # Read the disabled Retry detail, then restore the recommended repair
            # before the final decision capture. No retry is dispatched.
            self.send('Up', label='retry-unavailable')
            detail = self.pane()
            assert 'Unavailable:' in detail and 'key' in detail.lower(), detail
            assert any(line.lstrip().startswith('>') and '[r]' in line for line in detail.splitlines()), detail
            self.send('Down', label='key-repair-restored')
            assert any(line.lstrip().startswith('>') and 'Check the OpenRouter key' in line for line in self.pane().splitlines())
        self.shot('final',None,time.monotonic())

    def close(self):
        if hasattr(self,'provider'):
            (self.out/'requests.json').write_text(json.dumps(self.provider.requests,indent=2)+'\n')
        with contextlib.suppress(sp.CalledProcessError):
            self.tm('kill-server')
        if self.xterm:
            self.xterm.terminate()
            self.xterm.wait(timeout=10)
        self.provider.close()
        (self.state/'results').chmod(0o700)
        self.log.close()
        clock = self.out/'session.clock.json'
        deadline = time.monotonic()+5
        while (self.out/'recorder-ready').exists() and not clock.exists():
            if time.monotonic() > deadline:
                raise RuntimeError('Recorder did not acknowledge native pipe EOF')
            time.sleep(.02)



def main():
    pin = json.loads((HERE/'pin.json').read_text())
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scenario',nargs='?',choices=SCENARIOS)
    parser.add_argument('--list',action='store_true')
    parser.add_argument('--size',choices=('80x24','140x42'),default='80x24')
    parser.add_argument('--theme',default='dark')
    parser.add_argument('--attach',action='store_true',help='attach to the final screen; Ctrl+B then D ends review')
    parser.add_argument('--binary',type=Path,default=os.environ.get('REVIEW_KIT_BINARY',pin['binary']))
    parser.add_argument('--provider',type=Path,default=os.environ.get('REVIEW_KIT_PROVIDER',pin['provider']))
    parser.add_argument('--output',type=Path)
    parser.add_argument('--source-commit',help='Source commit of an explicitly supplied candidate binary')
    args = parser.parse_args()
    if args.list:
        print('\n'.join(SCENARIOS))
        return
    if not args.scenario:
        parser.error('choose a scenario; --list lists all, --help shows options')
    if Path('/proc/self/ns/net').readlink() == Path(os.environ.get('REVIEW_KIT_HOST_NETNS', str(Path('/proc/self/ns/net').readlink()))):
        parser.error('Use drive.sh: private network namespace is required')
    for binary in (args.binary,args.provider):
        if not binary.is_file():
            parser.error(f'Missing pinned binary {binary}; restore the pin listed in README, or pass --binary/--provider; --help exits')
    args.binary, args.provider = args.binary.resolve(), args.provider.resolve()
    args.output = args.output or Path('/data/review-kit/runs')/(args.scenario+'-'+time.strftime('%Y%m%d-%H%M%S'))
    def interrupted(signum, frame):
        raise KeyboardInterrupt
    signal.signal(signal.SIGTERM, interrupted)
    signal.signal(signal.SIGINT, interrupted)
    capture = None
    failed = False
    try:
        capture = Capture(args)
        capture.scenario()
    except (RuntimeError,sp.CalledProcessError) as error:
        failed = True
        if capture:
            capture.emit({'type':'unreached','reason':str(error)})
            capture.shot('final',None,time.monotonic())
        print(str(error),file=sys.stderr)
    finally:
        if capture:
            if args.attach:
                print('Review controls: use displayed app choices; Ctrl+B then D finishes the recording. Ctrl+C exits the app.')
                sp.run(['tmux','-L',capture.socket,'attach','-t','review'],check=False)
                capture.shot('attach-final',None,time.monotonic())
            capture.close()
    print(f'Captures: {args.output}\nNext: open final PNG/text and events.jsonl; replay session.cast with asciinema play; rerun with --attach, or stop.')
    if failed:
        sys.exit(1)


if __name__ == '__main__':
    main()
