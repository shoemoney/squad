#!/usr/bin/env python3
import json,statistics,math,ipaddress
from pathlib import Path
root=Path(__file__).resolve().parent
n=0;connections=0
for raw in root.rglob('raw.jsonl'):
 if not raw.with_name('summary.json').exists():continue # interrupted cohorts retained but excluded
 rows=[json.loads(l) for l in raw.read_text().splitlines()];groups={}
 for r in rows:
  assert math.isfinite(r['value']) and r['value']>=0
  groups.setdefault(r['metric'],[]).append(r)
  if 'samples' in r:assert len(r['samples'])==20
 for metric,rs in groups.items():
  names=['trunk'] if metric=='store_upgrade_ms' else ['beta','trunk']
  assert [(r['run'],r['build']) for r in rs]==[(i,b) for i in range(20) for b in names],(raw,metric)
  summary=json.loads(raw.with_name('summary.json').read_text())[metric]
  for b in names:assert summary[b]['median']==statistics.median(r['value'] for r in rs if r['build']==b)
 n+=len(rows)
 for line in raw.with_name('egress.jsonl').read_text().splitlines():
  r=json.loads(line)
  if r['kind']=='connect':connections+=1;assert r['allowed'] and ipaddress.ip_address(r['address']).is_loopback
assert (root/'updated-five/summary.json').exists()
assert not (root/'quiet-five/summary.json').exists() # gated qualification did not complete
for c in root.rglob('cleanup.json'):
 if c.parent==root:continue # superseded intermediate retention record
 assert not any(json.loads(c.read_text()).values()),c
assert not any(json.loads((root/'final-cleanup.json').read_text()).values())
assert '17 passed; 0 failed' in (root/'session-tests.log').read_text()
print(f'Verified second pass: {n} paired rows, {connections} loopback connects, 17 session tests, final cleanup.')
