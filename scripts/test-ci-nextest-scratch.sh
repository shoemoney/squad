#!/usr/bin/env bash
# Exercise destructive cleanup boundaries without mounting or requiring sudo.
set -euo pipefail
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
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

helper, fixture = map(Path, sys.argv[1:])
# Reap the intentionally orphaned child in the supervisor-crash regression too.
assert ctypes.CDLL(None).prctl(36, 1, 0, 0, 0) == 0
mock = fixture / 'runtime-bin'
mock.mkdir()
(mock / 'mountpoint').write_text('#!/bin/sh\ntest -f "$RUNNER_TEMP/mounted"\n')
(mock / 'stat').write_text('#!/bin/sh\nprintf "tmpfs\\n"\n')
(mock / 'sudo').write_text('''#!/usr/bin/env python3
import json, os
from pathlib import Path
import sys
events = Path(os.environ['SCRATCH_EVENTS'])
mounted = Path(os.environ['RUNNER_TEMP']) / 'mounted'
if sys.argv[1] == 'mount': mounted.write_text(sys.argv[-1])
if sys.argv[1] == 'umount':
    ready = Path(os.environ['SCRATCH_READY'])
    if ready.exists():
        for pid in json.loads(ready.read_text())['pids']:
            if Path('/proc', str(pid)).exists():
                raise SystemExit('Unmount attempted before a fixture descendant was reaped')
    mounted.unlink()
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

def run(name, argv, cancel=None, supervisor_failure=False):
    job = fixture / name
    job.mkdir()
    events, ready, evidence = job / 'events', job / 'ready', job / 'evidence'
    environment = {'PATH': str(mock) + ':' + os.environ['PATH'], 'RUNNER_TEMP': str(job),
                   'NEXTEST_TEST_THREADS': '2', 'SQUAD_CI_EVIDENCE_DIR': str(evidence),
                   'SCRATCH_EVENTS': str(events), 'SCRATCH_READY': str(ready)}
    process = subprocess.Popen([str(helper), *argv], env=environment,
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
        expected = 137 if supervisor_failure else (128 + cancel if cancel else int(argv[-1]))
        assert process.returncode == expected, (name, process.returncode, expected, output)
        rows = events.read_text().splitlines()
        assert rows[0] == 'mount', rows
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
            assert time.monotonic() - started < 6, 'Cancellation cleanup exceeded its budget'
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
            retained = Path((job / 'mounted').read_text())
            Path(str(retained) + '.reaped').write_text('reaped\n')
            subprocess.run([str(helper), '--cleanup-stale'], env=environment,
                           check=True, capture_output=True, text=True, timeout=2)

run('normal-zero', [sys.executable, '-c', 'import sys; sys.exit(int(sys.argv[1]))', '0'])
run('normal-nonzero', [sys.executable, '-c', 'import sys; sys.exit(int(sys.argv[1]))', '7'])
run('cancel-int', [sys.executable, '-c', command, 'graceful'], signal.SIGINT)
run('cancel-term', [sys.executable, '-c', command, 'force'], signal.SIGTERM)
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
