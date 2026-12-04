#!/usr/bin/env bash
# Fake scratch mounts; a private privileged namespace isolates the /proc proof.
set -euo pipefail
# The production proof correctly refuses an unstable process census. Tests must
# not depend on unrelated builds forking on a shared runner. A private PID/proc
# namespace contains only these fixtures; no host mount or process is changed.
if [[ ${SQUAD_SCRATCH_TEST_NAMESPACE:-} != 1 ]]; then
    exec sudo -n unshare --pid --fork --mount --mount-proc --propagation private \
        env SQUAD_SCRATCH_TEST_NAMESPACE=1 bash "$0"
fi
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
helper="$root/scripts/ci-nextest-with-tmpfs.sh"
mkdir -p "$fixture/empty/squad-nextest-tmpfs.empty"
RUNNER_TEMP="$fixture/empty" "$helper" --cleanup-stale
[[ ! -e "$fixture/empty/squad-nextest-tmpfs.empty" ]]

# A later successful rmdir must not hide an earlier failure inside a function.
mkdir -p "$fixture/nonempty/squad-nextest-tmpfs.a-keep" "$fixture/nonempty/squad-nextest-tmpfs.z-empty"
printf 'preserve\n' > "$fixture/nonempty/squad-nextest-tmpfs.a-keep/marker"
if RUNNER_TEMP="$fixture/nonempty" "$helper" --cleanup-stale > "$fixture/out" 2>&1; then
    echo 'Scratch cleanup hid the nonempty-directory failure.' >&2
    exit 1
fi
[[ -f "$fixture/nonempty/squad-nextest-tmpfs.a-keep/marker" ]]
[[ -d "$fixture/nonempty/squad-nextest-tmpfs.z-empty" ]]
grep -q 'Next steps:' "$fixture/out"

# Prefix-matching symlinks must never be passed to mountpoint or umount.
mkdir -p "$fixture/symlinks" "$fixture/other" "$fixture/bin"
printf 'preserve\n' > "$fixture/other/marker"
ln -s "$fixture/other" "$fixture/symlinks/squad-nextest-tmpfs.link"
cat > "$fixture/bin/mountpoint" <<'MOCK'
#!/usr/bin/env bash
printf 'mountpoint called\n' >> "$SCRATCH_TEST_CALLS"
exit 0
MOCK
cat > "$fixture/bin/sudo" <<'MOCK'
#!/usr/bin/env bash
printf 'sudo called\n' >> "$SCRATCH_TEST_CALLS"
exit 1
MOCK
chmod +x "$fixture/bin/mountpoint" "$fixture/bin/sudo"
RUNNER_TEMP="$fixture/symlinks" SCRATCH_TEST_CALLS="$fixture/calls" PATH="$fixture/bin:$PATH" "$helper" --cleanup-stale
[[ ! -e "$fixture/calls" ]]
[[ -L "$fixture/symlinks/squad-nextest-tmpfs.link" ]]
[[ -f "$fixture/other/marker" ]]
python3 - "$helper" "$fixture" <<'PY'
import json
import ctypes
import importlib.util
import os
from pathlib import Path
import signal
import shutil
import subprocess
import sys
import time
from unittest.mock import patch

