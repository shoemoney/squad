#!/usr/bin/env python3
"""Summarize retained nextest results, comparing stable binary/test identities."""
import gzip
import json
from collections import defaultdict
from pathlib import Path

root = Path(__file__).resolve().parents[2]
folder = root / 'docs/reports/v1.0.0-flake-hunt'
observations = defaultdict(dict)
runs = []
paths = list(folder.glob('*.meta.json')) + list((folder/'iterations').rglob('*.meta.json'))
for path in sorted(paths):
    meta = json.loads(path.read_text())
    if 'name' not in meta:
        continue
    infrastructure_path = path.parent / (meta['name']+'.infrastructure.json')
    infrastructure = json.loads(infrastructure_path.read_text()) if infrastructure_path.exists() else {}
    meta['complete_suite'] = meta.get('complete_suite', True) and infrastructure.get('count_as_complete', True)
    interrupted = set(infrastructure.get('interrupted_tests', []))
    statuses = defaultdict(int)
    failures = []
    with gzip.open(path.parent / (meta['name']+'.jsonl.gz'), 'rt') as stream:
        for line in stream:
            item = json.loads(line)
            if item.get('type') != 'test' or item.get('event') not in ('ok', 'failed', 'ignored'):
                continue
            status = item['event']
            statuses[status] += 1
            if item['name'] not in interrupted:
                observations[item['name']][meta['name']] = status
            if status == 'failed':
                failures.append({'test': item['name'], 'output': item.get('stdout', ''), 'infrastructure_interruption': item['name'] in interrupted})
    runs.append({**meta, 'counts': dict(statuses), 'failures': failures})
flakes = {name: status for name, status in observations.items()
          if 'failed' in status.values() and 'ok' in status.values()}
summary = {'runs': runs, 'flakes': flakes}
(folder / 'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
for run in runs:
    print(run['name'], run['exit_code'], run['duration_s'], run['counts'])
    for failure in run['failures']:
        print('  FAIL', failure['test'], failure['output'])
print('FLAKES', len(flakes))
for name, status in flakes.items():
    print(name, status)
