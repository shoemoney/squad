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
parser.add_argument('--serial-first',action='store_true',help='batch existing exclusive gate cases before other seeded priorities')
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
    exclusive = any(word in binaries[binary]['binary-name'] for word in ('pty','release','onramp','sessions')) or name in {
        'squad-cli::mcp$modes_grill_preserves_native_ten_round_limit',
        'squad-core::tournament_workflows$peer_below_quorum_is_labelled_as_judge_fallback',
        'squad-core::tournament_workflows$peer_tied_judge_unavailable_uses_roster_and_records_rule',
        'squad-core::tournament_workflows$tournament_judge_exhaustion_replays_once_and_preserves_failed_evidence',
        'squad-tui::now_what_workflows$offline_each_menu_option_chains_saves_and_uses_fresh_provider_context',
        'squad-tui::now_what_workflows$realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts',
    }
    priority = rng.randrange(1,101) if args.serial_first and exclusive else rng.randrange(-100,1) if args.serial_first else rng.randrange(-100,101)
    priorities[name] = priority
    expression = f'binary_id(={binary}) & test(={test})'
    config += f'\n[[profile.ci.overrides]]\nfilter = {json.dumps(expression)}\npriority = {priority}\n'
args.output.write_text(config)
args.manifest.write_text(json.dumps({'seed': args.seed, 'serial_first': args.serial_first, 'priorities': priorities}, indent=2)+'\n')
print(f'Assigned seeded priorities to {len(names)} listed tests (ties use nextest ordering).')
