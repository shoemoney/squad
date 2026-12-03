#!/usr/bin/env python3
"""Run every available owner against one supplied artifact, without building it."""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import inventory
from suite import candidate_binary, fixture_binary


def digest(path):
    checksum = hashlib.sha256()
    with Path(path).open('rb') as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b''):
            checksum.update(chunk)
    return checksum.hexdigest()


def run_owner(area, binary, fixture, directory, override=None):
    names = ['run-tui.sh'] if area == 'tui' else ['run-mcp-data.sh', 'run-mcp.sh']
    runner = Path(override) if override else next((inventory.HERE / n for n in names if (inventory.HERE / n).is_file()), None)
    if not runner or not runner.is_file() or not os.access(runner, os.X_OK):
        return dict(status='NEEDS_DEV_BUILD', reason='needs dev build of test support: owner runner is not available in this checkout', features=[])
    output = directory / area / 'results.json'
    env = dict(os.environ, SQUAD_BIN=binary, SQUAD_E2E_BINARY=binary,
               SQUAD_E2E_RESULTS=str(output), UV_OFFLINE='1')
    if fixture:
        env['SQUAD_E2E_FIXTURE'] = fixture
    command = [str(runner), binary]
    if area == 'tui':
        command += ['--output', str(output.parent)]
    log = directory / (area + '.log')
    try:
        result = subprocess.run(command, env=env, cwd=inventory.ROOT, capture_output=True, text=True)
    except OSError as error:
        log.write_text(str(error))
        return dict(status='NEEDS_DEV_BUILD', reason='needs dev build of test support: owner runner could not start',
                    command=command, exit=None, log=str(log), features=[])
    log.write_text(result.stdout + result.stderr)
    candidates = [output]
    candidates += [Path(p.strip()) for p in re.findall(r'^JSON(?: results)?: (.+)$', result.stdout, re.M)]
    report = next((p for p in candidates if p.is_file()), None)
    try:
        evidence = json.loads(report.read_text()) if report else {}
    except (OSError, ValueError):
        evidence = {}
    features = evidence.get('features', [])
    if not isinstance(features, list):
        features = []
    status = 'PASS' if result.returncode == 0 and features and all(f.get('status') in ('PASS', 'NOT_APPLICABLE') for f in features) else 'FAIL'
    prerequisite = ('review-state', 'ModuleNotFoundError', 'No solution found', 'pty harness', 'mock_openrouter')
    if not features and any(word in result.stdout + result.stderr for word in prerequisite):
        status = 'NEEDS_DEV_BUILD'
    if features and all(f.get('status') in ('PASS', 'NEEDS_DEV_BUILD') for f in features) and any(f.get('status') == 'NEEDS_DEV_BUILD' for f in features):
        status = 'NEEDS_DEV_BUILD'
    return dict(status=status, reason='needs dev build of owner test support or hooks' if status == 'NEEDS_DEV_BUILD' else 'see owner evidence',
                command=command, exit=result.returncode, log=str(log), result=str(report) if report else None,
                features=features, counts=dict(collections.Counter(f.get('status', 'NOT_RUN') for f in features)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', nargs='?')
    parser.add_argument('--fixture')
    parser.add_argument('--output', default=os.environ.get('SQUAD_E2E_RESULTS', 'e2e-results.json'))
    parser.add_argument('--areas', default='cli,tui,mcp-data', help='Explicit subset; omitted areas remain DELEGATED')
    args = parser.parse_args()
    binary = candidate_binary(parser, args.binary)
    fixture = fixture_binary(binary, args.fixture)
    areas = set(args.areas.split(','))
    if not areas or not areas <= {'cli', 'tui', 'mcp-data'}:
        parser.error('--areas must contain cli, tui and/or mcp-data')
    output = Path(args.output).resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix=output.stem + '-owners-', dir=output.parent))
    results = dict(binary=binary, binarySelector='SQUAD_BIN' if os.environ.get('SQUAD_BIN') else 'argument', fixture=fixture,
                   binarySha256=digest(binary), driverSha256=digest(__file__),
                   headlessDriverSha256=digest(inventory.HERE / 'suite.py'),
                   tests={}, features=[], owners={})
    if 'cli' in areas:
        cli_output = directory / 'cli.json'
        command = [sys.executable, str(inventory.HERE / 'suite.py'), binary, '--output', str(cli_output)]
        if fixture:
            command += ['--fixture', fixture]
        run = subprocess.run(command, env=dict(os.environ, SQUAD_BIN=binary), capture_output=True, text=True)
        (directory / 'cli.log').write_text(run.stdout + run.stderr)
        print(run.stdout.split('\nFEATURE ID | OWNER | RESULT')[0], flush=True)
        if not cli_output.is_file():
            raise RuntimeError('CLI runner did not produce its result: ' + run.stderr)
        results.update(json.loads(cli_output.read_text()))
        results['binarySelector'] = 'SQUAD_BIN' if os.environ.get('SQUAD_BIN') else 'argument'
        results['cliExitCode'] = run.returncode
    else:
        results['features'] = [dict(row, status='NOT_APPLICABLE' if row['id'] in inventory.NOT_APPLICABLE else 'DELEGATED',
                                    reason=inventory.NOT_APPLICABLE.get(row['id'], 'excluded by explicit --areas')) for row in inventory.derive()]
    for area, variable in [('tui', 'SQUAD_E2E_TUI_RUNNER'), ('mcp-data', 'SQUAD_E2E_MCP_DATA_RUNNER')]:
        if area not in areas:
            continue
        owner = run_owner(area, binary, fixture, directory, os.environ.get(variable))
        results['owners'][area] = owner
        print(area + ': ' + owner['status'] + ' ' + json.dumps(owner.get('counts', {})), flush=True)
        for row in results['features']:
            if row['area'] == area:
                row.update(status='DELEGATED' if owner['status'] == 'PASS' else owner['status'], reason=owner['reason'], ownerResult=owner.get('result'))
    results['counts'] = dict(collections.Counter(row['status'] for row in results['features']))
    results['requestedAreas'] = sorted(areas)
    results['needsDevBuild'] = results['counts'].get('NEEDS_DEV_BUILD', 0)
    results['ownerNeedsDevBuild'] = sum(o.get('counts', {}).get('NEEDS_DEV_BUILD', 0) for o in results['owners'].values())
    output.write_text(json.dumps(results, indent=2) + '\n')
    print('FEATURE ID | OWNER | RESULT')
    for row in results['features']:
        print(row['id'] + ' | ' + row['area'] + ' | ' + row['status'])
    for area, owner in results['owners'].items():
        for row in owner['features']:
            print(str(row.get('id', row.get('feature', 'unknown'))) + ' | ' + area + ' | ' + row.get('status', 'NOT_RUN'))
    print('Feature counts: ' + json.dumps(results['counts'], sort_keys=True))
    print('needs dev build: ' + str(results['needsDevBuild']))
    print('JSON results: ' + str(output))
    failures = {'FAIL', 'GAP', 'NOT_RUN', 'NEEDS_DEV_BUILD', 'XFAIL', 'XPASS'}
    return int(results.get('cliExitCode', 0) != 0 or any(row['status'] in failures for row in results['features']) or any(o['status'] != 'PASS' for o in results['owners'].values()))


if __name__ == '__main__':
    sys.exit(main())
