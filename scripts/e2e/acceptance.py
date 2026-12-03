"""Fail-closed result acceptance; candidate identity and exact registry are mandatory."""
from collections import Counter

from artifact import identity_key
from manifest import recorded_mapping, validate as validate_manifest
import inventory
import json


def validate_report(result, required, identity, fixture=None, manifest=None):
    if result.get('runValid') is not True:
        raise AssertionError('owner run was invalidated or has no run validation')
    if identity_key(result) != identity_key(identity):
        raise AssertionError('owner result is bound to a different candidate hash, version or source commit')
    if not identity.get('sourceCommit'):
        raise AssertionError('candidate source commit is unavailable; final green is not possible')
    rows = result.get('masterFeatures', result.get('features', []))
    expected = {r['id'] for r in required}
    counts = Counter(r.get('id') for r in rows)
    missing = expected - counts.keys()
    extra = counts.keys() - expected
    duplicates = {key for key, count in counts.items() if count != 1}
    if missing or extra or duplicates:
        raise AssertionError(f'feature registry mismatch: missing={sorted(missing)}, extra={sorted(extra)}, duplicates={sorted(duplicates)}')
    observed_manifest = result.get('manifest')
    validate_manifest(observed_manifest, identity, inventory.derive(),
                      json.loads((inventory.HERE / 'coverage.json').read_text()), inventory.NOT_APPLICABLE)
    if manifest:
        assert observed_manifest['contractSha256'] == manifest['contractSha256'], 'owner used different verdict inputs'
    tests = result.get('tests', {})
    journeys = {r.get('journey'): r for r in result.get('journeys', [])}
    for row in rows:
        if row.get('status') != 'PASS':
            continue
        if row['area'] == 'cli':
            assert row.get('test') == recorded_mapping(observed_manifest, row['id']), 'CLI feature is not bound to its recorded case'
        test = tests.get(row.get('test'), {})
        commands = test.get('commands', [])
        process_proof = test.get('status') == 'PASS' and commands and all(
            c.get('binarySha256') == identity['binarySha256'] and c.get('exit') is not None for c in commands)
        names = row.get('journeys', [])
        journey_proof = names and all(
            journeys.get(n, {}).get('status') == 'PASS' and
            journeys[n].get('binarySha256') == identity['binarySha256'] and
            journeys[n].get('observations') for n in names)
        if not process_proof and (row['area'] == 'cli' or not journey_proof):
            raise AssertionError('PASS row has no executed, candidate-bound test observation: ' + row['id'])
    if fixture:
        observed = result.get('fixtureIdentity', {})
        if observed != fixture:
            raise AssertionError('explicit SQUAD_E2E_FIXTURE was not used or attested by the owner')
    return rows


def final_green(rows, required, exclusions):
    expected = {r['id'] for r in required}
    counts = Counter(r.get('id') for r in rows)
    if set(counts) != expected or any(n != 1 for n in counts.values()):
        return False
    for row in rows:
        if row['id'] in exclusions:
            if row['status'] != 'NOT_APPLICABLE' or not row.get('reason'):
                return False
        elif row['status'] != 'PASS':
            return False
    return True


def aggregate_green(result, rows, required, exclusions):
    return bool(result.get('identityValid') and not result.get('acceptanceErrors') and
                result.get('cliExitCode', 0) == 0 and
                all(owner.get('status') == 'PASS' and owner.get('exit') == 0
                    for owner in result.get('owners', {}).values()) and
                final_green(rows, required, exclusions))
