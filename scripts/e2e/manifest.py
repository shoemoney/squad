"""Frozen verdict inputs. Collection never upgrades old observations to new contracts."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
CANDIDATE_FIELDS = ('binarySha256', 'binaryVersion', 'sourceCommit', 'sourceCommitOrigin')


def checksum(path):
    value = hashlib.sha256()
    with Path(path).open('rb') as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b''):
            value.update(chunk)
    return value.hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':')).encode()


def package_files(root=ROOT):
    package = root / 'scripts/e2e'
    return {path.relative_to(root).as_posix(): checksum(path)
            for path in sorted(package.rglob('*'))
            if path.is_file() and '__pycache__' not in path.parts
            and path.suffix != '.pyc' and not path.name.startswith('.env')}


def input_files(root=ROOT):
    # inventory.derive reads production Rust, including files newly added to the
    # source tree. Fixture source/data are pinned as well as the executed helper.
    paths = set((root / 'crates').glob('*/src/**/*.rs'))
    paths.update((root / 'crates').glob('*/migrations/*.sql'))
    for directory in ('crates/squad-cli/examples', 'crates/squad-cli/tests/support',
                      'crates/squad-core/tests/fixtures', 'docs/review-kit'):
        paths.update(path for path in (root / directory).rglob('*') if path.is_file())
    paths.update(root / name for name in ('Cargo.toml', 'Cargo.lock') if (root / name).is_file())
    files = package_files(root)
    for path in sorted(paths):
        if '__pycache__' not in path.parts and path.suffix != '.pyc' and not path.name.startswith('.env'):
            files[path.relative_to(root).as_posix()] = checksum(path)
    return dict(sorted(files.items()))


def external_file(path, allow_missing=False):
    path = Path(path).resolve()
    return dict(path=str(path), sha256=None if allow_missing and not path.is_file() else checksum(path))


def checkout(root):
    try:
        status = subprocess.run(['git', '-C', str(root), 'status', '--porcelain'], capture_output=True, timeout=10)
        commit = subprocess.run(['git', '-C', str(root), 'rev-parse', 'HEAD'], capture_output=True, text=True, timeout=10)
    except (OSError, subprocess.SubprocessError):
        return dict(commit=None, statusPorcelainEmpty=None, statusPorcelainSha256=None)
    return dict(commit=commit.stdout.strip() if commit.returncode == 0 else None,
                statusPorcelainEmpty=not status.stdout if status.returncode == 0 else None,
                statusPorcelainSha256=hashlib.sha256(status.stdout).hexdigest() if status.returncode == 0 else None)


def contract_hash(contract):
    return hashlib.sha256(canonical(contract)).hexdigest()


def capture(identity, fixture, registry, coverage, exclusions, root=ROOT, imported_package=None,
            external_paths=()):
    files = input_files(root)
    if imported_package is not None:
        assert imported_package == package_files(root), 'driver package changed after import; start a fresh run'
    contract = dict(schemaVersion=1, files=files,
                    registry=json.loads(json.dumps(registry)), coverage=dict(coverage),
                    notApplicable=dict(exclusions),
                    fixture=external_file(fixture) if fixture else None,
                    externalFiles=[external_file(path, allow_missing=True) for path in external_paths],
                    candidate={key: identity.get(key) for key in CANDIDATE_FIELDS})
    assert files == input_files(root), 'verdict inputs changed while capturing the manifest'
    return dict(contract=contract, contractSha256=contract_hash(contract),
                provenance=dict(driverCheckout=checkout(root), pythonVersion=sys.version,
                                candidateBuild=dict(performedByRunner=False,
                                                    sourceCleanliness='not attested',
                                                    identityBasis='provided binary hash and version; embedded commit is informational')))


def validate(manifest, identity, registry, coverage, exclusions, root=ROOT):
    assert isinstance(manifest, dict) and 'contract' in manifest, 'run has no verdict-input manifest'
    contract = manifest['contract']
    assert contract.get('schemaVersion') == 1, 'unsupported run manifest version'
    assert manifest.get('contractSha256') == contract_hash(contract), 'run manifest checksum mismatch'
    expected = {key: identity.get(key) for key in CANDIDATE_FIELDS}
    assert contract['candidate'] == expected, 'run manifest candidate identity differs'
    current = input_files(root)
    if current != contract['files']:
        changed = sorted(key for key in set(current) | set(contract['files'])
                         if current.get(key) != contract['files'].get(key))
        raise AssertionError('run manifest files changed: ' + ', '.join(changed))
    assert registry == contract['registry'], 'feature registry differs from the run manifest'
    assert coverage == contract['coverage'], 'coverage mapping differs from the run manifest'
    assert exclusions == contract['notApplicable'], 'platform exclusions differ from the run manifest'
    for descriptor in [contract['fixture']] + contract['externalFiles']:
        if descriptor:
            path = Path(descriptor['path'])
            matches = (not path.is_file() if descriptor['sha256'] is None else
                       path.is_file() and checksum(path) == descriptor['sha256'])
            assert matches, 'run manifest fixture/runner changed or missing: ' + str(path)
    return contract


def recorded_mapping(manifest, feature_id, case=None):
    contract = manifest['contract']
    assert any(row['id'] == feature_id for row in contract['registry']), 'feature did not exist in the run manifest: ' + feature_id
    assert feature_id in contract['coverage'], 'feature mapping did not exist in the run manifest: ' + feature_id
    recorded = contract['coverage'][feature_id]
    assert case is None or case == recorded, 'feature mapping differs from the run manifest: ' + feature_id
    return recorded
