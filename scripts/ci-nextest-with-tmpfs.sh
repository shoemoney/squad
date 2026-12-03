#!/usr/bin/env bash
# Run Linux CI fixtures on isolated, bounded scratch storage. Cargo stays on disk.
set -euo pipefail
if [[ $# == 0 || ${1:-} == --help ]]; then
    cat <<'HELP'
Usage: ci-nextest-with-tmpfs.sh COMMAND [ARG...]
  Run (default): pass the test command and its arguments.
  Clean task-owned stale mounts: --cleanup-stale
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

cleanup_stale() {
    local stale
    shopt -s nullglob
    for stale in "$RUNNER_TEMP"/squad-nextest-tmpfs.*; do
        [[ ! -L "$stale" && -d "$stale" ]] || continue
        if mountpoint -q "$stale"; then
            printf 'Detaching stale fixture mount: %s\n' "$stale"
            sudo umount -l "$stale" || return
        fi
        # Only empty mountpoint directories are removed; never recursively delete.
        rmdir "$stale" || return
    done
}
if ! cleanup_stale; then
    report_failure
    exit 1
fi
if [[ $1 == --cleanup-stale ]]; then
    exit 0
fi

fixture_tmp=$(mktemp -d "$RUNNER_TEMP/squad-nextest-tmpfs.XXXXXX")
previous_tmpdir_set=${TMPDIR+x}
previous_tmpdir=${TMPDIR-}
sampler_pid=''
evidence_dir=${SQUAD_CI_EVIDENCE_DIR:-ci-evidence}
mkdir -p "$evidence_dir"
# Executable snapshots live in tempfile::tempdir(), so this must permit exec.
if ! sudo mount -t tmpfs -o "size=4G,nosuid,nodev,mode=0700,uid=$(id -u),gid=$(id -g)" tmpfs "$fixture_tmp"; then
    rmdir "$fixture_tmp"
    report_failure
    exit 1
fi
cleanup() {
    local status=$?
    trap - EXIT INT TERM
    if [[ -n "$previous_tmpdir_set" ]]; then
        export TMPDIR="$previous_tmpdir"
    else
        unset TMPDIR
    fi
    if [[ -n "$sampler_pid" ]]; then
        kill "$sampler_pid" 2>/dev/null || true
        wait "$sampler_pid" || status=1
    fi
    sudo umount -l "$fixture_tmp" || status=1
    rmdir "$fixture_tmp" || status=1
    if (( status != 0 )); then report_failure; fi
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
export TMPDIR="$fixture_tmp"

# Compare identical FULL-sync SQLite commit loops on disk and this mount.
python3 - "$fixture_tmp" "$evidence_dir/fixture-storage.json" <<'PY'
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

# Sample rather than resetting the runner's lifetime cgroup counters.
python3 - "$fixture_tmp" "$evidence_dir/fixture-resources.json" <<'PY' &
import json
import os
from pathlib import Path
import signal
import sys
import time

fixture, output = map(Path, sys.argv[1:])
running = True

def stop(_signal, _frame):
    global running
    running = False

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
try:
    while running:
        fs = os.statvfs(fixture)
        info['tmpfs_peak_bytes'] = max(info['tmpfs_peak_bytes'], (fs.f_blocks - fs.f_bfree) * fs.f_frsize)
        if current.exists():
            info['cgroup_sampled_peak_bytes'] = max(info['cgroup_sampled_peak_bytes'] or 0, int(current.read_text()))
        info['samples'] += 1
        time.sleep(0.5)
finally:
    after_oom = oom_events()
    info['oom_kill_delta'] = after_oom - before_oom if before_oom is not None and after_oom is not None else None
    output.write_text(json.dumps(info, indent=2) + '\n')
    print(json.dumps(info, indent=2))
PY
sampler_pid=$!
"$@"
