#!/usr/bin/env python3
"""Persist complete green branch CI and serial Nextest proof for capture provenance."""
import argparse
import json
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('run_id')
args = parser.parse_args()
root = Path(__file__).resolve().parent
repo = 'shoemoney/squad'
info = json.loads(subprocess.check_output([
    'gh', 'run', 'view', args.run_id, '--repo', repo,
    '--json', 'status,conclusion,headSha,url,jobs',
], text=True))
assert info['status'] == 'completed' and info['conclusion'] == 'success'
assert len(info['jobs']) >= 7 and all(j['conclusion'] == 'success' for j in info['jobs'])
results = {}
for platform, job_name in [('linux', 'rust (ubuntu-latest)'), ('macos', 'rust (macos-latest)')]:
    job = next(j for j in info['jobs'] if j['name'] == job_name)
    raw = subprocess.check_output(['gh', 'api', f'repos/{repo}/actions/jobs/{job["databaseId"]}/logs'])
    (root / f'ci-release-{platform}.log').write_bytes(raw)
    text = re.sub(r'\x1b\[[0-?]*[ -/]*[@-~]', '', raw.decode('utf-8-sig'))
    match = re.search(r'Summary\s+\[([\d.]+)s\]\s+(\d+) tests run:\s+(\d+) passed(?:\s+\([^)]*\))?,\s+(\d+) skipped', text)
    assert match, f'{platform}: green Nextest summary missing'
    assert match[2] == match[3], f'{platform}: not every executed test passed'
    assert 'cargo nextest run --workspace --locked --profile ci' in text
    for key, value in [('RUST_TEST_THREADS', '1'), ('NEXTEST_TEST_THREADS', '1'), ('CARGO_BUILD_JOBS', '4')]:
        assert re.search(rf'{key}:\s*{value}(?:\s|$)', text), f'{platform}: {key} not confirmed'
    assert any(line.partition('OPENROUTER_API_KEY:')[2].strip() == '' for line in text.splitlines() if 'OPENROUTER_API_KEY:' in line), f'{platform}: empty provider key not confirmed'
    if platform == 'linux':
        assert re.search(r'SQUAD_TEST_TIMEOUT_MULTIPLIER:\s*10(?:\s|$)', text)
    results[platform] = dict(seconds=float(match[1]), tests_run=int(match[2]), passed=int(match[3]), failed=0, skipped=int(match[4]), exit=0, source_commit=info['headSha'], job_id=job['databaseId'], log=f'ci-release-{platform}.log')
    if platform == 'linux':
        (root / 'nextest.log').write_bytes(raw)
        (root / 'nextest.exit').write_text('0\n')
        (root / 'nextest.json').write_text(json.dumps({**results[platform], 'execution': 'GitHub CI serial Linux job', 'ci_url': info['url']}, indent=2)+'\n')
subprocess.run(['git', 'diff', '--quiet', info['headSha'], '--', 'Cargo.toml', 'Cargo.lock', 'crates', '.cargo', 'rust-toolchain.toml'], check=True)
proof = dict(status='success', run_id=int(args.run_id), source_commit=info['headSha'], ci_url=info['url'], jobs=[{k:j[k] for k in ['name','databaseId','conclusion']} for j in info['jobs']], nextest=results, local_full_gate=json.loads((root/'full-gate.json').read_text()), rust_sources_match_ci=True)
(root/'ci-release-run.json').write_text(json.dumps(info, indent=2)+'\n')
(root/'ci-release-proof.json').write_text(json.dumps(proof, indent=2)+'\n')
print(json.dumps({'ci_url':info['url'], 'source_commit':info['headSha'], 'nextest':results}))
