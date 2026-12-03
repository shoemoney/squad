#!/usr/bin/env python3
"""Check retained nextest event ordering for exclusive real-time test coverage."""
import argparse
import gzip
import json
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument('results', type=Path)
parser.add_argument('--inventory', type=Path, required=True)
parser.add_argument('--serial-tests', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
args = parser.parse_args()
with gzip.open(args.inventory, 'rt') as source:
    inventory = json.load(source)
def names(ignored):
    return {label+'$'+name
            for identity, suite in inventory['rust-suites'].items()
            for name, case in suite['testcases'].items() if case['ignored'] == ignored
            for label in (identity, identity.split('::', 1)[0]+'::'+suite['binary-name'])}

enabled = names(False)
ignored = names(True)

serial = set(json.loads(args.serial_tests.read_text()))
assert serial <= enabled, serial-enabled
active = set()
peak = 0
violations = []
unknown = set()
observed = set()
with gzip.open(args.results, 'rt') as source:
    for number, line in enumerate(source, 1):
        item = json.loads(line)
        name = item.get('name')
        if item.get('type') != 'test':
            continue
        if name not in enabled:
            if name not in ignored:
                unknown.add(name)
            continue
        if item['event'] == 'started':
            if (name in serial and active) or active & serial:
                violations.append(dict(line=number, starting=name, active=sorted(active)))
            active.add(name)
            peak = max(peak, len(active))
            if name in serial:
                observed.add(name)
        elif item['event'] in ('ok', 'failed', 'ignored'):
            active.discard(name)
result = dict(max_concurrent_enabled_tests=peak, serial_tests_observed=len(observed), expected_serial_tests=len(serial),
              overlap_violations=violations, unfinished_enabled_tests=sorted(active), unknown_inventory_tests=sorted(unknown))
args.output.write_text(json.dumps(result, indent=2)+'\n')
print(json.dumps({**result, 'overlap_violations': len(violations)}))
assert not violations and not active and not unknown, 'exclusive scheduling was not preserved'
assert observed == serial, 'not all serialized tests ran'