helper, fixture = map(Path, sys.argv[1:])
sys.dont_write_bytecode = True
real_sudo = shutil.which('sudo')
assert real_sudo, 'The read-only full /proc proof requires passwordless sudo, as on CI runners'
# Reap the intentionally orphaned child in the supervisor-crash regression too.
assert ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) == 0
mock = fixture / 'runtime-bin'
mock.mkdir()
(mock / 'mountpoint').write_text('''#!/usr/bin/env python3
import os, sys
from pathlib import Path
mounted = Path(os.environ['RUNNER_TEMP']) / 'mounted'
raise SystemExit(0 if mounted.exists() and sys.argv[-1] in mounted.read_text().splitlines() else 1)
''')
(mock / 'stat').write_text('#!/bin/sh\nprintf "tmpfs\\n"\n')
(mock / 'sudo').write_text('''#!/usr/bin/env python3
import json, os
from pathlib import Path
import sys
if sys.argv[1:3] == ['-n', 'python3']:
    # Preserve the real ownership scanner: fake only mount/unmount syscalls.
    os.execv(os.environ['SCRATCH_REAL_SUDO'], [os.environ['SCRATCH_REAL_SUDO'], *sys.argv[1:]])
if sys.argv[1] == '-n': sys.argv.pop(1)
events = Path(os.environ['SCRATCH_EVENTS'])
mounted = Path(os.environ['RUNNER_TEMP']) / 'mounted'
if sys.argv[1] == 'mount':
    paths = mounted.read_text().splitlines() if mounted.exists() else []
    mounted.write_text('\\n'.join(paths + [sys.argv[-1]]))
if sys.argv[1] == 'umount':
    ready = Path(os.environ['SCRATCH_READY'])
    if ready.exists():
        for pid in json.loads(ready.read_text())['pids']:
            if Path('/proc', str(pid)).exists():
                raise SystemExit('Unmount attempted before a fixture descendant was reaped')
    if os.environ.get('SCRATCH_KILL_CLEANUP') == '1':
        # Model the runner's final KILL after all descendants were reaped but
        # before unmount completed. The next job must recover this dead mount.
        import signal
        os.kill(os.getppid(), signal.SIGKILL)
        raise SystemExit(137)
    paths = mounted.read_text().splitlines()
    paths.remove(sys.argv[-1])
    if paths: mounted.write_text('\\n'.join(paths))
    else: mounted.unlink()
with events.open('a') as stream:
    stream.write(sys.argv[1] + '\\n')
''')
for path in mock.iterdir():
    path.chmod(0o755)

# The descendant deliberately starts a separate session, as PTY fixtures do.
# The second case also ignores TERM, requiring bounded KILL escalation.
command = '''
import json, os
from pathlib import Path
import signal, subprocess, sys, time
scratch = Path(os.environ['TMPDIR'])
events = Path(os.environ['SCRATCH_EVENTS'])
def stopped(signum, frame):
    assert scratch.is_dir(), 'TMPDIR disappeared before the command stopped'
    with events.open('a') as stream: stream.write('command-stop-temp-present\\n')
    sys.exit(0)
signal.signal(signal.SIGTERM, stopped)
grandchild = subprocess.Popen([sys.executable, '-c', r"""
import os, signal, sys, time
from pathlib import Path
scratch = Path(os.environ['TMPDIR'])
def stopped(signum, frame):
    assert scratch.is_dir(), 'TMPDIR disappeared before the descendant stopped'
    with Path(os.environ['SCRATCH_EVENTS']).open('a') as stream:
        stream.write('descendant-stop-temp-present\\n')
    sys.exit(0)
signal.signal(signal.SIGTERM, signal.SIG_IGN if sys.argv[1] == 'force' else stopped)
Path(os.environ['SCRATCH_READY'] + '.child').touch()
while True:
    assert scratch.is_dir(), 'TMPDIR disappeared while the descendant was running'
    time.sleep(0.01)
""", sys.argv[1]], start_new_session=True)
while not Path(os.environ['SCRATCH_READY'] + '.child').exists():
    assert grandchild.poll() is None, 'Fixture descendant failed to start'
    time.sleep(0.01)
Path(os.environ['SCRATCH_READY']).write_text(json.dumps({'pids': [os.getpid(), grandchild.pid]}))
while True:
    assert scratch.is_dir(), 'TMPDIR disappeared while the command was running'
    time.sleep(0.01)
'''

