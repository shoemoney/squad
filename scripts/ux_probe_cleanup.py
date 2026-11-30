"""Reap only this probe's executable and disposable data root after tmux exits."""
import os
import pathlib
import signal


def reap(binary, root):
    binary = str(pathlib.Path(binary).resolve())
    root = pathlib.Path(root).resolve()
    for process in pathlib.Path('/proc').glob('[0-9]*'):
        try:
            if os.readlink(process / 'exe').removesuffix(' (deleted)') != binary:
                continue
            args = (process / 'cmdline').read_bytes().decode().split('\0')
            if '--data-dir' not in args:
                continue
            data = pathlib.Path(args[args.index('--data-dir') + 1]).resolve()
            if not data.is_relative_to(root):
                continue
            os.kill(int(process.name), signal.SIGKILL)
            print(f'reaped_probe_pid={process.name}', flush=True)
        except (OSError, ValueError, UnicodeError):
            continue
