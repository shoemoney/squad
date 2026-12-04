#!/usr/bin/env python3
"""Retain one complete real-disk nextest observation; failures are never retried."""
import argparse, collections, datetime, gzip, hashlib, json, os, subprocess, time
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('--results', type=Path, required=True)
parser.add_argument('--threads', type=int, default=4)
parser.add_argument('--inventory',type=Path,default=Path('real-disk-inventory.json'))
parser.add_argument('--cargo-metadata', type=Path)
parser.add_argument('--binaries-metadata', type=Path)
args = parser.parse_args()
assert args.threads > 0
root = Path(__file__).resolve().parents[2]
out = args.results.resolve()
out.mkdir(parents=True, exist_ok=True)
assert not (out/'meta.json').exists(), 'Never overwrite a real-disk observation'
fixtures = out/'fixtures'
fixtures.mkdir()
filesystem = subprocess.check_output(['stat', '-f', '-c', '%T', str(fixtures)], text=True).strip()
assert filesystem not in ('tmpfs', 'ramfs'), f'Expected real disk, found {filesystem}'
env = {k:v for k,v in os.environ.items() if not k.endswith('_API_KEY') and k not in ('LD_PRELOAD','SQUAD_TEST_TIMEOUT_MULTIPLIER','SQUAD_FLAKE_HUNT','SQUAD_SLOW_TMP','CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER') and not k.startswith('FAKETIME')}
env.update(SQUAD_REALTIME_FIXTURE_ROOT=str(fixtures), TMPDIR=str(fixtures), NEXTEST_EXPERIMENTAL_LIBTEST_JSON='1')
command = ['cargo','nextest','run','--workspace','--locked','--config-file',str(root/'scripts/flake-hunt/real-disk-nextest.toml'),'--profile','real-disk','--test-threads',str(args.threads),'--retries','0','--no-fail-fast','--message-format','libtest-json-plus']
if args.binaries_metadata:
    command.remove('--workspace')
    command.remove('--locked')
for flag, value in [('--cargo-metadata',args.cargo_metadata),('--binaries-metadata',args.binaries_metadata)]:
    if value:command.extend([flag,str(value.resolve())])
resources = {name:subprocess.check_output(cmd,text=True) for name,cmd in [('memory',['free','-g']),('disk',['df','-h',str(out)])]}
(out/'resources.json').write_text(json.dumps(resources,indent=2)+'\n')
(out/'config.toml').write_bytes((root/'scripts/flake-hunt/real-disk-nextest.toml').read_bytes())
inventory=json.loads(args.inventory.read_text())
expected=sum(not case['ignored'] for suite in inventory['rust-suites'].values() for case in suite['testcases'].values())
target = Path(env.get('CARGO_TARGET_DIR', root/'target')).resolve()
expected_source = subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
def artifact_identity():
    binary = target/'debug/squad'
    with binary.open('rb') as source: digest=hashlib.file_digest(source,'sha256').hexdigest()
    return dict(path=str(binary),sha256=digest,version=subprocess.check_output([str(binary),'--version'],text=True).strip())
artifact_before=artifact_identity()
assert expected_source in artifact_before['version'], 'CLI artifact belongs to another source commit'
start=time.time()
with (out/'results.jsonl').open('wb') as stdout,(out/'command.log').open('wb') as stderr:
    code=subprocess.call(command,cwd=root,env=env,stdout=stdout,stderr=stderr)
counts=collections.Counter();failures=[]
for row in map(json.loads,(out/'results.jsonl').read_text().splitlines()):
    if row.get('type')=='test':
        counts[row.get('event')]+=1
        if row.get('event')=='failed':failures.append(dict(name=row['name'],seconds=row.get('exec_time')))
artifact_after=artifact_identity();test_exit_code=code;artifact_valid=artifact_before==artifact_after
if not artifact_valid:code=96
meta=dict(artifact_identity_valid=artifact_valid,artifact_before=artifact_before,artifact_after=artifact_after,nextest_exit_code=test_exit_code,source=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip(),command=command,started_at=datetime.datetime.fromtimestamp(start,datetime.timezone.utc).isoformat(),duration_s=time.time()-start,exit_code=code,filesystem=filesystem,fixture_root=str(fixtures),normal_parallelism=args.threads,serial_reservations=False,external_load=False,retries=0,timeout_multiplier=1,counts=dict(counts),failures=failures,expected_enabled_tests=expected,complete_suite=counts['ok']+counts['failed']==expected)
(out/'meta.json').write_text(json.dumps(meta,indent=2)+'\n')
with gzip.open(out/'results.jsonl.gz','wb') as archived:archived.write((out/'results.jsonl').read_bytes())
(out/'results.jsonl').unlink()
summary = f"Real-disk suite: {counts['ok']} passed, {counts['failed']} failed; {meta['duration_s']:.3f}s; {filesystem}; {args.threads} workers; no retries.\n"
if failures:
    summary += "\n" + "\n".join(f"- `{item['name']}`: failed 1/1 observations ({item['seconds']}s)" for item in failures) + "\n"
(out/'summary.md').write_text(summary)
if env.get('GITHUB_STEP_SUMMARY'):
    with Path(env['GITHUB_STEP_SUMMARY']).open('a') as report: report.write(summary)
print(json.dumps(meta,indent=2))
raise SystemExit(code)
