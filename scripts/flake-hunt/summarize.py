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
for path in sorted(folder.glob('*.meta.json')):
    meta = json.loads(path.read_text())
    statuses = defaultdict(int)
    failures = []
    with gzip.open(folder / (meta['name']+'.jsonl.gz'), 'rt') as stream:
        for line in stream:
            item = json.loads(line)
            if item.get('type') != 'test' or item.get('event') not in ('ok', 'failed', 'ignored'):
                continue
            status = item['event']
            statuses[status] += 1
            observations[item['name']][meta['name']] = status
            if status == 'failed':
                failures.append({'test': item['name'], 'output': item.get('stdout', '')})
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
