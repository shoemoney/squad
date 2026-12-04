"""Negative controls for the standalone archived-binary installation check."""
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import shlex
import subprocess
import sys
import tarfile
import tempfile
import unittest

import check_installer_archive as check


class Standalone(unittest.TestCase):
    def probe(self, failure):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = '1' * 40
            target = 'x86_64-unknown-linux-gnu'
            if failure in ('real', 'real-repack') and platform.system() == 'Darwin' and platform.machine() == 'arm64':
                target = 'aarch64-apple-darwin'
            version = 'squad 1.0.0 (commit ' + source + '; built 2026-12-04T00:00:00Z; target ' + target + ')'
            payload = ('#!/bin/sh\nprintf "%s\\n" ' + shlex.quote(version) + '\n').encode()
            artifact = dict(sha256=hashlib.sha256(payload).hexdigest(), version=version, target=target)
            source_pin = dict(source_commit=source, ids=['cli.example'], inputs={'source.rs': 'fixture'}, policy_sha256='policy')
            expected = root / 'expected-pin.json'
            expected.write_text(json.dumps(source_pin))
            pin = dict(source_pin, artifact=artifact)
            if failure == 'inventory':
                pin['ids'] = ['cli.substitution']
            archive = root / ('squad-cli-' + target + '.tar.xz')
            def package_archive(path, extra=()):
                with tarfile.open(path, 'w:xz') as package:
                    for name, data, mode in [('squad', payload, 0o755), ('cli-inventory.json', json.dumps(pin).encode(), 0o644), *extra]:
                        item = tarfile.TarInfo('squad-cli-' + target + '/' + name)
                        item.size, item.mode = len(data), mode
                        package.addfile(item, io.BytesIO(data))
            package_archive(archive)
            replacement = root / 'replacement'
            package_archive(replacement, [('NOTICE', b'different ancillary file', 0o644)])
            replacement_sidecar = root / 'replacement.sha'
            replacement_sidecar.write_text(hashlib.sha256(replacement.read_bytes()).hexdigest() + '  ' + archive.name + '\n')
            checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
            (root / (archive.name + '.sha256')).write_text(('0' * 64 if failure == 'checksum' else checksum) + '  ' + archive.name + '\n')
            install = root / 'installer.sh'
            if failure in ('real', 'real-repack'):
                install = Path(__file__).resolve().parents[2] / 'install.sh'
            if failure == 'real-repack':
                archive.write_bytes(replacement.read_bytes())
                archive.with_name(archive.name + '.sha256').write_bytes(replacement_sidecar.read_bytes())
                snapshot = check.ArchiveSnapshot(archive)
                server, base = snapshot.serve()
                try:
                    home = root / 'home'
                    home.mkdir()
                    env = dict(HOME=str(home), PATH=os.defpath + ':/usr/sbin:/sbin',
                               SQUAD_BASE_URL=base, SQUAD_EXPECTED_ARCHIVE_SHA256=checksum,
                               SQUAD_INSTALL_RECEIPT=str(home / 'receipt'))
                    result = subprocess.run(['/bin/bash', str(install), '--version', 'v1.0.0'],
                                            env=env, capture_output=True, text=True, timeout=30)
                    snapshot.recheck(require_delivery=True)
                    self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
                    self.assertIn('archive differs from the independently pinned SHA-256', result.stderr)
                    self.assertIn('sha256sum ' + archive.name, result.stderr)
                    self.assertEqual(list(home.rglob('*')), [])
                finally:
                    server.shutdown()
                    server.server_close()
                return
            removal = 'exit 9' if failure == 'uninstall-exit' else 'rm -f "$HOME/.local/bin/squad"'
            if failure == 'residue':
                removal += '\ntouch "$HOME/leftover"'
            if failure == 'cwd-residue':
                removal += '\ntouch "$PWD/leftover-staging"'
            if failure == 'tmp-residue':
                removal += '\ntouch "$TMPDIR/leftover-staging"'
            if failure == 'fifo-residue':
                removal += '\nmkfifo "$TMPDIR/leftover-pipe"'
            fetch = (
                'set -e\ncd "$TMPDIR"\n'
                + ('cp ' + shlex.quote(str(replacement)) + ' ' + shlex.quote(str(archive)) + '\n'
                   + 'cp ' + shlex.quote(str(replacement_sidecar)) + ' ' + shlex.quote(str(archive) + '.sha256') + '\n'
                   if failure == 'swap' else '')
                + f'curl -fsS "$SQUAD_BASE_URL/{archive.name}" -o "{archive.name}"\n'
                + f'curl -fsS "$SQUAD_BASE_URL/{archive.name}.sha256" -o "{archive.name}.sha256"\n'
                + ('cp ' + shlex.quote(str(replacement)) + f' "{archive.name}"\n'
                   if failure in ('discard', 'discard-receipt') else '')
                + f'tar -xJf "{archive.name}"\n'
                + f'cp "squad-cli-{target}/squad" "$HOME/.local/bin/squad"\n'
                + ('' if failure == 'discard' else
                   f'if command -v sha256sum >/dev/null; then checksum=$(sha256sum "{archive.name}"); '
                   f'else checksum=$(shasum -a 256 "{archive.name}"); fi\n'
                   'printf "%s\\n" "${checksum%% *}" > "$SQUAD_INSTALL_RECEIPT"\n')
                + f'rm -rf "{archive.name}" "{archive.name}.sha256" "squad-cli-{target}"\n'
            )
            if failure != 'real':
                install.write_text('#!/bin/bash\nif [[ $1 == --uninstall ]]; then\n' + removal
                               + '\nexit 0\nfi\nmkdir -p "$HOME/.local/bin"\n' + fetch
                               + ('printf "\\n" >> "$HOME/.local/bin/squad"\n' if failure == 'hash' else '')
                               + ('exit 7\n' if failure == 'install-exit' else 'exit 0\n'))
            report = root / 'report'
            rc = subprocess.run([sys.executable, str(Path(check.__file__)), '--artifacts-dir', str(root), '--installer', str(install), '--tag', 'v1.0.0', '--target', target, '--source-commit', source, '--report', str(report), '--inventory-pin', str(expected)], capture_output=True, text=True).returncode
            receipt = json.loads((report / 'receipt.json').read_text())
            self.assertTrue(receipt['sandbox_removed'])
            return rc, receipt

    def test_real_provenance_fixture_passes(self):
        rc, receipt = self.probe('real')
        self.assertEqual(rc, 0, receipt)
        self.assertEqual(receipt['files_after_uninstall'], [])
        self.assertEqual(receipt['archive_sha256'], receipt['installer_archive_sha256'])
        self.assertEqual(receipt['archive_sha256'], receipt['archive_sha256_after'])

    def test_real_installer_refuses_same_binary_repack_with_valid_sidecar(self):
        self.probe('real-repack')

    def test_each_bad_exit_hash_and_residue_fails_before_cleanup(self):
        reasons = {'install-exit': 'install exited 7', 'uninstall-exit': 'uninstall exited 9', 'hash': 'installed binary hash differs', 'residue': 'files remain after uninstall', 'cwd-residue': 'files remain after uninstall', 'tmp-residue': 'files remain after uninstall', 'fifo-residue': 'files remain after uninstall', 'checksum': 'archive checksum mismatch', 'swap': 'pinned archive or sidecar changed', 'inventory': 'differs from independently prepared source pin'}
        reasons.update(discard='installer did not record the archive',
                       **{'discard-receipt': 'installer recorded a different archive SHA-256'})
        for failure, expected in reasons.items():
            with self.subTest(failure=failure):
                rc, receipt = self.probe(failure)
                self.assertNotEqual(rc, 0)
                self.assertEqual(receipt['status'], 'FAIL')
                self.assertTrue(any(expected in error for error in receipt['errors']), receipt)
                if failure in ('residue', 'cwd-residue', 'tmp-residue', 'fifo-residue', 'uninstall-exit'):
                    self.assertTrue(receipt['files_after_uninstall'])
