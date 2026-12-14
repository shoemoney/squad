#!/usr/bin/env python3
"""Prepare the exact Phase 4 synthetic cases without model calls or credentials."""
import argparse
import json
from pathlib import Path


def initialize(root):
    root = root.resolve()
    repository = Path(__file__).resolve().parents[2]
    if root.is_relative_to(repository):
        raise ValueError('Evidence must be outside the repository. Choose an external root (recommended), inspect the cases, or exit.')
    if root.exists():
        raise ValueError('Root already exists. Resume it with cli-savings-ab.py (recommended), choose a new root, or exit. Nothing was changed.')
    cases = json.loads(Path(__file__).with_name('cli-savings-p4-cases.json').read_text())
    for case in cases:
        for name in case['files']:
            if Path(name).name != name or name in ['.', '..']:
                raise ValueError('Unsafe fixture filename. Inspect the fixture (recommended), restore it from git, or exit.')
    root.mkdir(parents=True)
    state = []
    for case in cases:
        task = root / f"task-{case['pair']}"
        (task / 'repo').mkdir(parents=True)
        (task / 'idea.txt').write_text(case['idea'])
        for name, contents in case['files'].items():
            (task / 'repo' / name).write_text(contents)
        state.append({k:case[k] for k in ['pair', 'mode', 'task']} | {'firstArm':'A' if case['pair'] % 2 else 'B', 'rosterOption':'default', 'members':['gemini', 'gpt', 'grok', 'haiku', 'kimi'], 'arms':{}})
    (root / 'benchmark-state.json').write_text(json.dumps(state, indent=2) + '\n')
    config = {'musePromptCapTokens':60000, 'claudePromptCapTokens':120000, 'claudeModel':'opus', 'paidCapUsd':25, 'museTurnCap':120, 'requiredCompletePairs':10, 'modes':{'idea':4, 'feature':3, 'review':3}, 'totalCliCounterCap':140}
    (root / 'measurement-config.json').write_text(json.dumps(config, indent=2) + '\n')
    (root / 'legacy-empty').mkdir()
    (root / 'legacy-empty/benchmark-state.json').write_text('[]\n')
    return root


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', required=True, type=Path)
    args = parser.parse_args()
    try:
        root = initialize(args.root)
    except ValueError as error:
        parser.error(str(error))
    print(f'Prepared ten default-roster cases at {root}. Next: 1. Run cli-savings-ab.py with explicit budgets and billing environment (recommended); 2. Inspect task inputs; 3. Exit without model calls.')


if __name__ == '__main__':
    main()
