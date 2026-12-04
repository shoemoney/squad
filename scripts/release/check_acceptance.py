"""Publication requires current-run native acceptance of these exact archives."""

def require(condition, message):
    if not condition:
        raise RuntimeError(message)
import argparse
import collections
import hashlib
import io
import json
import os
import re
from pathlib import Path
import subprocess
import tarfile
import tempfile
from archive_snapshot import ArchiveSnapshot
from prepare_inventory import prepare
from verify_release import SUITES, unique_object, development_identity, check_inventory_manifest
TARGETS = {'aarch64-apple-darwin': 'Darwin/arm64', 'x86_64-unknown-linux-gnu': 'Linux/x86_64'}

REQUIRED_CHECKS = {'sources', 'checksum', 'archive-integrity', 'installer-archive-use', 'packaged-cli-inventory', 'install', 'version', 'help', 'doctor', 'first-screen', 'terminal-restoration', 'offline-saved-result', 'migration-fixture', 'cli-platform-contracts', 'binary-integrity-cli', 'binary-integrity-tui', 'binary-integrity-mcp-data', 'uninstall'}

def validate_summary(summary, tag, commit, policy, archive_sha, binary_sha, version, run_id=None, run_attempt=None):
    run_id = os.environ.get('GITHUB_RUN_ID') if run_id is None else run_id
    run_attempt = os.environ.get('GITHUB_RUN_ATTEMPT') if run_attempt is None else run_attempt
    require(all(isinstance(value, str) and re.fullmatch(r'[1-9][0-9]*', value) for value in (run_id, run_attempt)), 'expected workflow run/attempt required')
    require(summary.get('workflow_run') == {'id': run_id, 'attempt': run_attempt}, 'acceptance belongs to a different workflow run/attempt')
    require(summary.get('verdict') == 'CANDIDATE_PASS', 'not strict candidate acceptance')
    require(summary.get('publication_candidate') is True and summary.get('rehearsal') is False, 'wrong verifier mode')
    require(summary.get('relaxations') == [], 'relaxed acceptance is forbidden')
    require(summary.get('tag') == tag and summary.get('release_tag_commit') == commit, 'wrong candidate/tag')
    target = summary.get('release_target')
    require(target in TARGETS, 'unsupported acceptance target')
    require(summary.get('method') == 'installer', 'required installer acceptance absent')
    require(summary.get('archive_sha256') == archive_sha and summary.get('binary_sha256') == binary_sha, 'accepted bytes differ')
    require(summary.get('installer_archive_sha256') == summary.get('archive_sha256_after') == archive_sha,
            'install-time or final archive measurement differs')
    require(summary.get('installed_version') == version, 'accepted version differs')
    require(version.endswith(f'; target {target})'), 'accepted embedded target differs')
    development_identity(version, commit, tag)
    checks = summary.get('checks', {})
    require(REQUIRED_CHECKS <= set(checks), 'mandatory acceptance check missing')
    require(checks['installer-archive-use'].get('detail') == archive_sha, 'installer archive receipt digest differs')
    require(checks and all((c.get('status') == 'PASS' for c in checks.values())), 'required check did not pass')
    suites = summary.get('suites', {})
    require(set(suites) == set(SUITES), 'required suite missing/extra')
    for owner, suite in suites.items():
        expected = policy[owner]
        rows = suite.get('rows', {})
        require(suite.get('status') == 'PASS' and suite.get('exit_code') == 0 and (suite.get('development_exit_code') in (None, 0)), 'nonpassing suite/runner')
        require(suite.get('expected_row_count') == len(expected) and set(expected) <= set(rows), 'row denominator changed')
        require(any((rows[k].get('status') == 'PASS' for k in expected)), 'zero executed product passes')
        product = collections.Counter((rows[k].get('status') for k in expected))
        require(dict(product) == suite.get('product_counts'), 'product counts differ')
        for identifier, row in rows.items():
            original = identifier.removeprefix('development::')
            require(original in expected, 'unexpected observation')
            status = row.get('status')
            if status == 'NOT_APPLICABLE':
                reason = expected[original].get('not_applicable', {}).get(TARGETS[target])
                require(reason and row.get('reason') == reason, 'unapproved platform exemption')
            else:
                require(status == 'PASS', 'failed/skipped/unrun observation')
                execution = row.get('execution', {})
                role = 'development' if identifier.startswith('development::') else expected[original]['execution']
                require(execution.get('role') == role and execution.get('source_commit') == commit, 'wrong execution build/source')
                if role == 'shipping':
                    require(execution.get('sha256') == binary_sha, 'wrong shipping binary')
                elif not identifier.startswith('development::'):
                    require(row.get('shipping_observation', {}).get('status') in ('PASS', 'NEEDS_DEV_BUILD'), 'shipping nonpass erased')
                    counterpart = expected[original].get('shipping_counterpart')
                    require(counterpart in rows and rows[counterpart].get('status') == 'PASS', 'shipping counterpart absent')
    return target

