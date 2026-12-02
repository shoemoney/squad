#!/usr/bin/env python3
"""Write checkable gate totals and source provenance from persisted logs."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import re

root = Path(__file__).resolve().parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('kind', choices=('cargo', 'nextest'))
args = parser.parse_args()
name = 'full-gate' if args.kind == 'cargo' else 'nextest'
status = int((root / (name+'.exit')).read_text())
assert status == 0, (name, status)
text = (root / (name+'.log')).read_text()
source = (root/'gate-source.txt').read_text().strip()
if args.kind == 'cargo':
    section = ''
    groups = defaultdict(list)
    for line in text.splitlines():
        if re.match(r'^\s*(Running|Doc-tests) ', line):
            section = line.strip()
        match = re.search(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored', line)
        if match:
            assert section
            groups[section].append(tuple(map(int, match.groups())))
    rows = [row for values in groups.values() for row in values]
    result = dict(zip(('passed', 'failed', 'ignored'), map(sum, zip(*rows))))
    result.update(summaries=len(rows), distinct_tests_passed=sum(values[-1][0] for values in groups.values()),
                  subprocess_extra_passes=sum(row[0] for values in groups.values() for row in values[:-1]),
                  subprocess_targets=[key for key, values in groups.items() if len(values)>1])
else:
    match = re.search(r'Summary \[([\d.]+)s\] (\d+) tests run: (\d+) passed, (\d+) skipped', text)
    assert match
    result = dict(seconds=float(match[1]), tests_run=int(match[2]), passed=int(match[3]), failed=0, skipped=int(match[4]))
result.update(exit=status, source_commit=source)
(root/(name+'.json')).write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps(result))
