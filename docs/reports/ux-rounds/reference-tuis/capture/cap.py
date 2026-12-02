#!/usr/bin/env python3
"""Reference TUI captures. Same pipeline as scripts/onramp-evidence.py: a private tmux server attached
inside an xterm (DejaVu Sans Mono 10, bg #10141c, fg #e5e9f0) on DISPLAY=:1, window grabbed with import -window."""
import os, sys, time, shutil, subprocess as sp
from pathlib import Path
HERE = Path(__file__).resolve().parent
OUT = HERE.parent
WORK = Path(os.environ.get('REF_WORK', '/var/tmp/ref-tuis-work')); WORK.mkdir(parents=True, exist_ok=True)
ENV = {'PATH': str(Path.home()/'.local/bin')+':/usr/local/bin:/usr/bin:/bin', 'DISPLAY': ':1', 'LANG': 'C.UTF-8'}
run = lambda *a, **k: sp.run(list(map(str, a)), env=ENV, text=True, capture_output=True, **k)

def make_repo(d, clean=False):
    shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
    ge = {**ENV, 'GIT_AUTHOR_NAME':'Ada Dev','GIT_AUTHOR_EMAIL':'ada@example.com','GIT_COMMITTER_NAME':'Ada Dev','GIT_COMMITTER_EMAIL':'ada@example.com','GIT_CONFIG_GLOBAL':'/dev/null'}
    g = lambda *a: sp.run(['git', *a], cwd=d, check=True, capture_output=True, env=ge)
    g('init','-q','-b','main'); (d/'src').mkdir()
    (d/'README.md').write_text('# demo\n\nA small demo project.\n')
    (d/'src/main.rs').write_text('fn main() {\n    println!("hello");\n}\n')
    g('add','.'); g('commit','-qm','feat: initial commit')
    (d/'src/lib.rs').write_text('pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n')
    g('add','.'); g('commit','-qm','feat: add the add function')
    g('checkout','-q','-b','feature/greeting')
    (d/'src/main.rs').write_text('fn main() {\n    println!("hello, world");\n}\n'); g('commit','-qam','fix: greet the whole world')
    g('checkout','-q','main')
    (d/'README.md').write_text('# demo\n\nA small demo project.\n\n## Usage\n\nRun `cargo run`.\n')
    g('commit','-qam','docs: add usage section')
    if clean: return
    (d/'src/main.rs').write_text('fn main() {\n    let name = "squad";\n    println!("hello, {name}");\n}\n')
    (d/'src/lib.rs').write_text('pub fn add(a: i32, b: i32) -> i32 {\n    a.wrapping_add(b)\n}\n')
    (d/'notes.txt').write_text('todo: write tests\n')
    g('add','src/lib.rs')

class Cap:
    def __init__(self, app, size, home):
        self.app, self.size = app, size
        self.sock = f'ref-{app}-{os.getpid()}'
        self.out = OUT/app; self.out.mkdir(parents=True, exist_ok=True)
        self.home = home
    def tm(self, *a): return run('tmux','-L',self.sock,*a).stdout
    def start(self, cmd, cwd, extra_env=None):
        w, h = self.size.split('x')
        env = {'PATH': ENV['PATH'], 'HOME': str(self.home), 'XDG_CONFIG_HOME': str(self.home/'.config'),
               'XDG_DATA_HOME': str(self.home/'.local/share'), 'XDG_STATE_HOME': str(self.home/'.local/state'),
               'TERM': 'xterm-256color', 'COLORTERM': 'truecolor', 'LANG': 'C.UTF-8',
               'GIT_CONFIG_GLOBAL': str(self.home/'.gitconfig'), **(extra_env or {})}
        envs = ' '.join(f'{k}={sp.list2cmdline([v])}' for k,v in env.items())
        wrapper = self.home/'launch.sh'
        wrapper.write_text(f'#!/bin/sh\ncd {cwd}\nenv -i {envs} {cmd}\ncode=$?\nprintf "\\n[PROCESS EXIT %s]\\n" "$code"\nexec /bin/sleep infinity\n')
        wrapper.chmod(0o755)
        self.tm('new-session','-d','-s','ref','-x',w,'-y',h,str(wrapper))
        self.tm('set-option','-s','escape-time','0')
        for o in (('exit-empty','off'),('status','off'),('destroy-unattached','off')): self.tm('set-option','-g',*o)
        title = f'ref-{self.app}-{os.getpid()}'
        self.xt = sp.Popen(['xterm','-T',title,'-geometry',self.size+'+0+0','-fa','DejaVu Sans Mono','-fs','10',
            '-xrm','XTerm*allowTitleOps:false','-xrm','XTerm*cursorBlink:false','-bg','#10141c','-fg','#e5e9f0',
            '-e','tmux','-L',self.sock,'attach','-t','ref'], env=ENV, stdout=sp.DEVNULL, stderr=sp.DEVNULL)
        for _ in range(200):
            r = run('xdotool','search','--onlyvisible','--name','^'+title+'$')
            if r.returncode == 0: self.win = r.stdout.split()[0]; break
            time.sleep(.05)
        assert self.tm('display-message','-p','-t','ref','#{pane_width}x#{pane_height}').strip() == self.size
        time.sleep(1.5)
    def keys(self, *ks, wait=.8):
        for k in ks:
            if k.startswith('lit:'): self.tm('send-keys','-t','ref','-l',k[4:])
            else: self.tm('send-keys','-t','ref',k)
            time.sleep(.15)
        time.sleep(wait)
    def text(self): return self.tm('capture-pane','-p','-t','ref')
    def shot(self, state, settle=1.0):
        prev = None
        for _ in range(30):
            t = self.text()
            if t == prev and t.strip(): break
            prev = t; time.sleep(.4)
        time.sleep(settle)
        png = self.out/f'{self.size}-{state}.png'
        run('import','-display',':1','-window',self.win,png)
        (self.out/f'{self.size}-{state}.txt').write_text(self.text())
        print('shot', png.name, flush=True)
    def stop(self):
        self.xt.terminate()
        try: self.xt.wait(5)
        except Exception: self.xt.kill()
        self.tm('kill-server')
        time.sleep(.5)

def newhome(app, size):
    h = WORK/f'home-{app}-{size}'; shutil.rmtree(h, ignore_errors=True); h.mkdir(parents=True)
    (h/'.gitconfig').write_text('[user]\n\tname = Ada Dev\n\temail = ada@example.com\n')
    return h
