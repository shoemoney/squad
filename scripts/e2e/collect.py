#!/usr/bin/env python3
"""Archive complete runner outputs and focused reruns without discarding evidence."""
import argparse
import collections
import gzip
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile

sys.dont_write_bytecode = True
sys.pycache_prefix = str(Path(tempfile.gettempdir()) / f'squad-e2e-source-{os.getpid()}')
from manifest import package_files, recorded_mapping, validate as validate_manifest
IMPORTED_PACKAGE = package_files()
import inventory
from artifact import digest, identity_key


def pinned_identity(results):
    keys = {identity_key(result) for result in results}
    assert len(keys) == 1, 'cannot combine different candidate hashes, versions or source commits'
    key = next(iter(keys))
    assert key[2], 'candidate source commit is unavailable'
    assert IMPORTED_PACKAGE == package_files(), 'collector driver package changed after import'
    registry = inventory.derive()
    coverage = json.loads((inventory.HERE / 'coverage.json').read_text())
    for result in results:
        contract = validate_manifest(result.get('manifest'), result.get('identity', result),
                                     registry, coverage, inventory.NOT_APPLICABLE)
        assert result.get('runValid') is True, 'run was invalidated or lacks start-of-run validation'
        for row in contract['registry']:
            if row['area'] == 'cli' and row['id'] not in contract['notApplicable']:
                recorded_mapping(result['manifest'], row['id'])
        for test in result['tests'].values():
            if test['status'] == 'PASS':
                assert test['commands'], 'passing case has no candidate process observations'
            for command in test['commands']:
                assert command.get('binarySha256') == key[0], 'command is not bound to the candidate hash'
        original = result.get('identity', result)['binary']
        if Path(original).exists():
            assert digest(original) == key[0], 'candidate changed after execution; collection refused'
    assert len({result['manifest']['contractSha256'] for result in results}) == 1, 'cannot combine different verdict-input manifests'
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
    identity = pinned_identity([run['result'] for run in runs])
    manifest = runs[0]['result']['manifest']
    contract = manifest['contract']
    for run in runs:
        tests.update(run['result']['tests'])
    features = []
    for row in contract['registry']:
        reason = contract['notApplicable'].get(row['id'])
        test = recorded_mapping(manifest, row['id']) if row['area'] == 'cli' and not reason else None
        status = 'DELEGATED' if row['area'] != 'cli' else tests.get(test, {}).get('status', 'GAP')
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
                   manifest=manifest,
                   evidence=archive.name, evidenceSha256=digest(archive),
                   counts=counts, tests=compact_tests, features=features)
    (args.output / 'cli-results.json').write_text(json.dumps(summary, indent=2) + '\n')
    print(json.dumps(dict(tests=dict(collections.Counter(r['status'] for r in tests.values())),
                          features=counts), indent=2))
    return int(any(r['status'] != 'PASS' for r in tests.values()) or counts.get('GAP', 0) > 0)


if __name__ == '__main__':
    sys.exit(main())
