#!/usr/bin/env python3
"""Verify the retained paired measurements without rebuilding or using a provider."""
from collections import defaultdict
import ipaddress
import json
import math
from pathlib import Path
import statistics

root = Path(__file__).resolve().parent
counts = {'baseline': 20, 'startup': 20, 'cli-confirmation': 100,
          'fix-control': 20, 'after-fix': 20}
identities = {}
total = 0
connections = 0
combined = []
for phase, count in counts.items():
    directory = root / phase
    identities[phase] = json.loads((directory / 'binaries.json').read_text())
    rows = [json.loads(line) for line in (directory / 'raw.jsonl').read_text().splitlines()]
    combined.extend(dict(phase=phase, **row) for row in rows)
    total += len(rows)
    groups = defaultdict(list)
    for row in rows:
        assert math.isfinite(row['value']) and row['value'] >= 0, row
        groups[row['metric']].append(row)
        if 'samples' in row:
            assert len(row['samples']) == 20
            assert row['value'] == statistics.median(row['samples'])
    summary = json.loads((directory / 'summary.json').read_text())
    assert set(summary) == set(groups)
    for metric, members in groups.items():
        names = ('trunk',) if metric == 'store_upgrade_ms' else ('beta', 'trunk')
        assert [(row['run'], row['build']) for row in members] == [
            (run, name) for run in range(count) for name in names], (phase, metric)
        for name in names:
            values = sorted(row['value'] for row in members if row['build'] == name)
            expected = dict(n=count, median=statistics.median(values),
                            p10=values[count // 10], p90=values[count * 9 // 10],
                            minimum=values[0], maximum=values[-1])
            assert expected == summary[metric][name], (phase, metric, name)
    audit = [json.loads(line) for line in (directory / 'egress.jsonl').read_text().splitlines()]
    assert any(row['kind'] == 'collector-ready' for row in audit)
    for row in audit:
        if row['kind'] == 'connect':
            connections += 1
            assert row['allowed'] and ipaddress.ip_address(row['address']).is_loopback

assert combined == [json.loads(line) for line in (root / 'measurements.jsonl').read_text().splitlines()]
for row in [json.loads(line) for line in (root / 'profiles/egress.jsonl').read_text().splitlines()]:
    if row['kind'] == 'connect':
        connections += 1
        assert row['allowed'] and ipaddress.ip_address(row['address']).is_loopback

baseline = identities['baseline']
for phase in ('startup', 'cli-confirmation'):
    for name in ('beta', 'trunk'):
        assert identities[phase][name]['sha256'] == baseline[name]['sha256']
assert identities['fix-control']['beta']['sha256'] == baseline['trunk']['sha256']
assert identities['fix-control']['trunk']['sha256'] == identities['after-fix']['trunk']['sha256']
assert identities['after-fix']['beta']['sha256'] == baseline['beta']['sha256']
assert json.loads((root / 'baseline/beta-schema.json').read_text())['user_version'] == 26
assert json.loads((root / 'baseline/trunk-schema.json').read_text())['user_version'] == 27
calibration = json.loads((root / 'counter-calibration.json').read_text())
assert abs(calibration['native_seconds'] - calibration['process_seconds']) < .01
assert 'opened 57 databases' in (root / 'red.log').read_text()
assert '9 read-only opens' in (root / 'regression-green.log').read_text()
assert '16 passed; 0 failed' in (root / 'green.log').read_text()
cleanup = json.loads((root / 'cleanup.json').read_text())
assert all(not item['exists_after'] for item in cleanup['directories'])
assert cleanup['owned_processes_remaining'] == []
print(f'Verified {total} rows, strict A/B ordering, summaries, binary identities, '
      f'{connections} loopback-only connects, red/green checks and recorded cleanup.')
