#!/usr/bin/env python3
"""Prove a CI scratch directory has no remaining process owners (Linux)."""
import json
import os
from pathlib import Path
import stat
import sys


class Unconfirmed(RuntimeError):
    pass


class LiveOwner(Unconfirmed):
    """Positive live ownership; safe to skip, never safe to reclaim."""


def prove_dead(scratch, proc=Path('/proc')):
    original = str(scratch.absolute())
    if scratch.is_symlink():
        raise Unconfirmed('Scratch directory is a symlink')
    scratch = scratch.resolve(strict=True)
    prefix = str(scratch)
    # A separately mounted tmpfs has its own device, including through aliases.
    # Non-mount directories (also used by fake-mount tests) need path checks only.
    device = scratch.stat().st_dev if os.path.ismount(scratch) else None

    def references(path):
        target = os.readlink(path).removesuffix(' (deleted)')
        return (target == prefix or target.startswith(prefix + '/')
                or (device is not None and path.stat().st_dev == device))

    owner = Path(prefix + '.supervisor.json')
    recorded = set()
    try:
        descriptor = os.open(owner, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
        with os.fdopen(descriptor) as stream:
            if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
                raise ValueError('Supervisor record is not a regular file')
            record = json.load(stream)
        if not isinstance(record, dict) or 'supervisor_pid' not in record:
            raise ValueError('Missing supervisor identity')
        ids = [record['supervisor_pid']]
        if 'command_pid' in record:
            ids.append(record['command_pid'])
        if not isinstance(record.get('remaining_pids', []), list):
            raise ValueError('Invalid remaining process list')
        ids.extend(record.get('remaining_pids', []))
        if any(type(pid) is not int or pid <= 0 for pid in ids):
            raise ValueError('Invalid process identity')
        recorded.update(ids)
    except FileNotFoundError:
        pass
    except (OSError, ValueError, TypeError) as error:
        raise Unconfirmed('Supervisor record cannot be verified') from error

    # Do not trust .reaped, missing records, or just the original process group:
    # PTY descendants can detach, change cwd, and retain only the job marker.
    observed = set()
    pending = {p.name: p for p in proc.iterdir() if p.name.isdecimal()}
    for generation in range(3):
        for process in pending.values():
            if not process.name.isdecimal():
                continue
            pid = int(process.name)
            try:
                fields = (process / 'stat').read_text().rsplit(')', 1)[1].split()
                status = fields[0]
                kernel_thread = int(fields[6]) & 0x200000  # PF_KTHREAD: no userspace fs context.
                # Zombies have no cwd/root/fds/environment and cannot acquire more.
                if status in ('Z', 'X'):
                    continue
                if pid in recorded:
                    raise LiveOwner(f'Supervisor record names live process {pid}')
                for name in ('cwd', 'root'):
                    try:
                        if references(process / name):
                            raise LiveOwner(f'Process {pid} retains scratch {name}')
                    except FileNotFoundError:
                        if not kernel_thread:
                            raise
                try:
                    environment = (process / 'environ').read_bytes().split(b'\0')
                except (FileNotFoundError, ProcessLookupError):
                    if not kernel_thread:
                        raise
                    environment = []  # Kernel threads have no userspace environment.
                markers = {os.fsencode(key + '=' + path)
                           for key in ('SQUAD_CI_SCRATCH_JOB', 'TMPDIR')
                           for path in (prefix, original)}
                if any(entry in markers for entry in environment):
                    raise LiveOwner(f'Process {pid} retains the scratch job marker')
                for descriptor in (process / 'fd').iterdir():
                    try:
                        if references(descriptor):
                            raise LiveOwner(f'Process {pid} retains an open scratch file')
                    except FileNotFoundError:
                        # An fd can close during the scan; other fds still need checking.
                        continue
            except (FileNotFoundError, ProcessLookupError):
                # Only disappearance of the process itself proves an exit. Missing
                # cwd/fd/environment for a still-live process is not permission to detach.
                try:
                    current = (process / 'stat').read_text().rsplit(')', 1)[1].split()[0]
                except (FileNotFoundError, ProcessLookupError):
                    continue
                if current not in ('Z', 'X'):
                    raise Unconfirmed(f'Process {pid} changed during ownership inspection')
            except (PermissionError, IndexError, ValueError) as error:
                raise Unconfirmed(f'Cannot inspect process {pid}') from error
        observed.update(pending)
        pending = {p.name: p for p in proc.iterdir()
                   if p.name.isdecimal() and p.name not in observed}
        if not pending:
            break
    else:
        raise Unconfirmed('Process births prevented a complete ownership inspection')
    print(f'Proved scratch dead: no live cwd/root/open-file/job-marker owners: {scratch}')


if __name__ == '__main__':
    try:
        prove_dead(Path(sys.argv[1]))
    except LiveOwner as error:
        print(f'Scratch has a live owner: {error}', file=sys.stderr)
        sys.exit(3)
    except (OSError, Unconfirmed) as error:
        print(f'Scratch ownership proof failed: {error}', file=sys.stderr)
        sys.exit(1)
