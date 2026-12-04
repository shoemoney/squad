#!/usr/bin/env python3
"""Network-free acceptance checks for the release verifier's public contract."""
import contextlib
import io
import json
import os
import sys
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import verify_release as verify


class Contract(unittest.TestCase):
    def test_arguments(self):
        args = verify.arguments(['v1.0.0', '--method', 'archive', '--keep', '--report', 'proof'])
        self.assertEqual((args.tag, args.method, args.keep, args.live), ('v1.0.0', 'archive', True, False))
        self.assertTrue(verify.arguments(['v1.0.1', '--musl', '--image', 'alpine:latest']).musl)
        for argv in ([], ['main'], ['v1.0.0', '--method', 'typo'], ['v1.0.0', '--report'],
                     ['v1.0.0', '--unknown'], ['v1.0.0', '--linux', '--live'],
                     ['v1.0.1', '--musl', '--method', 'homebrew']):
            with self.subTest(argv=argv), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
                verify.arguments(argv)
            self.assertEqual(raised.exception.code, 2)

    def test_linux_artifact_selection_matches_installer_abi_floors(self):
        for arch, floor in [('x86_64', 35), ('aarch64', 28)]:
            for minor, libc in [(floor - 1, 'musl'), (floor, 'gnu'), (floor + 1, 'gnu')]:
                with self.subTest(arch=arch, minor=minor), patch.object(verify, 'linux_libc', return_value=('glibc', (2, minor))):
                    self.assertEqual(verify.release_target('Linux', arch), arch + '-unknown-linux-' + libc)
            with patch.object(verify, 'linux_libc', return_value=('musl', None)):
                self.assertEqual(verify.release_target('Linux', arch), arch + '-unknown-linux-musl')
            with patch.object(verify, 'linux_libc', return_value=(None, None)):
                with self.assertRaisesRegex(RuntimeError, 'Could not identify Linux libc'):
                    verify.release_target('Linux', arch)
                self.assertEqual(verify.release_target('Linux', arch, True), arch + '-unknown-linux-musl')
        self.assertEqual(verify.release_target('Darwin', 'arm64'), 'aarch64-apple-darwin')
        for osname, arch, musl in [('Darwin', 'arm64', True), ('Linux', 'armv7l', False), ('Windows', 'amd64', False)]:
            with self.assertRaisesRegex(RuntimeError, 'unsupported release platform'):
                verify.release_target(osname, arch, musl)

    def test_libc_probe_requires_positive_identification(self):
        for banner, conf, expected in [
            ('musl libc (aarch64)\nVersion 1.2.5', '', ('musl', None)),
            ('ldd (Ubuntu GLIBC 2.39-0ubuntu8) 2.39\nCopyright 2024', '', ('glibc', (2, 39))),
            ('GNU C Library (Gentoo 2.34-r14) stable release version 2.34.', '', ('glibc', (2, 34))),
            ('ldd 9.99', 'glibc 2.28\n', ('glibc', (2, 28))),
            ('ldd 9.99\n', '', (None, None)),
        ]:
            with self.subTest(banner=banner), patch.object(verify.sp, 'run') as run:
                run.side_effect = [type('Result', (), {'stdout': banner})(), type('Result', (), {'stdout': conf})()]
                self.assertEqual(verify.linux_libc(), expected)
        with patch.object(verify.sp, 'run', side_effect=FileNotFoundError):
            self.assertEqual(verify.linux_libc(), (None, None))

    def test_source_checkout_umask_preserves_fingerprint_without_exposing_home(self):
        with tempfile.TemporaryDirectory() as directory:
            controller = verify.Verification.__new__(verify.Verification)
            controller.cwd = controller.report = Path(directory)
            controller.env = {'PATH': verify.FACTORY}
            previous = os.umask(0o077)
            try:
                command = [sys.executable, '-c',
                           "import os; os.close(os.open('executable', os.O_CREAT | os.O_WRONLY, 0o777))"]
                self.assertEqual(controller.run(command, 'checkout.log', umask=0o022), 0)
                self.assertEqual((Path(directory) / 'executable').stat().st_mode & 0o111, 0o111)
                self.assertEqual(os.umask(0o077), 0o077)
            finally:
                os.umask(previous)

    def test_missing_rows_and_expected_failures_never_pass(self):
        raw = {'features': [{'id': 'one', 'status': 'PASS'}, {'id': 'two', 'status': 'XFAIL'}]}
        row = verify.normalize(raw, ['one', 'two', 'three'])
        self.assertEqual(row['status'], 'FAIL')
        self.assertEqual(row['skipped'], 1)
        self.assertEqual(row['failing_row_ids'], ['three', 'two'])

    def test_dev_limitations_are_explicit(self):
        row = verify.normalize({'features': {'hook': {'status': 'NEEDS_DEV_BUILD', 'detail': 'review-state channel absent from installed artifact'}}}, ['hook'])
        self.assertEqual(row['status'], 'needs dev build')
        self.assertEqual(row['needs_dev_build_row_ids'], ['hook'])
        self.assertEqual(row['counts'], {'NEEDS_DEV_BUILD': 1})
        self.assertEqual(row['skipped'], 0)
        missing = verify.normalize({'features': {'fixture': {'status': 'NEEDS_DEV_BUILD', 'reason': 'offline test support missing'}}}, ['fixture'])
        self.assertEqual(missing['status'], 'FAIL')
        self.assertEqual(missing['missing_test_support_row_ids'], ['fixture'])

    def test_report_contract(self):
        suite = verify.normalize({'features': {'bad': {'status': 'FAIL', 'detail': 'specific assertion'},
                                                   'gap': {'status': 'GAP', 'gap_reason': 'owned gap explanation'}}}, ['bad', 'omitted', 'gap'])
        summary = dict(schema_version=1, tag='v1.0.0', method='archive', platform='test', verdict='FAIL',
                       checks={'checksum': {'status': 'PASS', 'detail': 'hash'}}, suites={'cli': suite},
                       limitations=['No review hooks'])
        with tempfile.TemporaryDirectory() as directory:
            report = Path(directory)
            verify.write_report(report, summary)
            saved = json.loads((report / 'summary.json').read_text())
            markdown = (report / 'REPORT.md').read_text()
        self.assertEqual(saved, summary)
        self.assertEqual(saved['suites']['cli']['skipped'], 1)
        for text in ('Overall: FAIL', '`bad`', '`omitted`', 'specific assertion', 'owned gap explanation', 'No review hooks', 'install.log'):
            self.assertIn(text, markdown)

    def test_exact_version_with_release_provenance(self):
        self.assertTrue(verify.exact_version('squad 1.0.0', 'v1.0.0'))
        self.assertTrue(verify.exact_version('squad 1.0.0 (commit unknown; built now; target arm64)', 'v1.0.0'))
        for output in ('squad 1.0.0-beta.1', 'squad 1.0.01', 'squad 1.0.0\nwarning', 'other 1.0.0'):
            self.assertFalse(verify.exact_version(output, 'v1.0.0'))

    def test_container_does_not_forward_credentials(self):
        args = verify.arguments(['v1.0.0', '--linux', '--method', 'archive'])
        with tempfile.TemporaryDirectory() as directory:
            report = Path(directory)
            (report / 'summary.json').write_text('{"verdict":"PASS"}')
            with patch.dict(verify.os.environ, {'OPENROUTER_API_KEY': 'synthetic-secret'}, clear=True), \
                    patch.object(verify.sp, 'call', return_value=0) as call, \
                    patch.object(verify.sp, 'run') as inspect, \
                    patch.object(verify.sp, 'check_output', return_value='synthetic-controller'):
                inspect.return_value.returncode = 1
                self.assertEqual(verify.container_run(args, report), 0)
            invocation = ' '.join(call.call_args.args[0])
            self.assertNotIn('synthetic-secret', invocation)
            self.assertNotIn('OPENROUTER_API_KEY', invocation)
            self.assertIn('scripts/release:/input:ro', invocation)
            self.assertIn('runuser -u verifier', invocation)
            self.assertIn('--name squad-prv-', invocation)
            self.assertIn('--network bridge', invocation)

    def test_arm_container_preserves_musl_selection(self):
        args = verify.arguments(['v1.0.1', '--linux', '--musl', '--image', 'alpine:latest'])
        with tempfile.TemporaryDirectory() as directory:
            report = Path(directory)
            (report / 'summary.json').write_text('{"verdict":"PASS"}')
            with patch.dict(verify.os.environ, {}, clear=True), \
                    patch.object(verify.platform, 'machine', return_value='aarch64'), \
                    patch.object(verify.sp, 'call', return_value=0) as call, \
                    patch.object(verify.sp, 'run') as inspect, \
                    patch.object(verify.sp, 'check_output', return_value='synthetic-controller'):
                inspect.return_value.returncode = 1
                self.assertEqual(verify.container_run(args, report), 0)
            command = call.call_args.args[0]
            self.assertEqual(command[command.index('--platform') + 1], 'linux/arm64')
            self.assertEqual(command[-1], '--musl')
            self.assertEqual(command[command.index('alpine:latest') + 1], '/bin/sh')
            self.assertEqual(json.loads((report / 'container.json').read_text())['platform'], 'linux/arm64')

    def test_suite_cannot_substitute_a_developer_binary(self):
        binary = Path('/installed/squad')
        verify.check_candidate({'binary': str(binary), 'binarySha256': 'expected'}, binary, 'expected')
        for raw in ({'binary': '/target/debug/squad', 'binarySha256': 'expected'},
                    {'manifest': {'binary': str(binary), 'binary_sha256': 'different'}}, {}):
            with self.assertRaises(RuntimeError):
                verify.check_candidate(raw, binary, 'expected')

    def test_mutation_between_suites_stops_execution(self):
        with tempfile.TemporaryDirectory() as directory:
            controller = verify.Verification.__new__(verify.Verification)
            controller.work = controller.report = Path(directory)
            controller.bin = Path(directory) / 'squad'
            controller.bin.write_bytes(b'published artifact')
            controller.env = {'HOME': directory, 'PATH': verify.FACTORY}
            controller.args = verify.arguments(['v0.9.0-beta.1'])
            controller.data = {'binary_sha256': verify.digest(controller.bin), 'checks': {},
                               'release_tag_commit': '1' * 40,
                               'suites': {name: verify.normalize({}, ['row']) for name in verify.SUITES}}
            def mutate(*args, **kwargs):
                controller.bin.write_bytes(b'developer replacement')
                return 0
            with patch.dict(verify.os.environ, {}, clear=True), patch.object(controller, 'run', side_effect=mutate) as run:
                controller.suites()
            self.assertEqual(run.call_count, 1)
            self.assertEqual(run.call_args.args[2]['SQUAD_SOURCE_COMMIT'], '1' * 40)
            self.assertEqual(run.call_args.args[2]['SQUAD_E2E_EXPECT_BINARY_VERSION'], '0.9.0-beta.1')
            self.assertEqual(controller.data['checks']['binary-integrity-cli']['status'], 'FAIL')
            self.assertEqual(controller.data['suites']['cli']['status'], 'FAIL')


if __name__ == '__main__':
    unittest.main()