def run(name, argv, cancel=None, supervisor_failure=False, pipeline=False, cleanup_kill=False):
    job = fixture / name
    job.mkdir()
    events, ready, evidence = job / 'events', job / 'ready', job / 'evidence'
    environment = {'PATH': str(mock) + ':' + os.environ['PATH'], 'RUNNER_TEMP': str(job),
                   'NEXTEST_TEST_THREADS': '2', 'SQUAD_CI_EVIDENCE_DIR': str(evidence),
                   'SCRATCH_EVENTS': str(events), 'SCRATCH_READY': str(ready)}
    environment['SCRATCH_REAL_SUDO'] = real_sudo
    if cleanup_kill: environment['SCRATCH_KILL_CLEANUP'] = '1'
    launch = [str(helper), *argv]
    if pipeline:
        environment['SCRATCH_PIPE_LOG'] = str(job / 'nextest.log')
        launch = ['bash', '-c', 'exec "$@"', 'bash', str(helper), 'bash', '-o', 'pipefail',
                  '-c', '"$@" 2>&1 | tee "$SCRATCH_PIPE_LOG"', 'bash', *argv]
    process = subprocess.Popen(launch, env=environment,
                               stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    try:
        if cancel:
            deadline = time.monotonic() + 5
            while not ready.exists():
                if process.poll() is not None or time.monotonic() > deadline:
                    raise AssertionError('Fixture command did not become ready')
                time.sleep(0.01)
            started = time.monotonic()
            process.send_signal(cancel)
        output, _ = process.communicate(timeout=7)
        expected = -signal.SIGKILL if cleanup_kill else (137 if supervisor_failure else (128 + cancel if cancel else int(argv[-1])))
        assert process.returncode == expected, (name, process.returncode, expected, output)
        rows = events.read_text().splitlines()
        assert rows[0] == 'mount', rows
        if cleanup_kill:
            assert (job / 'mounted').exists() and 'umount' not in rows
            environment.pop('SCRATCH_KILL_CLEANUP')
            recovered = subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                                       capture_output=True, text=True, timeout=3)
            assert recovered.returncode == 0, recovered.stderr
            assert not list(job.glob('squad-nextest-tmpfs.*'))
            return
        if supervisor_failure:
            assert rows[-1] != 'umount', rows
            retained = Path((job / 'mounted').read_text())
            assert retained.is_dir() and 'cleanup is unconfirmed' in output, output
            stale = subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                                   capture_output=True, text=True, timeout=2)
            assert stale.returncode != 0 and 'cleanup is unconfirmed' in stale.stderr, stale.stderr
            assert 'umount' not in events.read_text().splitlines()
            return
        assert rows[-1] == 'umount', rows
        if cancel:
            elapsed = time.monotonic() - started
            assert elapsed < 2.5, f'Cancellation cleanup exceeded runner SIGTERM grace: {elapsed}s'
            print(f'{name}: descendants reaped and scratch removed in {elapsed:.3f}s')
            assert 'command-stop-temp-present' in rows, rows
            if name == 'cancel-int': assert 'descendant-stop-temp-present' in rows, rows
        assert not list(job.glob('squad-nextest-tmpfs.*')), 'Scratch mountpoint was retained'
        resources = json.loads((evidence / 'fixture-resources.json').read_text())
        assert resources['samples'] > 0 and not resources.get('scratch_missing'), resources
    finally:
        # A failing regression must not leave its deliberately persistent children.
        if ready.exists():
            for pid in json.loads(ready.read_text())['pids']:
                try: os.kill(pid, signal.SIGKILL)
                except ProcessLookupError: pass
                try: os.waitpid(pid, 0)
                except ChildProcessError: pass
        if process.poll() is None:
            process.terminate()
            try: process.communicate(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.communicate(timeout=3)
        if supervisor_failure and (job / 'mounted').exists():
            # Only after this test has positively reaped its orphan can cleanup proceed.
            subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                           check=True, capture_output=True, text=True, timeout=2)


def stale_without_record():
    job = fixture / 'stale-empty-no-record'
    scratch = job / 'squad-nextest-tmpfs.abandoned'
    scratch.mkdir(parents=True)
    (job / 'mounted').write_text(str(scratch))
    events, ready = job / 'events', job / 'ready'
    events.touch()
    environment = dict(PATH=str(mock) + ':' + os.environ['PATH'], RUNNER_TEMP=str(job),
                       SCRATCH_EVENTS=str(events), SCRATCH_READY=str(ready), SCRATCH_REAL_SUDO=real_sudo)
    result = subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                            capture_output=True, text=True, timeout=3)
    assert result.returncode == 0, (result.stdout, result.stderr)
    assert not scratch.exists() and not (job / 'mounted').exists()
    assert 'Proved scratch dead' in result.stdout and 'Reclaimed stale fixture mount' in result.stdout
    assert events.read_text().splitlines() == ['umount']


