"""Negative controls for the standalone archived-binary installation check."""
import hashlib
import io
import json
from pathlib import Path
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
            version = 'squad 1.0.0 (commit ' + source + '; built 2026-12-04T00:00:00Z; target ' + target + ')'
            payload = ('#!/bin/sh\nprintf "%s\\n" ' + shlex.quote(version) + '\n').encode()
            binary = root / 'payload'
            binary.write_bytes(payload)
            artifact = dict(sha256=hashlib.sha256(payload).hexdigest(), version=version, target=target)
            pin = dict(source_commit=source, artifact=artifact)
            archive = root / ('squad-cli-' + target + '.tar.xz')
            with tarfile.open(archive, 'w:xz') as package:
                for name, data, mode in [('squad', payload, 0o755), ('cli-inventory.json', json.dumps(pin).encode(), 0o644)]:
                    item = tarfile.TarInfo('squad-cli-' + target + '/' + name)
                    item.size, item.mode = len(data), mode
                    package.addfile(item, io.BytesIO(data))
            checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
            (root / (archive.name + '.sha256')).write_text(('0' * 64 if failure == 'checksum' else checksum) + '  ' + archive.name + '\n')
            install = root / 'installer.sh'
            removal = 'exit 9' if failure == 'uninstall-exit' else 'rm -f "$HOME/.local/bin/squad"'
            if failure == 'residue':
                removal += '\ntouch "$HOME/leftover"'
            if failure == 'cwd-residue':
                removal += '\ntouch "$PWD/leftover-staging"'
            if failure == 'tmp-residue':
                removal += '\ntouch "$TMPDIR/leftover-staging"'
            if failure == 'fifo-residue':
                removal += '\nmkfifo "$TMPDIR/leftover-pipe"'
            install.write_text('#!/bin/bash\nif [[ $1 == --uninstall ]]; then\n' + removal + '\nexit 0\nfi\nmkdir -p "$HOME/.local/bin"\ncp ' + shlex.quote(str(binary)) + ' "$HOME/.local/bin/squad"\nchmod +x "$HOME/.local/bin/squad"\n' + ('printf "\\n" >> "$HOME/.local/bin/squad"\n' if failure == 'hash' else '') + ('exit 7\n' if failure == 'install-exit' else 'exit 0\n'))
            report = root / 'report'
            rc = subprocess.run([sys.executable, str(Path(check.__file__)), '--artifacts-dir', str(root), '--installer', str(install), '--tag', 'v1.0.0', '--target', target, '--source-commit', source, '--report', str(report)], capture_output=True, text=True).returncode
            receipt = json.loads((report / 'receipt.json').read_text())
            self.assertTrue(receipt['sandbox_removed'])
            return rc, receipt

    def test_real_provenance_fixture_passes(self):
        rc, receipt = self.probe(None)
        self.assertEqual(rc, 0, receipt)
        self.assertEqual(receipt['files_after_uninstall'], [])

    def test_each_bad_exit_hash_and_residue_fails_before_cleanup(self):
        reasons = {'install-exit': 'install exited 7', 'uninstall-exit': 'uninstall exited 9', 'hash': 'installed binary hash differs', 'residue': 'files remain after uninstall', 'cwd-residue': 'files remain after uninstall', 'tmp-residue': 'files remain after uninstall', 'fifo-residue': 'files remain after uninstall', 'checksum': 'archive checksum mismatch'}
        for failure, expected in reasons.items():
            with self.subTest(failure=failure):
                rc, receipt = self.probe(failure)
                self.assertNotEqual(rc, 0)
                self.assertEqual(receipt['status'], 'FAIL')
                self.assertTrue(any(expected in error for error in receipt['errors']), receipt)
                if failure in ('residue', 'cwd-residue', 'tmp-residue', 'fifo-residue', 'uninstall-exit'):
                    self.assertTrue(receipt['files_after_uninstall'])
