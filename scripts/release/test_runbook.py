"""Exercise documented commands without building Squad or calling providers."""
import contextlib
import hashlib
import io
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tarfile
import tempfile
import textwrap
import unittest
from unittest.mock import patch

import yaml

from verify_release import arguments

ROOT = Path(__file__).resolve().parents[2]
OVERRIDES = (
    'SQUAD_VERIFY_FIXTURE', 'SQUAD_VERIFY_TOOLS_MANIFEST',
    'SQUAD_VERIFY_MCP_TESTS', 'SQUAD_VERIFY_PTY_HARNESS',
)


def runbook_snippet(name):
    text = (ROOT / 'docs/release/v1.0.0-runbook.md').read_text()
    start = f'<!-- {name}:start -->'
    end = f'<!-- {name}:end -->'
    if text.count(start) != 1 or text.count(end) != 1:
        raise AssertionError(f'{name} needs one marked snippet')
    snippet = text.split(start)[1].split(end)[0].strip()
    lines = snippet.splitlines()
    if len(lines) < 3 or lines[0] != '```bash' or lines[-1] != '```':
        raise AssertionError(f'{name} needs one Bash code fence')
    return '\n'.join(lines[1:-1])


def published_commands():
    return [
        shlex.split(line)
        for line in runbook_snippet('published-verification-commands').splitlines()
        if line.strip() and not line.startswith('#')
    ]


