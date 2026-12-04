#!/usr/bin/env python3
"""Keyless Linux smoke proof (Python stdlib only; no model or catalog calls).

Usage: python3 linux-keyless-proof.py --binary /absolute/squad --output NEW_DIR
Run on the target host, optionally through SSH. Artifacts and isolated app state
remain in NEW_DIR for the caller to collect and remove. PTY checks establish the
terminal byte protocol, not how a particular physical emulator renders glyphs.
"""
import argparse
import errno
import fcntl
import json
import os
from pathlib import Path
import platform
import pty
import re
import select
import signal
import struct
import subprocess
import termios
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--docker-container', help='Existing task-owned container; never creates or starts one')
    parser.add_argument('--container-binary', help='Same artifact path inside that container')
    parser.add_argument('--host-mount', type=Path,
                        help='Host folder mounted at --container-mount (required for Docker)')
    parser.add_argument('--container-mount', type=Path, default=Path('/proof'))
    args = parser.parse_args()
    if bool(args.docker_container) != bool(args.container_binary):
        parser.error('--docker-container and --container-binary must be supplied together')
    if args.docker_container and args.host_mount is None:
        parser.error('--docker-container requires --host-mount')
    binary = args.binary.resolve(strict=True)
    root = args.output.resolve()
    root.mkdir(parents=True, exist_ok=False)
    runtime_root = root
    if args.docker_container:
        runtime_root = args.container_mount / root.relative_to(args.host_mount.resolve())
    home = root / 'home'
    runtime_home = runtime_root / 'home'
    home.mkdir(mode=0o700)
    env = {'PATH': '/usr/local/bin:/usr/bin:/bin', 'HOME': str(runtime_home),
           'XDG_CONFIG_HOME': str(runtime_home / 'config'),
           'XDG_DATA_HOME': str(runtime_home / 'data'),
           'XDG_CACHE_HOME': str(runtime_home / 'cache'),
           'TERM': 'xterm-256color', 'LANG': 'C.UTF-8',
           'SQUAD_PING': 'off', 'SQUAD_CATALOG': 'off', 'SQUAD_FX': 'off'}
    runtime_binary = args.container_binary or str(binary)
    def wrap(argv, terminal=False):
        if not args.docker_container:
            return argv
        return ['sudo', '-n', 'docker', 'exec', '-it' if terminal else '-i',
                '--user', '%d:%d' % (os.getuid(), os.getgid()),
                '--workdir', str(runtime_root), args.docker_container,
                'env', '-i', *['%s=%s' % item for item in env.items()], *argv]

    base = [runtime_binary, '--env-file', '/dev/null', '--data-dir', str(runtime_root / 'data'),
            '--no-ping', '--no-catalog-update']
    result = {'schemaVersion': 1, 'binary': str(binary),
              'machine': platform.uname()._asdict(), 'bytes': binary.stat().st_size,
              'container': args.docker_container, 'checks': [], 'terminal': {'columns': 80, 'rows': 24,
              'emulator_rendering': 'unproven: inspect captured PTY bytes in a real terminal'}}

    def save():
        (root / 'checks.json').write_text(json.dumps(result, indent=2) + '\n')

    def command(name, argv, codes=(0,)):
        start = time.monotonic()
        try:
            proc = subprocess.run(argv, cwd=root, env=env, capture_output=True, timeout=20)
            (root / (name + '.stdout')).write_bytes(proc.stdout)
            (root / (name + '.stderr')).write_bytes(proc.stderr)
            row = {'name': name, 'exit': proc.returncode, 'pass': proc.returncode in codes,
                   'seconds': round(time.monotonic() - start, 6)}
        except (OSError, subprocess.TimeoutExpired) as error:
            row = {'name': name, 'pass': False, 'error': str(error)}
        result['checks'].append(row)
        save()

    for tool in ('file', 'ldd'):
        command(tool, [tool, str(binary)], codes=(0, 1) if tool == 'ldd' else (0,))
    command('version', wrap([runtime_binary, '--version']))
    command('help', wrap([runtime_binary, '--help']))
    command('modes', wrap(base + ['modes']))
    command('doctor', wrap(base + ['doctor', '--setup-status']), codes=(1,))
    if args.docker_container:
        command('container-system', wrap(['/bin/cat', '/etc/os-release']))
        command('container-ldd', wrap(['ldd', runtime_binary]), codes=(0, 1))
    result['terminal'].update(run_pty(wrap(base, terminal=True), env, root, args.docker_container))
    terminal = result['terminal']
    result['checks'].append({'name': 'keyless-first-launch-setup-and-quit',
                            'pass': terminal.get('setup_seen', False)
                            and terminal.get('quit_menu_seen', False)
                            and terminal.get('exit') == 0
                            and terminal.get('terminal_restored', False)})
    result['pass'] = all(row['pass'] for row in result['checks'])
    result['next'] = 'Recommended: inspect checks.json and setup.ansi; collect evidence, then remove this owned output folder.'
    save()
    print(json.dumps(result, indent=2))
    return 0 if result['pass'] else 1


