#!/usr/bin/env python3
"""Archive complete runner outputs and focused reruns without discarding evidence."""
import argparse
import collections
import gzip
import hashlib
import json
from pathlib import Path
import sys

import inventory
from artifact import digest, identity_key


def pinned_identity(results):
    keys = {identity_key(result) for result in results}
    assert len(keys) == 1, 'cannot combine different candidate hashes, versions or source commits'
    key = next(iter(keys))
    assert key[2], 'candidate source commit is unavailable'
    driver_hashes = {result.get('headlessDriverSha256') for result in results}
    assert driver_hashes == {digest(inventory.HERE / 'suite.py')}, 'cannot combine stale or different headless assertion code'
    for result in results:
        assert result.get('runValid') is True, 'run was invalidated or lacks start-of-run validation'
        for test in result['tests'].values():
            if test['status'] == 'PASS':
                assert test['commands'], 'passing case has no candidate process observations'
            for command in test['commands']:
                assert command.get('binarySha256') == key[0], 'command is not bound to the candidate hash'
        original = result.get('identity', result)['binary']
        if Path(original).exists():
            assert digest(original) == key[0], 'candidate changed after execution; collection refused'
    return dict(results[0].get('identity', results[0]))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('results', nargs='+', type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    runs, tests = [], {}
    for path in args.results:
        result = json.loads(path.read_text())
        runs.append(dict(input=path.name, sha256=digest(path), result=result))
        tests.update(result['tests'])
    identity = pinned_identity([run['result'] for run in runs])
    coverage = json.loads((inventory.HERE / 'coverage.json').read_text())
    features = []
    for row in inventory.derive():
        test = coverage.get(row['id'])
        status = 'DELEGATED' if row['area'] != 'cli' else tests.get(test, {}).get('status', 'GAP')
        reason = inventory.NOT_APPLICABLE.get(row['id'])
        if reason:
            status = 'NOT_APPLICABLE'
        features.append(dict(row, test=test, status=status, reason=reason))
    args.output.mkdir(parents=True, exist_ok=True)
    archive = args.output / 'cli-process-evidence.json.gz'
    archive.write_bytes(gzip.compress(json.dumps(dict(runs=runs), indent=2).encode(), mtime=0))
    compact_tests = {}
    for name, result in tests.items():
        commands = []
        for command in result['commands']:
            compact = {key: value for key, value in command.items() if key not in ('stdout', 'stderr')}
            for channel in ('stdout', 'stderr'):
                body = command[channel].encode()
                compact[channel + 'Bytes'] = len(body)
                compact[channel + 'Sha256'] = hashlib.sha256(body).hexdigest()
            commands.append(compact)
        compact_tests[name] = dict(result, commands=commands)
    counts = dict(collections.Counter(row['status'] for row in features))
    summary = dict(identity, identity=identity, scope='cli',
                   evidence=archive.name, evidenceSha256=digest(archive),
                   counts=counts, tests=compact_tests, features=features)
    (args.output / 'cli-results.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(dict(tests=dict(collections.Counter(r['status'] for r in tests.values())),
                          features=counts), indent=2))
    return int(any(r['status'] != 'PASS' for r in tests.values()) or counts.get('GAP', 0) > 0)


if __name__ == '__main__':
    sys.exit(main())
