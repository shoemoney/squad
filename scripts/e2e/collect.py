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


def digest(path):
    value = hashlib.sha256()
    with Path(path).open('rb') as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b''):
            value.update(chunk)
    return value.hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('results', nargs='+', type=Path)
    parser.add_argument('--output', required=True, type=Path)
    args = parser.parse_args()
    runs, tests, binaries = [], {}, set()
    for path in args.results:
        result = json.loads(path.read_text())
        binaries.add(result['binary'])
        runs.append(dict(input=path.name, sha256=digest(path), result=result))
        tests.update(result['tests'])
    assert len(binaries) == 1, 'results came from different executable paths'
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
    binary = next(iter(binaries))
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
    summary = dict(binary=binary, binarySha256=digest(binary),
                   evidence=archive.name, evidenceSha256=digest(archive),
                   counts=counts, tests=compact_tests, features=features)
    (args.output / 'cli-results.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(dict(tests=dict(collections.Counter(r['status'] for r in tests.values())),
                          features=counts), indent=2))
    return int(any(r['status'] != 'PASS' for r in tests.values()) or counts.get('GAP', 0) > 0)


if __name__ == '__main__':
    sys.exit(main())
