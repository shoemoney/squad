#!/usr/bin/env python3
"""Capture the candidate's offline doctor in an owned native xterm."""
import argparse
import os
from pathlib import Path
import shlex
import subprocess as sp
import tempfile
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', required=True, type=Path)
    args = parser.parse_args()
    output = Path(__file__).resolve().parents[1] / 'doctor'
    output.mkdir(exist_ok=True)
    socket = f'rc-doctor-{os.getpid()}'
    title = f'Squad-RC-doctor-{os.getpid()}'
    screen_env = {'PATH': '/usr/local/bin:/usr/bin:/bin', 'DISPLAY': ':1', 'LANG': 'C.UTF-8'}
    def tm(*values):
        return sp.check_output(['tmux', '-L', socket, *values], env=screen_env, text=True)
    xterm = None
    with tempfile.TemporaryDirectory(prefix='squad-rc-doctor-') as temporary:
        root = Path(temporary)
        for folder in ('home', 'data', 'config'):
            (root / folder).mkdir(mode=0o700)
        app_env = {'PATH': screen_env['PATH'], 'HOME': str(root/'home'),
                   'XDG_CONFIG_HOME': str(root/'config'), 'TERM': 'xterm-256color',
                   'OPENROUTER_API_KEY': 'offline-placeholder'}
        prefix = ['env', '-i', *[f'{key}={value}' for key, value in app_env.items()], str(args.binary.resolve())]
        script = root/'capture.sh'
        script.write_text('#!/bin/sh\nstty -echo\nprintf "$ squad --version\\n"\n'
                          +shlex.join(prefix+['--version'])+'\n'
                          +'printf "\\n$ squad doctor (offline; synthetic credential placeholder)\\n"\n'
                          +shlex.join(prefix+['--env-file', '/dev/null', '--data-dir', str(root/'data'), 'doctor'])
                          +' | sed -n -E "/^(Configuration:|Credential presence:|Data directory[^:]*:|Overall:|Next:)/p"\n'
                          +'exec sleep infinity\n')
        script.chmod(0o700)
        try:
            tm('new-session', '-d', '-s', 'doctor', '-x', '110', '-y', '26', str(script))
            tm('set-option', '-g', 'status', 'off')
            xterm = sp.Popen(['xterm', '-T', title, '-geometry', '110x26+0+0', '-fa', 'DejaVu Sans Mono',
                               '-fs', '10', '-bg', '#10141c', '-fg', '#e5e9f0',
                               '-e', 'tmux', '-L', socket, 'attach', '-t', 'doctor'], env=screen_env,
                              stdout=sp.DEVNULL, stderr=sp.DEVNULL)
            deadline = time.monotonic()+20
            while time.monotonic() < deadline:
                text = tm('capture-pane', '-p', '-t', 'doctor')
                windows = sp.run(['xdotool', 'search', '--onlyvisible', '--name', '^'+title+'$'],
                                 env=screen_env, capture_output=True, text=True)
                if 'squad 0.8.0' in text and 'Overall: PASS' in text and windows.returncode == 0:
                    time.sleep(.5)
                    window = windows.stdout.splitlines()[0]
                    sp.run(['import', '-window', window, str(output/'doctor-pass.png')], env=screen_env, check=True)
                    (output/'doctor-pass.txt').write_text(tm('capture-pane', '-p', '-t', 'doctor'))
                    (output/'doctor-pass.ansi').write_text(tm('capture-pane', '-p', '-e', '-t', 'doctor'))
                    break
                time.sleep(.05)
            else:
                raise RuntimeError('Offline doctor did not reach version 0.8.0 and Overall PASS: '+text)
        finally:
            sp.run(['tmux', '-L', socket, 'kill-server'], env=screen_env, capture_output=True, check=False)
            if xterm is not None:
                xterm.terminate()
                xterm.wait(timeout=10)
    print(output/'doctor-pass.png')


if __name__ == '__main__':
    main()
