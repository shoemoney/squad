#!/usr/bin/env bash
# Run Linux CI fixtures on isolated, bounded scratch storage. Cargo stays on disk.
set -euo pipefail
if [[ $# == 0 || ${1:-} == --help ]]; then
    cat <<'HELP'
Usage: ci-nextest-with-tmpfs.sh COMMAND [ARG...]
  Run (default): pass the test command and its arguments.
  Clean task-owned stale mounts: --cleanup-stale [--keep-active]
  --keep-active skips positively identified live owners; uncertainty still fails.
  Exit / show these options: --help
HELP
    exit 0
fi
if [[ -z ${RUNNER_TEMP:-} ]]; then
    printf 'RUNNER_TEMP is missing; run this helper inside a Linux Actions job.\n' >&2
    "$0" --help >&2
    exit 2
fi
report_failure() {
    printf '%s\n' 'Next steps:' \
        '  1 (default) Logs: inspect ci-evidence and the test failure, fix it, then rerun when runners are idle.' \
        '  2 Compare: Actions > CI > Run workflow > baseline=true uses the original serial scheduler.' \
        '  3 Exit: keep the failed result and stop this measurement.' >&2
}
report_unconfirmed() {
    printf 'Scratch retained because descendant cleanup is unconfirmed: %s\n' "$1" >&2
    printf '%s\n' \
        '  1 (default) Inspect the matching .supervisor.json and stop/reap only the remaining processes for this job; then unmount its scratch directory.' \
        '  2 Preserve this evidence and use another idle runner after inspection.' \
        '  3 Exit: stop the measurement with its failed result.' >&2
}

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
prove_scratch_dead() {
    # Reading every process's cwd/root/fds and job marker requires privilege.
    # Missing permissions or an unreadable record means retain, never guess.
    # Keep cancellation cleanup inside Actions' 2.5-second TERM grace. A
    # timed-out proof is unconfirmed, so retain the mount with the same choices.
    timeout --kill-after=0.1s 1s sudo -n python3 "$script_dir/ci-scratch-owner.py" "$1"
}

cleanup_stale() {
    local stale proof_status policy=${1:-strict}
    shopt -s nullglob
    for stale in "$RUNNER_TEMP"/squad-nextest-tmpfs.*; do
        [[ ! -L "$stale" && -d "$stale" ]] || continue
        if prove_scratch_dead "$stale"; then :; else
            proof_status=$?
            if [[ $policy == keep-active && $proof_status == 3 ]]; then
                printf 'Keeping active fixture scratch for its live job: %s\n' "$stale"
                continue
            fi
            report_unconfirmed "$stale"
            return 1
        fi
        if mountpoint -q "$stale"; then
            # A normal unmount also rejects a new owner racing the proof. Never
            # lazy-detach a live fixture, even when an old .reaped file exists.
            if ! sudo -n umount "$stale"; then
                report_unconfirmed "$stale"
                return 1
            fi
            printf 'Reclaimed stale fixture mount: %s\n' "$stale"
        fi
        # Only empty mountpoint directories are removed; never recursively delete.
        rmdir "$stale" || return
        rm -f -- "$stale.reaped" "$stale.supervisor.json" "$stale.supervisor.json.tmp" || return
    done
}
cleanup_policy=keep-active
if [[ $1 == --cleanup-stale && ${2:-} != --keep-active ]]; then cleanup_policy=strict; fi
if ! cleanup_stale "$cleanup_policy"; then
    report_failure
    exit 1
fi
if [[ $1 == --cleanup-stale ]]; then
    exit 0
fi

fixture_tmp=$(mktemp -d "$RUNNER_TEMP/squad-nextest-tmpfs.XXXXXX")
command_reaped="$fixture_tmp.reaped"
# Protect the preparation phase too, before the Python supervisor replaces this
# record. A second cleanup must not remove a fixture while it is being mounted.
printf -v preparing_record '{"supervisor_pid": %s, "state": "preparing"}' "$$"
printf '%s\n' "$preparing_record" > "$fixture_tmp.supervisor.json.tmp"
mv -- "$fixture_tmp.supervisor.json.tmp" "$fixture_tmp.supervisor.json"
# No wrapped command exists yet. Remove this attestation immediately before launch.
printf 'reaped\n' > "$command_reaped"
previous_tmpdir_set=${TMPDIR+x}
previous_tmpdir=${TMPDIR-}
sampler_pid=''
command_pid=''
probe_pid=''
sampler_ready=$(mktemp "$RUNNER_TEMP/squad-sampler-ready.XXXXXX")
evidence_dir=${SQUAD_CI_EVIDENCE_DIR:-ci-evidence}
mkdir -p "$evidence_dir"
cleanup() {
    local status=$?
    local child_status
    trap - EXIT
    # Let the bounded supervisor finish even if cancellation sends another signal.
    trap '' INT TERM
    if [[ -n "$probe_pid" ]]; then
        kill -TERM "$probe_pid" 2>/dev/null || true
        wait "$probe_pid" 2>/dev/null || true
    fi
    if [[ -n "$command_pid" ]]; then
        kill -TERM "$command_pid" 2>/dev/null || true
        if wait "$command_pid"; then :; else
            child_status=$?
            if (( status == 0 )); then status=$child_status; fi
        fi
    fi
    if [[ -n "$previous_tmpdir_set" ]]; then
        export TMPDIR="$previous_tmpdir"
    else
        unset TMPDIR
    fi
    if [[ -n "$sampler_pid" ]]; then
        kill "$sampler_pid" 2>/dev/null || true
        if wait "$sampler_pid"; then :; elif (( status == 0 )); then status=1; fi
    fi
    rm -f -- "$sampler_ready"
    if cmp -s "$fixture_tmp.supervisor.json" <(printf '%s\n' "$preparing_record"); then
        # Only our exact preparation record can name this still-live wrapper.
        # All probe/sampler/supervisor children have been waited for above.
        rm -f -- "$fixture_tmp.supervisor.json"
    fi
    if prove_scratch_dead "$fixture_tmp"; then
        if { ! mountpoint -q "$fixture_tmp" || sudo -n umount "$fixture_tmp"; } && rmdir "$fixture_tmp"; then
            rm -f -- "$command_reaped" "$fixture_tmp.supervisor.json" "$fixture_tmp.supervisor.json.tmp"
        else
            report_unconfirmed "$fixture_tmp"
            if (( status == 0 )); then status=1; fi
        fi
    else
        report_unconfirmed "$fixture_tmp"
        if (( status == 0 )); then status=1; fi
        exit "$status"
    fi
    if (( status != 0 )); then report_failure; fi
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
# Install cancellation cleanup before mounting, including the storage probe.
# Executable snapshots live in tempfile::tempdir(), so this must permit exec.
if ! sudo -n mount -t tmpfs -o "size=4G,nosuid,nodev,mode=0700,uid=$(id -u),gid=$(id -g)" tmpfs "$fixture_tmp"; then
    exit 1
fi
export TMPDIR="$fixture_tmp"

# Compare identical FULL-sync SQLite commit loops on disk and this mount.
python3 - "$fixture_tmp" "$evidence_dir/fixture-storage.json" <<'PY' &
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time

fixture, output = map(Path, sys.argv[1:])
assert subprocess.check_output(['stat', '-f', '-c', '%T', str(fixture)], text=True).strip() == 'tmpfs'

def commits(parent):
    root = Path(tempfile.mkdtemp(prefix='squad-storage-probe-', dir=parent))
    try:
        connection = sqlite3.connect(root / 'probe.db')
        try:
            connection.execute('PRAGMA journal_mode=WAL')
            connection.execute('PRAGMA synchronous=FULL')
            connection.execute('CREATE TABLE probe (value INTEGER)')
            started = time.monotonic()
            for value in range(100):
                connection.execute('INSERT INTO probe VALUES (?)', (value,))
                connection.commit()
            return time.monotonic() - started
        finally:
            connection.close()
    finally:
        shutil.rmtree(root)

info = {'commits': 100, 'disk_seconds': commits(os.environ['RUNNER_TEMP']),
        'tmpfs_seconds': commits(fixture),
        'tmpfs_capacity_bytes': os.statvfs(fixture).f_blocks * os.statvfs(fixture).f_frsize,
        'test_threads': os.environ['NEXTEST_TEST_THREADS']}
output.write_text(json.dumps(info, indent=2) + '\n')
print(json.dumps(info, indent=2))
PY
probe_pid=$!
wait "$probe_pid"
probe_pid=''

# Sample rather than resetting the runner's lifetime cgroup counters.
SQUAD_CI_SCRATCH_JOB="$fixture_tmp" python3 - "$fixture_tmp" "$evidence_dir/fixture-resources.json" "$sampler_ready" <<'PY' &
import json
import os
from pathlib import Path
import signal
import sys
import time
import threading

fixture, output, ready = map(Path, sys.argv[1:])
running = True
stopped = threading.Event()

def stop(_signal, _frame):
    global running
    running = False
    stopped.set()

signal.signal(signal.SIGTERM, stop)
signal.signal(signal.SIGINT, stop)
current = Path('/sys/fs/cgroup/memory.current')
limit = Path('/sys/fs/cgroup/memory.max')
events = Path('/sys/fs/cgroup/memory.events')
if not current.exists():
    current = Path('/sys/fs/cgroup/memory/memory.usage_in_bytes')
    limit = Path('/sys/fs/cgroup/memory/memory.limit_in_bytes')

def oom_events():
    if not events.exists():
        return None
    values = dict(line.split() for line in events.read_text().splitlines())
    return int(values.get('oom_kill', '0'))

before_oom = oom_events()
info = {'sample_interval_seconds': 0.5, 'samples': 0, 'tmpfs_peak_bytes': 0,
        'cgroup_sampled_peak_bytes': None,
        'cgroup_memory_limit': limit.read_text().strip() if limit.exists() else None}

def save():
    after_oom = oom_events()
    info['oom_kill_delta'] = after_oom - before_oom if before_oom is not None and after_oom is not None else None
    temporary = output.with_suffix('.tmp')
    temporary.write_text(json.dumps(info, indent=2) + '\n')
    temporary.replace(output)

try:
    while running:
        try:
            fs = os.statvfs(fixture)
        except FileNotFoundError:
            info['scratch_missing'] = True
            if running:
                raise
            break
        info['tmpfs_peak_bytes'] = max(info['tmpfs_peak_bytes'], (fs.f_blocks - fs.f_bfree) * fs.f_frsize)
        if current.exists():
            info['cgroup_sampled_peak_bytes'] = max(info['cgroup_sampled_peak_bytes'] or 0, int(current.read_text()))
        info['samples'] += 1
        save()  # Retain the last complete sample even if the job is later killed.
        if info['samples'] == 1:
            ready.write_text('ready\n')
        stopped.wait(0.5)
finally:
    save()
    print(json.dumps(info, indent=2))
PY
sampler_pid=$!
# A quick command must not race the sampler's signal-handler initialization.
ready_deadline=$((SECONDS + 5))
until [[ -s "$sampler_ready" ]]; do
    if ! kill -0 "$sampler_pid" 2>/dev/null || (( SECONDS >= ready_deadline )); then
        printf 'Resource sampler did not become ready.\n' >&2
        exit 1
    fi
    sleep 0.01
done

# Test/PTY subprocesses can create their own process groups and sessions, so
# killing only nextest's process group misses them. A Linux subreaper owns and
# reaps the complete descendant tree, including orphaned session leaders.
launch_cancelled=0
# Defer cancellation across background launch until its PID is assigned.
trap 'launch_cancelled=130' INT
trap 'launch_cancelled=143' TERM
rm -f -- "$command_reaped"
SQUAD_CI_SCRATCH_JOB="$fixture_tmp" python3 - "$command_reaped" "$@" <<'PY' &
import ctypes
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

import stat

attestation = Path(sys.argv[1])
owner = attestation.with_suffix('.supervisor.json')

def write_owner(record):
    temporary = Path(str(owner) + '.tmp')
    descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
    with os.fdopen(descriptor, 'w') as stream:
        if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
            raise OSError('Supervisor temporary record must be a regular file')
        stream.write(json.dumps(record) + '\n')
    temporary.replace(owner)

write_owner({'supervisor_pid': os.getpid(), 'state': 'starting'})
libc = ctypes.CDLL(None, use_errno=True)
if libc.prctl(36, 1, 0, 0, 0) != 0:  # PR_SET_CHILD_SUBREAPER
    attestation.write_text('reaped\n')  # No child has been started.
    raise OSError(ctypes.get_errno(), 'could not supervise fixture descendants')
cancelled = 0

def cancel(signum, _frame):
    global cancelled
    cancelled = 128 + signum

signal.signal(signal.SIGINT, cancel)
signal.signal(signal.SIGTERM, cancel)
try:
    child = subprocess.Popen(sys.argv[2:], start_new_session=True)
except OSError as error:
    attestation.write_text('reaped\n')
    print(error, file=sys.stderr)
    sys.exit(127 if isinstance(error, FileNotFoundError) else 126)
write_owner({'supervisor_pid': os.getpid(), 'command_pid': child.pid, 'state': 'running'})

def reap():
    while True:
        try:
            pid, status = os.waitpid(-1, os.WNOHANG)
        except ChildProcessError:
            return False
        if pid == 0:
            return True
        if pid == child.pid:
            child.returncode = os.waitstatus_to_exitcode(status)

def descendants():
    parents = {}
    for entry in Path('/proc').glob('[0-9]*/stat'):
        try:
            fields = entry.read_text().rsplit(')', 1)[1].split()
            parents[int(entry.parent.name)] = int(fields[1])
        except (FileNotFoundError, ProcessLookupError):
            continue
    owned = {os.getpid()}
    while True:
        expanded = owned | {pid for pid, parent in parents.items() if parent in owned}
        if expanded == owned:
            return owned - {os.getpid()}
        owned = expanded

while child.returncode is None and not cancelled:
    reap()
    time.sleep(0.05)

# Actions allows 7.5s after INT, but only 2.5s after TERM before tree-kill.
# Spend at most 0.8s reaping; leave the rest for the ownership proof and unmount.
for signum, budget in ((signal.SIGTERM, 0.4), (signal.SIGKILL, 0.4)):
    deadline = time.monotonic() + budget
    notified = set()
    while True:
        live_children = reap()
        remaining = descendants()
        if not live_children:
            break
        for pid in remaining - notified:
            try:
                os.kill(pid, signum)
            except ProcessLookupError:
                pass
        notified.update(remaining)
        if time.monotonic() >= deadline:
            break
        time.sleep(0.05)
    if not live_children:
        break
if reap():
    write_owner({'supervisor_pid': os.getpid(), 'command_pid': child.pid,
                                 'state': 'unconfirmed', 'remaining_pids': sorted(descendants())})
    print('Fixture descendants could not be stopped within the cleanup budget.', file=sys.stderr)
    sys.exit(cancelled or 1)
write_owner({'supervisor_pid': os.getpid(), 'state': 'reaped'})
attestation.write_text('reaped\n')
status = child.returncode if child.returncode is not None else 1
sys.exit(cancelled or (status if status >= 0 else 128 - status))
PY
command_pid=$!
trap 'exit 130' INT
trap 'exit 143' TERM
if (( launch_cancelled != 0 )); then exit "$launch_cancelled"; fi
wait "$command_pid"