class Runbook(unittest.TestCase):
    def test_native_builds_bind_inventory_and_render_local_formula(self):
        # The only build stand-in is dist. Its build command packages the pin
        # that the real prepare_inventory command generated from this source.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in ('release', 'e2e'):
                shutil.copytree(ROOT / 'scripts' / name, root / 'scripts' / name)
            shutil.copy(ROOT / 'scripts/installer_matrix_contracts.py', root / 'scripts')
            shutil.copytree(ROOT / 'dist/homebrew', root / 'dist/homebrew')
            shutil.copy(ROOT / 'Cargo.toml', root)
            (root / 'crates').symlink_to(ROOT / 'crates', target_is_directory=True)
            commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
            git_dir = subprocess.check_output(['git', 'rev-parse', '--absolute-git-dir'], cwd=ROOT, text=True).strip()
            dist = root / 'dist-stub'
            dist.write_text(textwrap.dedent('''\
                #!/usr/bin/env python3
                import hashlib
                import json
                from pathlib import Path
                import shlex
                import sys
                import tarfile

                args = sys.argv[1:]
                if args == ['plan', '--tag', 'v1.0.0', '--output-format=json']:
                    print('{}')
                    sys.exit()
                action, tag_option, tag, artifacts, target_option, target, linkage, output = args
                assert (action, tag_option, tag, artifacts, target_option, linkage, output) == (
                    'build', '--tag', 'v1.0.0', '--artifacts=local', '--target',
                    '--print=linkage', '--output-format=json')
                pin = Path('target/release-inventory/cli-inventory.json')
                commit = json.loads(pin.read_text())['source_commit']
                prefix = 'squad-cli-' + target
                stage = Path('target/distrib') / prefix
                stage.mkdir(parents=True)
                binary = stage / 'squad'
                version = f'squad 1.0.0 (commit {commit}; built 2026-12-04T12:01:02Z; target {target})'
                binary.write_text('#!/bin/sh\\n[ "$1" = --version ] || exit 2\\nprintf "%s\\\\n" ' + shlex.quote(version) + '\\n')
                binary.chmod(0o755)
                archive = stage.with_suffix('.tar.xz')
                with tarfile.open(archive, 'w:xz') as package:
                    package.add(binary, arcname=prefix + '/squad')
                    package.add(pin, arcname=prefix + '/cli-inventory.json')
                digest = hashlib.sha256(archive.read_bytes()).hexdigest()
                sidecar = archive.with_name(archive.name + '.sha256')
                sidecar.write_text(digest + '  ' + archive.name + '\\n')
                print(json.dumps({'artifacts': {
                    archive.name: {'name': archive.name, 'kind': 'executable-zip',
                        'target_triples': [target], 'path': str(archive.resolve()),
                        'checksum': sidecar.name, 'checksums': {'sha256': digest}},
                    sidecar.name: {'name': sidecar.name, 'kind': 'checksum',
                        'target_triples': [target], 'path': str(sidecar.resolve())},
                }}))
                '''))
            dist.chmod(0o755)
            env = dict(PATH=os.environ['PATH'], HOME=directory, TMPDIR=directory, GIT_DIR=git_dir, DIST=str(dist))
            dist_dir = root / 'target/distrib'
            pin_path = root / 'target/release-inventory/cli-inventory.json'
            for host, target, scratch_var in (
                ('linux', 'x86_64-unknown-linux-gnu', 'REHEARSAL'),
                ('mac', 'aarch64-apple-darwin', 'MAC_DIST'),
            ):
                with self.subTest(host=host):
                    scratch = root / host
                    scratch.mkdir()
                    pin_path.unlink(missing_ok=True)
                    build = runbook_snippet(f'{host}-native-build')
                    identity = runbook_snippet('native-executable-identity')
                    native_env = dict(env, **{scratch_var: str(scratch)})
                    result = subprocess.run(['bash', '-c', build + '\n' + identity], cwd=root,
                                            env=native_env, text=True, capture_output=True, timeout=30)
                    self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                    source_pin = json.loads(pin_path.read_text())
                    self.assertEqual(source_pin['source_commit'], commit)
                    self.assertTrue(source_pin['ids'])
                    prefix = 'squad-cli-' + target
                    archive = dist_dir / (prefix + '.tar.xz')
                    sidecar = archive.with_name(archive.name + '.sha256')
                    archive_hash = hashlib.sha256(archive.read_bytes()).hexdigest()
                    self.assertEqual(sidecar.read_text(), f'{archive_hash}  {archive.name}\n')
                    manifest = json.loads((scratch / 'build.json').read_text())
                    self.assertEqual(manifest['artifacts'][archive.name]['checksums']['sha256'], archive_hash)
                    self.assertEqual(manifest['artifacts'][sidecar.name]['kind'], 'checksum')
                    with tarfile.open(archive, 'r:xz') as package:
                        pin = json.load(package.extractfile(prefix + '/cli-inventory.json'))
                        binary = package.extractfile(prefix + '/squad').read()
                    self.assertEqual(pin.pop('artifact'), {
                        'sha256': hashlib.sha256(binary).hexdigest(),
                        'version': f'squad 1.0.0 (commit {commit}; built 2026-12-04T12:01:02Z; target {target})',
                        'target': target,
                    })
                    self.assertEqual(pin, source_pin)
            mac_archive = dist_dir / 'squad-cli-aarch64-apple-darwin.tar.xz'
            result = subprocess.run(['bash', '-c', runbook_snippet('mac-local-formula')], cwd=root,
                                    env=env, text=True, capture_output=True, timeout=30)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            formula = (root / 'target/homebrew/squad.rb').read_text()
            self.assertIn('LOCAL REHEARSAL ONLY', formula)
            self.assertIn(mac_archive.name, formula)
            self.assertIn(hashlib.sha256(mac_archive.read_bytes()).hexdigest(), formula)
            self.assertNotIn('on_linux', formula)

    def test_native_executable_identity_rejects_mismatched_provenance(self):
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
        target = 'x86_64-unknown-linux-gnu'
        identity = runbook_snippet('native-executable-identity')
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / 'squad'
            binary.write_text('#!/bin/sh\nprintf "%s\\n" "$FIXTURE_VERSION"\n')
            binary.chmod(0o755)
            archive = Path(directory) / f'squad-cli-{target}.tar.xz'
            base_env = dict(os.environ, TMPDIR=directory, ARCHIVE=str(archive), TAG='v1.0.0', TARGET=target)
            for version, sha, date, triple in (
                ('1.0.1', commit, '2026-12-04T12:01:02Z', target),
                ('1.0.0', '0' * 40, '2026-12-04T12:01:02Z', target),
                ('1.0.0', commit, '2026-02-31T12:01:02Z', target),
                ('1.0.0', commit, '2026-12-04T12:01:02Z', 'aarch64-apple-darwin'),
            ):
                output = f'squad {version} (commit {sha}; built {date}; target {triple})'
                with tarfile.open(archive, 'w:xz') as package:
                    package.add(binary, arcname=f'squad-cli-{target}/squad')
                with self.subTest(output=output):
                    result = subprocess.run(['bash', '-c', identity], cwd=ROOT,
                                            env=dict(base_env, FIXTURE_VERSION=output),
                                            text=True, capture_output=True, timeout=10)
                    self.assertEqual(result.returncode, 1)
                    self.assertIn('got ' + repr(output), result.stderr)

    def test_identity_executes_bound_archive_instead_of_valid_loose_staging(self):
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
        target = 'x86_64-unknown-linux-gnu'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            staging = root / 'squad'
            good = f'squad 1.0.0 (commit {commit}; built 2026-12-04T12:01:02Z; target {target})'
            staging.write_text('#!/bin/sh\nprintf "%s\\n" ' + shlex.quote(good) + '\n')
            staging.chmod(0o755)
            archive = root / f'squad-cli-{target}.tar.xz'
            for packaged, expected in ((good.replace(commit, '0' * 40), 1), (good, 0)):
                body = ('#!/bin/sh\nprintf "%s\\n" ' + shlex.quote(packaged) + '\n').encode()
                with tarfile.open(archive, 'w:xz') as package:
                    member = tarfile.TarInfo(f'squad-cli-{target}/squad')
                    member.size = len(body)
                    package.addfile(member, io.BytesIO(body))
                result = subprocess.run(['bash', '-c', runbook_snippet('native-executable-identity')], cwd=ROOT,
                    env=dict(os.environ, TMPDIR=directory, BIN=str(staging), ARCHIVE=str(archive), TAG='v1.0.0', TARGET=target),
                    text=True, capture_output=True, timeout=10)
                self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
                if expected:
                    self.assertIn('got ' + repr(packaged), result.stderr)

    def test_exact_published_commands_parse_with_clean_environment(self):
        commands = published_commands()
        self.assertEqual(len(commands), 4)
        platforms = []
        for command in commands:
            with self.subTest(command=command):
                # Only this explicit env -u grammar is accepted: shell operators,
                # assignments, extra executables or flags cannot escape the parser.
                expected_prefix = ['env']
                for key in OVERRIDES:
                    expected_prefix += ['-u', key]
                self.assertEqual(command[:9], expected_prefix)
                self.assertEqual(command[9], 'scripts/release/verify-release.sh')
                env = {key: '/inherited/rehearsal/helper' for key in OVERRIDES}
                for key in command[2:9:2]:
                    env.pop(key)
                with patch.dict(os.environ, env, clear=True):
                    parsed = arguments(command[10:])
                self.assertEqual(parsed.tag, 'v1.0.0')
                self.assertEqual(parsed.relaxations, [])
                self.assertEqual(parsed.suite_refs, {})
                self.assertIsNone(parsed.artifacts_dir)
                self.assertFalse(parsed.live)
                self.assertEqual(parsed.method, 'installer')
                platforms.append(parsed.image if parsed.linux else 'native-mac')
        self.assertCountEqual(platforms, ['ubuntu:24.04', 'debian:stable-slim', 'fedora:latest', 'native-mac'])

    def test_each_override_and_suite_ref_stays_forbidden(self):
        # Check both published and strict pre-publication entry paths. Do not
        # construct a Controller: argument parsing must be all this test runs.
        with tempfile.TemporaryDirectory() as directory:
            for command in published_commands():
                argv = command[10:]
                for strict in ([], ['--publication-candidate', '--artifacts-dir', directory]):
                    for key in OVERRIDES:
                        with self.subTest(key=key, strict=bool(strict)), patch.dict(os.environ, {key: '/external/helper'}, clear=True), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
                            arguments(argv + strict)
                        self.assertEqual(raised.exception.code, 2)
                    for owner in ('cli', 'tui', 'mcp-data'):
                        with self.subTest(owner=owner, strict=bool(strict)), patch.dict(os.environ, {}, clear=True), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
                            arguments(argv + strict + ['--suite-ref', owner + '=' + '1' * 40])
                        self.assertEqual(raised.exception.code, 2)

    def test_ci_discovers_all_release_tests_without_builds(self):
        workflow = yaml.safe_load((ROOT / '.github/workflows/ci.yml').read_text())
        job = workflow['jobs']['release-contracts']
        self.assertEqual(job['runs-on'], 'ubuntu-latest')
        self.assertNotIn('if', job)
        self.assertNotIn('needs', job)
        self.assertEqual(job['steps'][-1]['run'], "python3 -m unittest discover -s scripts/release -p 'test*.py' -v")
        self.assertIn('actions/setup-python@v5', [step.get('uses') for step in job['steps']])
        self.assertIn('python3 -m pip install PyYAML==6.0.2', [step.get('run') for step in job['steps']])
        for step in job['steps']:
            self.assertNotIn('if', step)
            self.assertNotIn('continue-on-error', step)
        self.assertNotIn('continue-on-error', job)


if __name__ == '__main__':
    unittest.main()