def simultaneous_wrappers_share_temp_without_touching_active_mount():
    job = fixture / 'shared-runner-temp'
    job.mkdir()
    ready, events = job / 'first-ready', job / 'first-events'
    environment = dict(PATH=str(mock) + ':' + os.environ['PATH'], RUNNER_TEMP=str(job),
                       NEXTEST_TEST_THREADS='2', SQUAD_CI_EVIDENCE_DIR=str(job / 'first-evidence'),
                       SCRATCH_EVENTS=str(events), SCRATCH_READY=str(ready), SCRATCH_REAL_SUDO=real_sudo)
    first = subprocess.Popen([str(helper), sys.executable, '-c', command, 'graceful'], env=environment,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    try:
        deadline = time.monotonic() + 5
        while not ready.exists():
            assert first.poll() is None and time.monotonic() < deadline
            time.sleep(0.01)
        original = (job / 'mounted').read_text()
        second_env = dict(environment, SCRATCH_EVENTS=str(job / 'second-events'),
                          SCRATCH_READY=str(job / 'second-ready'),
                          SQUAD_CI_EVIDENCE_DIR=str(job / 'second-evidence'))
        second = subprocess.run([str(helper), sys.executable, '-c', 'pass'], env=second_env,
                                capture_output=True, text=True, timeout=5)
        assert second.returncode == 0, (second.stdout, second.stderr)
        assert 'Keeping active fixture scratch' in second.stdout
        assert first.poll() is None and (job / 'mounted').read_text() == original
        assert Path(original).is_dir()
        # The explicit administrative cleanup remains strict about live owners.
        strict = subprocess.run([str(helper), '--cleanup-stale'], env=second_env,
                                capture_output=True, text=True, timeout=3)
        assert strict.returncode != 0 and 'cleanup is unconfirmed' in strict.stderr
    finally:
        first.terminate()
        output, _ = first.communicate(timeout=7)
        assert first.returncode == 143, output
    assert not (job / 'mounted').exists()
    assert not list(job.glob('squad-nextest-tmpfs.*'))


stale_without_record()
simultaneous_wrappers_share_temp_without_touching_active_mount()


def stale_with_live_owner(kind):
    job = fixture / ('stale-live-' + kind)
    scratch = job / 'squad-nextest-tmpfs.abandoned'
    scratch.mkdir(parents=True)
    (job / 'mounted').write_text(str(scratch))
    # Even a reaped attestation must not override a live owner with no record.
    Path(str(scratch) + '.reaped').write_text('reaped\n')
    events, ready = job / 'events', job / 'ready'
    events.touch()
    environment = dict(PATH=str(mock) + ':' + os.environ['PATH'], RUNNER_TEMP=str(job),
                       SCRATCH_EVENTS=str(events), SCRATCH_READY=str(ready), SCRATCH_REAL_SUDO=real_sudo)
    child_env = dict(os.environ, SCRATCH_PATH=str(scratch), SCRATCH_READY=str(ready))
    child_env.pop('SQUAD_CI_SCRATCH_JOB', None)
    child_env.pop('TMPDIR', None)
    if kind == 'marker': child_env['SQUAD_CI_SCRATCH_JOB'] = str(scratch)
    code = '''
import json, os, sys, time
from pathlib import Path
scratch = Path(os.environ['SCRATCH_PATH'])
if sys.argv[1] == 'cwd': os.chdir(scratch)
if sys.argv[1] == 'fd': held = (scratch / 'held-file').open('w')
Path(os.environ['SCRATCH_READY']).write_text(json.dumps({'pids': [os.getpid()]}))
while True: time.sleep(0.1)
'''
    child = subprocess.Popen([sys.executable, '-c', code, kind], env=child_env,
                             start_new_session=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        deadline = time.monotonic() + 5
        while not ready.exists():
            assert child.poll() is None and time.monotonic() < deadline
            time.sleep(0.01)
        result = subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                                capture_output=True, text=True, timeout=3)
        assert result.returncode != 0 and 'cleanup is unconfirmed' in result.stderr, result
        assert all(label in result.stderr for label in ('1 (default)', '2 Preserve', '3 Exit'))
        assert (job / 'mounted').exists() and not events.read_text()
    finally:
        child.terminate()
        child.wait(timeout=2)
        (scratch / 'held-file').unlink(missing_ok=True)
    result = subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                            capture_output=True, text=True, timeout=3)
    assert result.returncode == 0 and not scratch.exists(), result.stderr


for kind in ('marker', 'cwd', 'fd'):
    stale_with_live_owner(kind)

