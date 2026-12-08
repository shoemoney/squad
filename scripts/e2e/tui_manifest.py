"""Canonical release-journey inputs shared by the runner and collector.

The file set is intentionally bounded to the harness trees and inventory's own
source-lock domain. Enumerating those trees binds additions as well as edits and
deletions; it does not fingerprint unrelated workspace implementation code.
"""
import hashlib
from pathlib import Path

import tui_inventory

ROOT = Path(__file__).resolve().parents[2]
SUFFIXES = {'.py', '.json', '.sh', '.md'}


def suite_manifest():
    registry = tui_inventory.inventory()
    identifiers = [row['id'] for row in registry]
    if len(set(identifiers)) != len(identifiers):
        raise ValueError('Duplicate feature ID in registry')
    paths = {path for directory in ('scripts/e2e', 'scripts/review-kit')
             for path in (ROOT / directory).rglob('*')
             if path.is_file() and path.suffix in SUFFIXES}
    paths.update(ROOT / path for path in
                 ('scripts/e2e/tui.py', 'docs/e2e/features-tui.md',
                  'docs/e2e/tui-source-lock.json'))
    hashes = {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()
              for path in sorted(paths)}
    return dict(
        suite_manifest_version=1,
        suite_files_sha256=hashes,
        driver_sha256=hashes['scripts/e2e/tui.py'],
        inventory_sha256=hashes['docs/e2e/features-tui.md'],
        inventory_source_sha256=tui_inventory.lock(),
        feature_registry=registry,
    )


def verify_suite(manifest, current):
    for key, expected in current.items():
        if key not in manifest or manifest[key] != expected:
            raise ValueError('Missing or stale suite manifest: ' + key)


def feature_results(registry, journeys):
    """Project observations through the registry frozen before execution."""
    features = []
    for feature in registry:
        evidence = [row for row in journeys if feature['id'] in row['feature_ids']]
        status = 'GAP' if feature['test'] == 'GAP' else 'NOT_RUN'
        if evidence and feature['test'] != 'GAP':
            statuses = {row['status'] for row in evidence}
            status = ('PASS' if statuses == {'PASS'} else
                      'NEEDS_DEV_BUILD' if statuses <= {'PASS', 'NEEDS_DEV_BUILD'} else
                      'XFAIL' if statuses == {'XFAIL'} else 'FAIL')
        features.append(dict(feature, status=status,
                             journeys=[row['journey'] for row in evidence]))
    return features


def validate_run(run, registry, mappings=None):
    """Reject rewritten registry rows and correction remapping of observations."""
    identifiers = {row['id'] for row in registry}
    seen = set()
    observed = {}
    for row in run['journeys']:
        name, ids = row['journey'], row['feature_ids']
        if name in seen or len(ids) != len(set(ids)) or not set(ids) <= identifiers:
            raise ValueError('Duplicate journey or unknown/duplicate feature IDs: ' + name)
        if row['status'] not in {'PASS', 'FAIL', 'XFAIL', 'XPASS', 'NEEDS_DEV_BUILD'}:
            raise ValueError('Unknown journey status: ' + name)
        if mappings is not None and (name not in mappings or set(ids) != mappings[name]):
            raise ValueError('Unknown or changed journey feature mapping: ' + name)
        seen.add(name)
        observed[name] = set(ids)
    if run['features'] != feature_results(registry, run['journeys']):
        raise ValueError('Missing, unknown or changed feature rows/mappings/statuses')
    return observed