def check(reports, artifacts, tag, commit, root, run_id=None, run_attempt=None):
    require(subprocess.check_output(['git', '-C', str(root), 'rev-parse', 'HEAD'], text=True).strip() == commit, 'controller checkout differs from candidate')
    require(subprocess.check_output(['git', '-C', str(root), 'rev-parse', tag + '^{commit}'], text=True).strip() == commit, 'tag differs from candidate')
    policy = json.loads((root / 'scripts/release/row-policy.json').read_text(), object_pairs_hook=unique_object)
    files = list(reports.rglob('summary.json'))
    require(len(files) == len(TARGETS), 'exactly two platform summaries required')
    seen = set()
    with tempfile.TemporaryDirectory(prefix='squad-publish-proof-') as directory:
        expected = prepare(root, Path(directory) / 'FEATURES.md')
        for report in files:
            summary = json.loads(report.read_text(), object_pairs_hook=unique_object)
            target = summary.get('release_target')
            require(target in TARGETS and target not in seen, 'missing/duplicate platform proof')
            archive = artifacts / ('squad-cli-' + target + '.tar.xz')
            snapshot = ArchiveSnapshot(archive)
            archive_sha = snapshot.sha256
            with tarfile.open(fileobj=io.BytesIO(snapshot.body), mode='r:xz') as package:
                names = [member.name for member in package.getmembers()]
                require(len(names) == len(set(names)), 'duplicate archive members')
                prefix = 'squad-cli-' + target + '/'
                member = package.getmember(prefix + 'squad')
                require(member.isfile(), 'binary is not regular')
                binary = package.extractfile(member).read()
                pin = json.loads(package.extractfile(prefix + 'cli-inventory.json').read(), object_pairs_hook=unique_object)
            binary_sha = hashlib.sha256(binary).hexdigest()
            version = summary.get('installed_version')
            observed = Path(directory) / 'observed-squad'
            observed.write_bytes(binary)
            check_inventory_manifest(pin, expected, observed, version, target)
            validate_summary(summary, tag, commit, policy, archive_sha, binary_sha, version, run_id, run_attempt)
            snapshot.recheck()
            seen.add(target)
    require(seen == set(TARGETS), 'platform acceptance missing')
if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--reports-dir', type=Path, required=True)
    parser.add_argument('--artifacts-dir', type=Path, required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--commit', required=True)
    parser.add_argument('--run-id', required=True)
    parser.add_argument('--run-attempt', required=True)
    parser.add_argument('--root', type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args()
    try:
        check(args.reports_dir, args.artifacts_dir, args.tag, args.commit, args.root.resolve(), args.run_id, args.run_attempt)
        print('Both native platform acceptance reports bind the exact candidate archives; publication permitted.')
    except Exception as error:
        parser.exit(1, 'Publication refused: ' + str(error) + '\n')
