#!/usr/bin/env python3
"""Fail-closed, artifact-bound orchestration for the complete feature registry."""
import argparse
import collections
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.pycache_prefix = str(Path(tempfile.gettempdir()) / f'squad-e2e-source-{os.getpid()}')
from manifest import capture as capture_manifest, package_files, validate as validate_manifest
IMPORTED_PACKAGE = package_files()
import inventory
from acceptance import aggregate_green, final_green, validate_report
from artifact import Artifact, IdentityError, digest
from suite import candidate_binary, fixture_binary


def run_owner(area, artifact, fixture, directory, identity_file, manifest_file, manifest, required, override=None):
    names = ['run-tui.sh'] if area == 'tui' else ['run-mcp-data.sh', 'run-mcp.sh']
    runner = Path(override).resolve() if override else next((inventory.HERE / n for n in names if (inventory.HERE / n).is_file()), None)
    if not runner or not runner.is_file() or not os.access(runner, os.X_OK):
        return dict(status='NEEDS_DEV_BUILD', reason='needs dev build of test support: owner runner is unavailable', features=[])
    output = directory / area / 'results.json'
    registry = directory / (area + '-required.json')
    registry.write_text(json.dumps(required, indent=2) + '\n')
    env = dict(os.environ, SQUAD_BIN=artifact.execution, SQUAD_E2E_BINARY=artifact.execution,
               SQUAD_E2E_RESULTS=str(output), SQUAD_E2E_IDENTITY=str(identity_file),
               SQUAD_E2E_MANIFEST=str(manifest_file),
               SQUAD_E2E_REQUIRED_REGISTRY=str(registry), UV_OFFLINE='1')
    if fixture:
        env['SQUAD_E2E_FIXTURE'] = fixture['path']
    command = [str(runner), artifact.execution]
    if area == 'tui':
        command += ['--output', str(output.parent)]
    log = directory / (area + '.log')
    artifact.verify()
    try:
        result = subprocess.run(command, env=env, cwd=inventory.ROOT, capture_output=True, text=True)
    except OSError as error:
        log.write_text(str(error))
        return dict(status='NEEDS_DEV_BUILD', reason='owner test support could not start', command=command,
                    exit=None, log=str(log), features=[])
    artifact.verify()
    log.write_text(result.stdout + result.stderr)
    candidates = [output] + [Path(p.strip()) for p in re.findall(r'^JSON(?: results)?: (.+)$', result.stdout, re.M)]
    report = next((p for p in candidates if p.is_file()), None)
    try:
        evidence = json.loads(report.read_text()) if report else {}
    except (OSError, ValueError):
        evidence = {}
    raw_features = evidence.get('features', [])
    raw_features = raw_features if isinstance(raw_features, list) else []
    try:
        features = validate_report(evidence, required, artifact.identity, fixture, manifest)
        validated = True
        status = 'PASS' if result.returncode == 0 and final_green(features, required, inventory.NOT_APPLICABLE) else 'FAIL'
        reason = 'complete artifact-bound owner evidence' if status == 'PASS' else 'owner contains unsupported, failed, delegated or unproved rows'
        if features and all(r['status'] in ('PASS', 'NEEDS_DEV_BUILD') for r in features) and any(r['status'] == 'NEEDS_DEV_BUILD' for r in features):
            status, reason = 'NEEDS_DEV_BUILD', 'owner records explicit dev-support requirements'
    except (AssertionError, KeyError, TypeError) as error:
        validated = False
        status, reason, features = 'FAIL', str(error), raw_features
        prerequisite = ('review-state', 'ModuleNotFoundError', 'No solution found', 'pty harness', 'mock_openrouter')
        if not evidence and any(word in result.stdout + result.stderr for word in prerequisite):
            status = 'NEEDS_DEV_BUILD'
            reason = 'needs dev build of owner test support/hooks; ' + reason
        if fixture and evidence.get('fixtureIdentity') != fixture:
            reason += '; explicit SQUAD_E2E_FIXTURE was not attested as used'
    return dict(status=status, validated=validated, reason=reason, command=command, exit=result.returncode, log=str(log),
                result=str(report) if report else None, features=features,
                counts=dict(collections.Counter(f.get('status', 'NOT_RUN') for f in features)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', nargs='?')
    parser.add_argument('--fixture')
    parser.add_argument('--output', default=os.environ.get('SQUAD_E2E_RESULTS', 'e2e-results.json'))
    parser.add_argument('--areas', default='cli,tui,mcp-data', help='Diagnostic subset; omitted supported rows prevent final green')
    args = parser.parse_args()
    binary = candidate_binary(parser, args.binary)
    fixture_path = fixture_binary(binary, args.fixture)
    fixture_error = 'explicit SQUAD_E2E_FIXTURE is not an executable file' if (args.fixture or os.environ.get('SQUAD_E2E_FIXTURE')) and not fixture_path else None
    fixture = dict(path=fixture_path, sha256=digest(fixture_path)) if fixture_path else None
    areas = set(args.areas.split(','))
    if not areas or not areas <= {'cli', 'tui', 'mcp-data'}:
        parser.error('--areas must contain cli, tui and/or mcp-data')
    artifact = Artifact(binary)
    required = inventory.derive()
    coverage = json.loads((inventory.HERE / 'coverage.json').read_text())
    manifest = capture_manifest(artifact.identity, fixture_path, required, coverage, inventory.NOT_APPLICABLE,
                                imported_package=IMPORTED_PACKAGE,
                                external_paths=[os.environ[key] for key in
                                                ('SQUAD_E2E_TUI_RUNNER', 'SQUAD_E2E_MCP_DATA_RUNNER') if os.environ.get(key)])
    validate_manifest(manifest, artifact.identity, required, coverage, inventory.NOT_APPLICABLE)
    fixture = manifest['contract']['fixture']
    print('Candidate: ' + json.dumps(artifact.identity, sort_keys=True), flush=True)
    output = Path(args.output).resolve(); output.parent.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix=output.stem + '-owners-', dir=output.parent))
    identity_file = directory / 'identity.json'; identity_file.write_text(json.dumps(artifact.identity))
    manifest_file = directory / 'manifest.json'; manifest_file.write_text(json.dumps(manifest, indent=2) + '\n')
    required = manifest['contract']['registry']
    features = [dict(row, status='NOT_APPLICABLE' if row['id'] in inventory.NOT_APPLICABLE else 'DELEGATED',
                     reason=inventory.NOT_APPLICABLE.get(row['id'], 'owner evidence not yet accepted')) for row in required]
    results = dict(artifact.identity, identity=dict(artifact.identity), scope='all',
                   manifest=manifest, manifestPath=str(manifest_file),
                   binarySelector='SQUAD_BIN' if os.environ.get('SQUAD_BIN') else 'argument',
                   driverSha256=digest(__file__), headlessDriverSha256=digest(inventory.HERE / 'suite.py'),
                   fixture=fixture_path, fixtureIdentity=fixture, tests={}, owners={}, acceptanceErrors={})
    if fixture_error:
        results['acceptanceErrors']['fixture'] = fixture_error
    try:
        if 'cli' in areas:
            cli_output = directory / 'cli.json'
            command = [sys.executable, str(inventory.HERE / 'suite.py'), artifact.execution,
                       '--identity-file', str(identity_file), '--manifest-file', str(manifest_file), '--output', str(cli_output)]
            if fixture_path:
                command += ['--fixture', fixture_path]
            artifact.verify()
            run = subprocess.run(command, env=dict(os.environ, SQUAD_BIN=artifact.execution), capture_output=True, text=True)
            artifact.verify()
            (directory / 'cli.log').write_text(run.stdout + run.stderr)
            print(run.stdout.split('\nFEATURE ID | OWNER | RESULT')[0], flush=True)
            evidence = json.loads(cli_output.read_text()) if cli_output.is_file() else {}
            results.update(tests=evidence.get('tests', {}), cliExitCode=run.returncode, cliResult=str(cli_output))
            try:
                rows = validate_report(evidence, required, artifact.identity, fixture, manifest)
                accepted = {row['id']: row for row in rows if row['area'] == 'cli'}
                features = [accepted.get(row['id'], row) for row in features]
            except (AssertionError, KeyError, TypeError) as error:
                results['acceptanceErrors']['cli'] = str(error)
                for row in features:
                    if row['area'] == 'cli' and row['id'] not in inventory.NOT_APPLICABLE:
                        row.update(status='FAIL', reason=str(error))
        for area, variable in [('tui', 'SQUAD_E2E_TUI_RUNNER'), ('mcp-data', 'SQUAD_E2E_MCP_DATA_RUNNER')]:
            if area not in areas:
                continue
            registry = [r for r in required if r['area'] == area]
            owner = (dict(status='NEEDS_DEV_BUILD', reason=fixture_error, features=[]) if fixture_error else
                     run_owner(area, artifact, fixture, directory, identity_file, manifest_file, manifest,
                               registry, os.environ.get(variable)))
            results['owners'][area] = owner
            print(area + ': ' + owner['status'] + ' ' + owner['reason'], flush=True)
            if owner.get('validated'):
                accepted = {r['id']: r for r in owner['features']}
                for row in features:
                    if row['area'] == area:
                        proof = accepted[row['id']]
                        row.update(status=proof['status'], reason=proof.get('reason'), test=proof.get('test'),
                                   evidence=proof.get('evidence'), ownerResult=owner.get('result'))
            else:
                for row in features:
                    if row['area'] == area:
                        row.update(status=owner['status'], reason=owner['reason'], ownerResult=owner.get('result'))
        artifact.verify()
        validate_manifest(manifest, artifact.identity, inventory.derive(),
                          json.loads((inventory.HERE / 'coverage.json').read_text()), inventory.NOT_APPLICABLE)
    except IdentityError as error:
        results['acceptanceErrors']['identity'] = str(error)
        for row in features:
            if row['id'] not in inventory.NOT_APPLICABLE:
                row.update(status='FAIL', reason=str(error))
    except (AssertionError, OSError, KeyError) as error:
        results['acceptanceErrors']['manifest'] = str(error)
        for row in features:
            if row['id'] not in inventory.NOT_APPLICABLE:
                row.update(status='FAIL', reason=str(error))
    results.update(artifact.identity, identity=dict(artifact.identity), features=features)
    results['runValid'] = not any(key in results['acceptanceErrors'] for key in ('identity', 'manifest'))
    results['counts'] = dict(collections.Counter(row['status'] for row in features))
    results['requestedAreas'] = sorted(areas)
    results['requiredFeatureIds'] = sorted(r['id'] for r in required)
    results['needsDevBuild'] = results['counts'].get('NEEDS_DEV_BUILD', 0)
    results['accepted'] = aggregate_green(results, features, required, inventory.NOT_APPLICABLE)
    output.write_text(json.dumps(results, indent=2) + '\n')
    print('FEATURE ID | OWNER | RESULT')
    for row in features:
        print(row['id'] + ' | ' + row['area'] + ' | ' + row['status'])
    print('Feature counts: ' + json.dumps(results['counts'], sort_keys=True))
    print('needs dev build: ' + str(results['needsDevBuild']))
    print('Final acceptance: ' + ('PASS' if results['accepted'] else 'FAIL'))
    print('JSON results: ' + str(output))
    artifact.close()
    return int(not results['accepted'])


if __name__ == '__main__':
    sys.exit(main())
