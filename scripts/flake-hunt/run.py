#!/usr/bin/env python3
"""Run complete nextest suites without rebuilding, retaining each JSON stream."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import signal
import shlex
import sys
import subprocess
import time
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('phase', choices=['discovery', 'verification'])
parser.add_argument('--only', help='comma-separated run numbers for independent scheduling')
parser.add_argument('--results', type=Path, help='separate retained evidence directory')
parser.add_argument('--config-file', type=Path, help='retained seeded nextest scheduling config')
parser.add_argument('--filter', help='focused diagnostic filterset (excluded from complete-suite counts)')
parser.add_argument('--external-stress', action='store_true', help='coordinator owns one shared CPU/disk load')
args = parser.parse_args()
root = Path(__file__).resolve().parents[2]
tools = Path.home() / 'squad-targets/flakes-tools'
target = Path(os.environ.get('CARGO_TARGET_DIR', str(Path.home() / 'squad-targets' / ('flakes-' + root.name.rsplit('-', 1)[-1])))).resolve()
results = args.results or root / 'docs/reports/v1.0.0-flake-hunt'
results.mkdir(parents=True, exist_ok=True)
# No retries or enlarged timeout multiplier. All provider traffic uses fixtures.
settings = [(1, 'UTC', False, False, False),
            (4, 'Asia/Tokyo', True, False, False),
            (16, 'Pacific/Honolulu', True, False, False),
            (16, 'Asia/Tokyo', True, True, False),
            (4, 'Pacific/Honolulu', False, False, True),
            (4, 'Asia/Tokyo', True, False, False),
            (16, 'Pacific/Honolulu', True, True, True),
            (4, 'UTC', True, True, False)]
if args.phase == 'verification':
    settings = [settings[i] for i in (0, 2, 3, 4, 6)]
    # Discovery already includes a complete one-thread suite. Confirm fixes
    # with four or sixteen workers, including both slow/midnight conditions.
    settings[0] = (4, 'UTC', False, False, False)
    # Vary the timezone separately; the final case combines slow syncs and midnight.
    settings[2] = (16, 'Asia/Tokyo', True, False, False)
def artifact_identity():
    binary = target / 'debug/squad'
    version = subprocess.check_output([str(binary), '--version'], text=True).strip()
    with binary.open('rb') as source:
        digest = hashlib.file_digest(source, 'sha256').hexdigest()
    return dict(path=str(binary), version=version, sha256=digest)

overall_code = 0
for number, (threads, tz, stress, slow, midnight) in enumerate(settings, 1):
    if args.only and number not in {int(value) for value in args.only.split(',')}:
        continue
    if args.external_stress:
        stress = True
    name = f'{args.phase}-{number:02}'
    # Capture shared-host capacity immediately before each owned load starts.
    resources = {"memory": subprocess.check_output(["free", "-g"], text=True),
                 "disk": subprocess.check_output(["df", "-h", str(Path.home()), "/dev/shm"], text=True)}
    (results / f'{name}.resources.json').write_text(json.dumps(resources, indent=2) + '\n')
    if (results / f'{name}.meta.json').exists():
        raise SystemExit(f'refusing to overwrite {name}')
    temp_root = tools if slow else Path('/dev/shm/squad-flakes-matrix')
    temp_root.mkdir(exist_ok=True)
    temp = Path(tempfile.mkdtemp(prefix=name+'-', dir=temp_root))
    env = dict(os.environ)
    for key in list(env):
        if key.endswith('_API_KEY') or key in ('NO_COLOR', 'COLORTERM', 'SQUAD_THEME', 'COLORFGBG', 'SQUAD_TEST_TIMEOUT_MULTIPLIER'):
            env.pop(key)
    realtime_root = Path('/dev/shm') / ('squad-flakes-realtime-' + root.name.rsplit('-', 1)[-1])
    realtime_root.mkdir(exist_ok=True)
    env['SQUAD_REALTIME_FIXTURE_ROOT'] = str(realtime_root)
    env.update(CARGO_TARGET_DIR=str(target), CARGO_BUILD_JOBS='8', TZ=tz,
               TMPDIR=str(temp), NEXTEST_EXPERIMENTAL_LIBTEST_JSON='1', SQUAD_FLAKE_HUNT='1')
    preload = []
    if slow:
        preload.append(str(tools / 'slow-fs.so'))
        env['SQUAD_SLOW_TMP'] = str(temp)
    if midnight:
        # Offset is selected for each test, then inherited unchanged by children.
        env['CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER'] = shlex.join(
            [sys.executable, str(root / 'scripts/flake-hunt/clock-runner.py')])
        env['TZ'] = 'UTC'
    if preload:
        env['LD_PRELOAD'] = ':'.join(preload)
    command = ['cargo', 'nextest', 'run', '--cargo-metadata', str(tools / 'cargo.json'),
               '--binaries-metadata', str(tools / 'binaries.json'), '--profile', 'ci',
               '--test-threads', str(threads), '--retries', '0', '--no-fail-fast',
               '--message-format', 'libtest-json-plus']
    if args.config_file:
        command.extend(['--config-file', str(args.config_file)])
    if args.filter:
        command.extend(['-E', args.filter])
    loads = []
    revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=root, text=True).strip()
    build_revision = (tools / 'build-revision').read_text().strip()
    artifact_before = artifact_identity()
    assert build_revision in artifact_before['version'], 'CLI artifact belongs to a different source commit; do not run this suite'
    config_bytes = (args.config_file or root / '.config/nextest.toml').read_bytes()
    config_hash = hashlib.sha256(config_bytes).hexdigest()
    (results / f'{name}.nextest.toml').write_bytes(config_bytes)
    start = time.time()
    print(f'START {name} threads={threads} TZ={env["TZ"]} stress={stress} slow={slow} midnight={midnight}', flush=True)
    try:
        if stress and not args.external_stress:
            for _ in range(8):
                loads.append(subprocess.Popen(['yes'], stdout=subprocess.DEVNULL))
            for i in range(2):
                # Only these child process groups are stopped; bounded files stay in our temp dir.
                loads.append(subprocess.Popen(['bash', '-c', 'while :; do dd if=/dev/zero of="$1" bs=1M count=64 conv=fdatasync status=none; done', 'stress', str(tools / f'load-{name}-{i}')], start_new_session=True, stderr=subprocess.DEVNULL))
        with (results / f'{name}.jsonl').open('wb') as out, (results / f'{name}.log').open('wb') as err:
            code = subprocess.call(command, cwd=root, env=env, stdout=out, stderr=err)
    finally:
        for load in loads:
            if load.args[0] == 'bash':
                os.killpg(load.pid, signal.SIGTERM)
            else:
                load.terminate()
        for load in loads:
            load.wait()
    artifact_after = artifact_identity()
    test_exit_code = code
    artifact_valid = artifact_before == artifact_after
    if not artifact_valid:
        code = 96
    meta = dict(artifact_identity_valid=artifact_valid, artifact_before=artifact_before, artifact_after=artifact_after, nextest_exit_code=test_exit_code, name=name, complete_suite=not bool(args.filter), threads=threads, timezone=env['TZ'], stress=stress, external_stress=args.external_stress,
                slow_sync_ms=2 if slow else 0, midnight=midnight, realtime_fixture_root=str(realtime_root), temp_filesystem='disk' if slow else 'tmpfs',
                started_epoch=start, duration_s=round(time.time()-start, 3), exit_code=code,
                head=revision, build_revision=build_revision, config_sha256=config_hash, command=command)
    (results / f'{name}.meta.json').write_text(json.dumps(meta, indent=2)+'\n')
    raw = results / f'{name}.jsonl'
    with raw.open('rb') as src, gzip.open(str(raw)+'.gz', 'wb') as dst:
        dst.write(src.read())
    raw.unlink()
    for file in tools.glob(f'load-{name}-*'):
        file.unlink()
    print(f'END {name} exit={code} seconds={meta["duration_s"]}', flush=True)

    if code:
        overall_code = code
raise SystemExit(overall_code)