# Exercise uninspectable and stale-record paths without creating real processes.
spec = importlib.util.spec_from_file_location('scratch_owner', helper.with_name('ci-scratch-owner.py'))
ownership = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ownership)
sandbox = fixture / 'proc-proof'
scratch = sandbox / 'scratch'
scratch.mkdir(parents=True)
proc = sandbox / 'proc'
process = proc / '900001'
process.mkdir(parents=True)
(process / 'stat').write_text('900001 (fixture) S 1 1 1 0 0 0\n')
(process / 'environ').write_bytes(b'OTHER=fixture\0')
(process / 'fd').mkdir()
for name in ('cwd', 'root'): (process / name).symlink_to('/proc')
owner = Path(str(scratch) + '.supervisor.json')

def refused():
    try: ownership.prove_dead(scratch, proc)
    except (ownership.Unconfirmed, OSError): return
    raise AssertionError('Ownership proof accepted ambiguous or live state')

owner.write_text('{incomplete')
refused()
owner.unlink()
os.mkfifo(owner)
refused()
owner.unlink()
owner.symlink_to(sandbox / 'other-record')
refused()
owner.unlink()
owner.write_text(json.dumps({'supervisor_pid': 900001}))
refused()
owner.write_text(json.dumps({'supervisor_pid': 999999}))
ownership.prove_dead(scratch, proc)
late = proc / '900002'
late.mkdir()
(late / 'stat').write_text('900002 (born-mid-scan) S 1 1 1 0 0 0\n')
(late / 'environ').write_bytes(os.fsencode('SQUAD_CI_SCRATCH_JOB=' + str(scratch)) + b'\0')
(late / 'fd').mkdir()
for name in ('cwd', 'root'): (late / name).symlink_to('/proc')

class BirthDuringScan:
    calls = 0
    def iterdir(self):
        self.calls += 1
        return iter([process] if self.calls == 1 else [process, late])

try: ownership.prove_dead(scratch, BirthDuringScan())
except ownership.Unconfirmed: pass
else: raise AssertionError('Ownership proof missed a descendant born during the scan')
shutil.rmtree(late)
owner.unlink()
with patch.object(ownership.os, 'readlink', side_effect=PermissionError('denied')):
    refused()
# A different spelling of an open file on the same mounted tmpfs is an owner too.
alias = sandbox / 'aliased-file'
alias.touch()
(process / 'fd' / '3').symlink_to(alias)
with patch.object(ownership.os.path, 'ismount', return_value=True): refused()
(process / 'fd' / '3').unlink()
(process / 'root').unlink()
(process / 'root').symlink_to(scratch)
refused()
(process / 'stat').write_text('900001 (fixture) Z 1 1 1 0 0 0\n')
ownership.prove_dead(scratch, proc)

run('normal-zero', [sys.executable, '-c', 'import sys; sys.exit(int(sys.argv[1]))', '0'])
run('normal-nonzero', [sys.executable, '-c', 'import sys; sys.exit(int(sys.argv[1]))', '7'])
run('cancel-int', [sys.executable, '-c', command, 'graceful'], signal.SIGINT)
run('cancel-term', [sys.executable, '-c', command, 'force'], signal.SIGTERM)
run('workflow-cancel-term', [sys.executable, '-c', command, 'force'], signal.SIGTERM, pipeline=True)
run('cleanup-killed', [sys.executable, '-c', 'import sys; sys.exit(int(sys.argv[1]))', '0'], cleanup_kill=True)
crash = '''
import json, os, signal, time
from pathlib import Path
null = os.open(os.devnull, os.O_WRONLY)
os.dup2(null, 1); os.dup2(null, 2)
Path(os.environ['SCRATCH_READY']).write_text(json.dumps({'pids': [os.getpid()]}))
os.kill(os.getppid(), signal.SIGKILL)
while True:
    assert Path(os.environ['TMPDIR']).is_dir(), 'Unconfirmed scratch was unmounted'
    time.sleep(0.01)
'''
run('supervisor-crash', [sys.executable, '-c', crash], supervisor_failure=True)
print('Scratch runtime passed: normal statuses, INT/TERM, detached descendants, reap-before-unmount, and supervisor failure.')
PY
echo 'Scratch cleanup passed: empty directories, failure propagation and symlink isolation.'
