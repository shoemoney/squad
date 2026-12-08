#!/usr/bin/env python3
"""Randomize nextest scheduling with its supported per-test priorities."""
import argparse
import gzip
import json
from pathlib import Path
import random

parser = argparse.ArgumentParser()
parser.add_argument('results', type=Path, help='completed libtest-json-plus stream (.gz)')
parser.add_argument('--binaries', type=Path, required=True, help='nextest binaries-only metadata')
parser.add_argument('--base', type=Path, required=True)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--seed', type=int, default=1000)
parser.add_argument('--manifest', type=Path, required=True)
args = parser.parse_args()
if args.results.suffix == '.gz':
    with gzip.open(args.results, 'rt') as source:
        names = sorted({item['name'] for line in source
                        if (item := json.loads(line)).get('type') == 'test'
                        and item.get('event') == 'started'})
else:
    listing = json.loads(args.results.read_text())
    names = sorted(f'{identity}${test}' for identity, suite in listing['rust-suites'].items()
                   for test in suite['testcases'])
binaries = json.loads(args.binaries.read_text())['rust-binaries']
labels = {identity.split('::', 1)[0]+'::'+binary['binary-name']: identity
          for identity, binary in binaries.items()}
rng = random.Random(args.seed)
config = args.base.read_text()
config += f'\n# Seeded scheduling experiment: seed {args.seed}; restore base after hunt.\n'
priorities = {}
for name in names:
    binary, test = name.split('$', 1)
    binary = labels.get(binary, binary)
    assert binary in binaries, f'unknown binary {binary}'
    priority = rng.randrange(-100, 101)
    priorities[name] = priority
    expression = f'binary_id(={binary}) & test(={test})'
    config += f'\n[[profile.ci.overrides]]\nfilter = {json.dumps(expression)}\npriority = {priority}\n'
args.output.write_text(config)
args.manifest.write_text(json.dumps({'seed': args.seed, 'priorities': priorities}, indent=2)+'\n')
print(f'Assigned seeded priorities to {len(names)} listed tests (ties use nextest ordering).')