def run_pty(command, env, root, container=None):
    start = time.monotonic()
    master, slave = pty.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack('HHHH', 24, 80, 0, 0))
    before = termios.tcgetattr(slave)

    def session():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    proc = subprocess.Popen(command, stdin=slave, stdout=slave, stderr=slave,
                            env=env, cwd=root, preexec_fn=session)
    raw = bytearray()
    row = {'setup_seen': False, 'quit_menu_seen': False, 'mouse_report_sent': False}
    stage = 0
    stage_start = start
    queries = bytearray()

    def sample_idle():
        if "startup_seconds" in row:
            return
        row["startup_seconds"] = round(time.monotonic() - start, 6)
        try:
            pid = proc.pid
            if container:
                top = subprocess.check_output(
                    ['sudo', '-n', 'docker', 'top', container, '-eo', 'pid,comm'],
                    text=True, timeout=5)
                (root / 'container-processes.txt').write_text(top)
                matches = [int(line.split()[0]) for line in top.splitlines()[1:]
                           if line.split()[-1].startswith('squad')]
                if len(matches) != 1:
                    raise OSError('Expected exactly one Squad process in owned container')
                pid = matches[0]
            row['rss_process_pid'] = pid
            row['rss_process_source'] = 'docker top host PID' if container else 'direct child PID'
            status = Path('/proc/%d/status' % pid).read_text()
            row['idle_rss_kib'] = int(re.search(r'^VmRSS:\s+(\d+)', status, re.M)[1])
        except (OSError, TypeError, subprocess.SubprocessError) as error:
            row['idle_rss_kib'] = None
            row['rss_error'] = str(error)
    try:
        while time.monotonic() - start < 20:
            if select.select([master], [], [], 0.05)[0]:
                try:
                    chunk = os.read(master, 65536)
                except OSError as error:
                    if error.errno == errno.EIO:
                        break
                    raise
                if not chunk:
                    break
                raw.extend(chunk)
                queries.extend(chunk)
                # Match the repo PTY tests' DA1 response. No background reply is
                # needed: absent answers are a supported ordinary-drawing path.
                if b'\x1b[c' in queries:
                    os.write(master, b'\x1b[?62;c')
                    queries.clear()
                if len(queries) > 128:
                    del queries[:-16]
            text = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', raw.decode('utf-8', 'replace'))
            if (stage == 0 and 'Choose where to keep setup' in text
                    and not row.get('destination_chooser_seen')):
                row['destination_chooser_seen'] = True
                (root / 'initial-ready.ansi').write_bytes(raw)
                sample_idle()
                # /dev/null intentionally cannot hold credentials. Choose the
                # offered session-only path without writing any settings file.
                os.write(master, b's')
            elif stage == 0 and 'Creating a key is free' in text:
                row.update(setup_seen=True, setup_seconds=round(time.monotonic() - start, 6))
                (root / 'key-ready.ansi').write_bytes(raw)
                sample_idle()
                # SGR mouse move (no button pressed); should leave setup intact.
                os.write(master, b'\x1b[<35;40;12M')
                row['mouse_report_sent'] = True
                stage, stage_start = 1, time.monotonic()
            elif stage == 1 and time.monotonic() - stage_start > 0.2:
                row['alive_after_mouse_report'] = proc.poll() is None
                os.write(master, b'\x1b')
                stage = 2
            elif stage == 2 and 'Continue setup' in text and 'Quit setup' in text:
                row['quit_menu_seen'] = True
                os.write(master, b'q')
                stage = 3
            if proc.poll() is not None:
                # Drain the final terminal-restoration bytes before finishing.
                while select.select([master], [], [], 0.1)[0]:
                    try:
                        chunk = os.read(master, 65536)
                    except OSError:
                        break
                    if not chunk:
                        break
                    raw.extend(chunk)
                break
        if proc.poll() is None:
            row['error'] = '20-second setup/quit deadline exceeded'
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                proc.wait(timeout=2)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
        row['exit'] = proc.wait(timeout=2)
        after = termios.tcgetattr(slave)
        row['cooked_mode_restored'] = bool(after[3] & termios.ICANON) == bool(before[3] & termios.ICANON)
    finally:
        if proc.poll() is None:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()
        os.close(master)
        os.close(slave)
        (root / 'setup.ansi').write_bytes(raw)
    text = raw.decode('utf-8', 'replace')
    row.update(colour_sgr_seen=bool(re.search(rb'\x1b\[(?:[0-9;]*;)?(?:3[0-7]|38;[25];)[0-9;]*m', raw)),
               box_drawing_seen=any('\u2500' <= char <= '\u257f' for char in text),
               alternate_screen_entered=b'\x1b[?1049h' in raw,
               alternate_screen_left=b'\x1b[?1049l' in raw,
               mouse_enabled=b'\x1b[?1006h' in raw,
               mouse_disabled=b'\x1b[?1006l' in raw,
               no_changes_saved='No setup changes were saved.' in text,
               seconds=round(time.monotonic() - start, 6))
    row['terminal_restored'] = (row['cooked_mode_restored'] and row['alternate_screen_left']
                                and (not row['mouse_enabled'] or row['mouse_disabled']))
    return row


if __name__ == '__main__':
    raise SystemExit(main())
