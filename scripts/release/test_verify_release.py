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
    def test_checker_duplicates_and_unapproved_exemption(self):
        for raw, ids in [({'features':[{'id':'one','status':'FAIL'},{'id':'one','status':'PASS'}]}, ['one']),
                         ({'features':{'one':{'status':'PASS'}}}, ['one','one'])]:
            with self.assertRaises(RuntimeError):
                verify.normalize(raw, ids)
        self.assertEqual(verify.normalize({'features':{'one':{'status':'NOT_APPLICABLE'}}}, ['one'])['status'], 'FAIL')

    def test_checker_runtime_selection_and_absent_shipping_counterpart(self):
        shipping = {'features':{'tui-theme-dark':{'status':'NEEDS_DEV_BUILD','detail':'review-state channel absent'}}}
        dev = {'features':{'tui-theme-dark':{'status':'PASS'}}}
        with self.assertRaises(RuntimeError):
            verify.merge_development(shipping, dev, ['tui-theme-dark'], Path('/dev'), 'hash', '1'*40)
        policy = {'tui-theme-dark':dict(execution='development', owner='tui', hooks=['review-state'], reason='deep proof', shipping_counterpart='render')}
        result = verify.merge_development(shipping, dev, ['tui-theme-dark'], Path('/dev'), 'hash', '1'*40, policy)
        self.assertEqual(result['features']['tui-theme-dark']['status'], 'NOT_RUN')

    def test_checker_unknown_dirty_shipping_identity(self):
        for output in ('squad 1.0.0', 'squad 1.0.0 (commit unknown; built now)', 'squad 1.0.0 (commit '+'1'*40+'-dirty; built now)'):
            with self.assertRaises(RuntimeError):
                verify.development_identity(output, '1'*40, 'v1.0.0')

    def test_checker_runner_one_never_waived(self):
        self.assertFalse(verify.runner_passes(1, 0))
        self.assertFalse(verify.runner_passes(0, 1))
        self.assertTrue(verify.runner_passes(0, 0))

    def test_platform_allowlist_requires_reason_and_executed_pass(self):
        raw = {'features':{'a':{'status':'NOT_APPLICABLE','reason':'Linux-only signal'}, 'b':{'status':'PASS'}}}
        allow = {'a':{'Darwin/arm64':'Linux-only signal'}}
        self.assertEqual(verify.normalize(raw, ['a','b'], allow, 'Darwin/arm64')['status'], 'PASS')
        self.assertEqual(verify.normalize(raw, ['a','b'], allow, 'Linux/x86_64')['status'], 'FAIL')
        self.assertEqual(verify.normalize({'features':{'a':raw['features']['a']}}, ['a'], allow, 'Darwin/arm64')['status'], 'FAIL')
        self.assertEqual(verify.normalize({'features':{'a':{'status':'PASS'},'extra':{'status':'PASS'}}}, ['a'])['status'], 'FAIL')

    def test_published_refuses_rehearsal_tool_and_suite_switches(self):
        for argv, env in [(['v1.0.0','--suite-ref','cli=HEAD'], {}), (['v1.0.0'], {'SQUAD_VERIFY_FIXTURE':'/arbitrary/helper'})]:
            with patch.dict(verify.os.environ, env, clear=True), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                verify.arguments(argv)
        with self.assertRaises(RuntimeError):
            json.loads('{"one":{"status":"FAIL"},"one":{"status":"PASS"}}', object_pairs_hook=verify.unique_object)

    def test_checker_manifest_exact_ids(self):
        with self.assertRaises(RuntimeError):
            verify.validate_policy({'a':{'execution':'shipping','owner':'cli'}}, ['a','b'])

    def test_second_review_identity_grammar(self):
        commit = '1'*40
        for text in ('squad 1.0.0 (commit unknown; built commit '+commit+';)',
                     'squad 1.0.0 (commit '+commit+'; built commit '+commit+'; target arm64)'):
            with self.assertRaises(RuntimeError):
                verify.development_identity(text, commit, 'v1.0.0')

    def test_second_review_filter_before_duplicate_is_forbidden(self):
        raw = dict(features=[dict(id='cli.exit.0',area='tui',status='FAIL'),dict(id='cli.exit.0',area='cli',status='PASS')])
        with self.assertRaises(RuntimeError):
            verify.cli_features(raw, ['cli.exit.0'])
        with self.assertRaises(RuntimeError):
            verify.cli_features(dict(features=[dict(id='cli.exit.0',area='tui',status='PASS')]), ['cli.exit.0'])

    def test_second_review_unselected_dev_failures_and_skips_survive(self):
        policy = dict(visible=dict(execution='shipping'), deep=dict(execution='development',shipping_counterpart='visible'))
        ship = dict(features=dict(visible=dict(status='PASS'),deep=dict(status='NEEDS_DEV_BUILD')))
        for status in ('FAIL','SKIP'):
            dev = dict(features=dict(deep=dict(status='PASS'),visible=dict(status=status)))
            combined = verify.merge_development(ship, dev, ['deep'], Path('/dev'), 'hash', '1'*40, policy)
            summary = verify.normalize(combined, policy)
            self.assertEqual(summary['status'], 'FAIL')
            self.assertIn(status, summary['counts'])

    def test_supplementary_pass_cannot_rescue_zero_product_passes(self):
        raw=dict(features=dict(one=dict(status='NOT_APPLICABLE',reason='platform')),
                 additional_observations=dict(extra=dict(status='PASS')))
        summary=verify.normalize(raw,['one'],dict(one={'Darwin/arm64':'platform'}),'Darwin/arm64')
        self.assertEqual(summary['status'],'FAIL')
        self.assertEqual(summary['product_counts'],{'NOT_APPLICABLE':1})
        self.assertEqual(summary['expected_row_count'],1)

    def test_selected_shipping_failure_remains_terminal(self):
        policy=dict(visible=dict(execution='shipping'),deep=dict(execution='development',shipping_counterpart='visible'))
        ship=dict(features=dict(visible=dict(status='PASS'),deep=dict(status='FAIL')))
        dev=dict(features=dict(deep=dict(status='PASS')))
        result=verify.merge_development(ship,dev,['deep'],Path('/dev'),'hash','1'*40,policy)
        self.assertEqual(result['features']['deep']['status'],'FAIL')

    def test_third_review_selected_shipping_nonpass_wins(self):
        policy=dict(visible=dict(execution='shipping'),deep=dict(execution='development',shipping_counterpart='visible'))
        for status in ('SKIP','SKIPPED','NOT_RUN','XFAIL','GAP'):
            ship=dict(features=dict(visible=dict(status='PASS'),deep=dict(status=status)))
            dev=dict(features=dict(deep=dict(status='PASS')))
            result=verify.merge_development(ship,dev,['deep'],Path('/dev'),'hash','1'*40,policy)
            summary=verify.normalize(result,policy)
            self.assertEqual(summary['status'],'FAIL',status)
            self.assertEqual(result['features']['deep']['status'],status)

    def test_publication_candidate_is_tag_bound_and_refuses_overrides(self):
        with tempfile.TemporaryDirectory() as directory:
            args=verify.arguments(['v1.0.0','--publication-candidate','--artifacts-dir',directory])
            self.assertTrue(args.publication_candidate)
            self.assertIsNone(args.source_ref)
            self.assertEqual(args.relaxations,[])
            for extra in (['--source-ref','1'*40],['--suite-ref','cli=HEAD']):
                with contextlib.redirect_stderr(io.StringIO()),self.assertRaises(SystemExit):
                    verify.arguments(['v1.0.0','--publication-candidate','--artifacts-dir',directory,*extra])
            with patch.dict(verify.os.environ,{'SQUAD_VERIFY_FIXTURE':'/arbitrary'},clear=True),contextlib.redirect_stderr(io.StringIO()),self.assertRaises(SystemExit):
                verify.arguments(['v1.0.0','--publication-candidate','--artifacts-dir',directory])

    def test_selected_shipping_skip_and_development_failure_are_both_retained(self):
        policy=dict(visible=dict(execution='shipping'),deep=dict(execution='development',shipping_counterpart='visible'))
        ship=dict(features=dict(visible=dict(status='PASS'),deep=dict(status='SKIP')))
        dev=dict(features=dict(deep=dict(status='FAIL')))
        summary=verify.normalize(verify.merge_development(ship,dev,['deep'],Path('/dev'),'hash','1'*40,policy),policy)
        self.assertEqual(summary['counts'].get('SKIP'),1)
        self.assertEqual(summary['counts'].get('FAIL'),1)

    def test_tagless_publication_rehearsal_is_explicit_and_not_publishable(self):
        with tempfile.TemporaryDirectory() as directory:
            args=verify.arguments(['v0.9.0-beta.1','--publication-candidate','--rehearsal-source','1'*40,'--artifacts-dir',directory])
            self.assertEqual(args.source_ref,'1'*40)
            self.assertIn('--rehearsal-source',args.relaxations)
            for argv in (['v1.0.0','--rehearsal-source','1'*40,'--artifacts-dir',directory],['v1.0.0','--publication-candidate','--rehearsal-source','HEAD','--artifacts-dir',directory]):
                with contextlib.redirect_stderr(io.StringIO()),self.assertRaises(SystemExit):verify.arguments(argv)

    def test_unapproved_development_gap_keeps_shipping_pass_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            c=verify.Verification.__new__(verify.Verification)
            c.bin=Path(directory)/'shipping';c.bin.write_bytes(b'shipping')
            c.data=dict(binary_sha256=verify.digest(c.bin),release_tag_commit='1'*40)
            c.policies={'tui':{'visible':dict(execution='shipping'),'gap':dict(execution='shipping')}}
            raw=dict(features=dict(visible=dict(status='PASS'),gap=dict(status='NEEDS_DEV_BUILD')))
            with self.assertRaises(RuntimeError):c.development_rows('tui',raw,{},Path(directory))
            self.assertEqual(raw['features']['visible']['execution']['role'],'shipping')

    def test_development_commit_must_equal_candidate(self):
        commit = '1' * 40
        verify.development_identity('squad 1.0.0 (commit ' + commit + '; built now)', commit, 'v1.0.0')
        for output in ('squad 1.0.0 (commit ' + '2' * 40 + '; built now)', 'squad 1.0.0'):
            with self.assertRaisesRegex(RuntimeError, 'differs from candidate'):
                verify.development_identity(output, commit, 'v1.0.0')

    def test_development_rows_cannot_override_shipping_failures_or_missing_rows(self):
        with tempfile.TemporaryDirectory() as directory:
            c = verify.Verification.__new__(verify.Verification)
            c.report = Path(directory)
            c.bin = c.report / 'shipping'; c.bin.write_bytes(b'shipping')
            dev = c.report / 'development'; dev.write_bytes(b'development')
            c.devhash = verify.digest(dev)
            c.development = lambda: dev
            c.env = {}
            commit = '1' * 40
            c.args = verify.arguments(['v1.0.0'])
            c.data = dict(binary_sha256=verify.digest(c.bin), release_tag_commit=commit)
            raw = dict(features={'shipping-failure':dict(status='FAIL'), 'needs':dict(status='NEEDS_DEV_BUILD'), 'missing':dict(status='NEEDS_DEV_BUILD'), 'inapplicable':dict(status='NEEDS_DEV_BUILD')})
            def execute(*args, **kwargs):
                (c.report / 'mcp-data-development.json').write_text(json.dumps(dict(binary=str(dev), binarySha256=c.devhash, features={'shipping-failure':dict(status='PASS'), 'needs':dict(status='PASS'), 'inapplicable':dict(status='NOT_APPLICABLE')})))
                return 0
            c.policies = {'mcp-data': {k:dict(owner='mcp-data', execution='development' if k != 'shipping-failure' else 'shipping', hooks=['review-state'], reason='internal proof', shipping_counterpart='visible') for k in raw['features']}}
            c.policies['mcp-data']['visible'] = dict(owner='mcp-data', execution='shipping')
            raw['features']['visible'] = dict(status='PASS')
            c.run = execute
            with patch.object(verify.sp, 'check_output', return_value='squad 1.0.0 (commit '+commit+'; built now)'):
                result, rc = c.development_rows('mcp-data', raw, {}, c.report)
            self.assertEqual(result['features']['shipping-failure']['status'], 'FAIL')
            self.assertEqual(result['features']['needs']['status'], 'PASS')
            self.assertEqual(result['features']['needs']['execution']['role'], 'development')
            self.assertEqual(result['features']['missing']['status'], 'NOT_RUN')
            self.assertEqual(result['features']['inapplicable']['status'], 'NOT_RUN')

    def test_dirty_development_source_is_rejected_before_cargo(self):
        c = verify.Verification.__new__(verify.Verification)
        c.development_tree = Path('/candidate-source')
        c.netenv = {}
        calls = []
        def refuse(command, *args, **kwargs):
            calls.append(command)
            return 1
        c.run = refuse
        with self.assertRaisesRegex(RuntimeError, 'sources differ'):
            c.development()
        self.assertEqual(len(calls), 1)
        self.assertEqual(calls[0], ['git', 'diff', '--exit-code', 'HEAD', '--'])

    def test_development_details_and_unlaunched_rows_are_not_shipping_observations(self):
        shipping = dict(features={'row': dict(status='NEEDS_DEV_BUILD')},
                        journeys=[dict(journey='case', feature_ids=['row'], error='review-state missing')])
        observed = dict(features={'row': dict(status='PASS')},
                        journeys=[dict(journey='case', feature_ids=['row'], status='PASS')])
        shipping['features']['visible'] = dict(status='PASS')
        policy = {'row':dict(execution='development', shipping_counterpart='visible')}
        combined = verify.merge_development(shipping, observed, ['row'], Path('/dev-squad'), 'hash', '1' * 40, policy)
        row = combined['features']['row']
        self.assertEqual(row['status'], 'PASS')
        self.assertNotIn('detail', row)
        self.assertIn('review-state missing', row['shipping_observation']['detail'])
        observed['features']['row']['status'] = 'FAIL'
        observed['journeys'][0]['error'] = '24 minute suite launch budget exhausted'
        row = verify.merge_development(shipping, observed, ['row'], Path('/dev-squad'), 'hash', '1' * 40, policy)['features']['row']
        self.assertEqual(row['status'], 'NOT_RUN')
        self.assertEqual(row['observed_status'], 'FAIL')
        observed['journeys'][0]['error'] = 'No such file: /sandbox/examples/mock_openrouter'
        row = verify.merge_development(shipping, observed, ['row'], Path('/dev-squad'), 'hash', '1' * 40, policy)['features']['row']
        self.assertEqual(row['status'], 'NOT_RUN')

    def test_arguments(self):
        args = verify.arguments(['v1.0.0', '--method', 'archive', '--keep', '--report', 'proof'])
        self.assertEqual((args.tag, args.method, args.keep, args.live), ('v1.0.0', 'archive', True, False))
        for argv in ([], ['main'], ['v1.0.0', '--method', 'typo'], ['v1.0.0', '--report'],
                     ['v1.0.0', '--unknown'], ['v1.0.0', '--linux', '--live']):
            with self.subTest(argv=argv), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
                verify.arguments(argv)
            self.assertEqual(raised.exception.code, 2)

    def test_rehearsal_requires_explicit_source_and_artifacts(self):
        with tempfile.TemporaryDirectory() as directory:
            args = verify.arguments(['v1.0.0', '--artifacts-dir', directory,
                                     '--source-ref', '1' * 40, '--suite-ref', 'cli=reviewed'])
            self.assertEqual(args.suite_refs, {'cli': 'reviewed'})
            for extra in (['--artifacts-dir', directory], ['--source-ref', '1' * 40],
                          ['--suite-ref', 'unknown=HEAD'], ['--suite-ref', 'cli=HEAD', '--suite-ref', 'cli=other']):
                with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                    verify.arguments(['v1.0.0', *extra])

    def test_cli_inventory_keeps_every_cli_owner_prefix(self):
        with tempfile.TemporaryDirectory() as directory:
            table = Path(directory) / 'FEATURES.md'
            table.write_text('| `env.SQUAD_PING` | ping | source | cli | test |\n'
                             '| `mode.tournament` | mode | source | cli | test |\n'
                             '| `cli.command.setup` | setup | source | tui | test |\n')
            self.assertEqual(verify.inventory(table, 'cli'), ['env.SQUAD_PING', 'mode.tournament'])

    def test_bad_local_checksum_fails_before_install(self):
        with tempfile.TemporaryDirectory() as directory:
            report = Path(directory) / 'report'; report.mkdir()
            artifacts = Path(directory) / 'artifacts'; artifacts.mkdir()
            archive = artifacts / 'squad-cli-aarch64-apple-darwin.tar.xz'
            archive.write_bytes(b'corrupt candidate')
            archive.with_suffix('.xz.sha256').write_text('0' * 64 + '  ' + archive.name)
            args = verify.arguments(['v1.0.0', '--method', 'archive', '--artifacts-dir', str(artifacts), '--source-ref', '1' * 40])
            controller = verify.Verification(args, report)
            try:
                with patch.object(verify.platform, 'system', return_value='Darwin'), patch.object(verify.platform, 'machine', return_value='arm64'):
                    with self.assertRaisesRegex(RuntimeError, 'SHA-256 mismatch'):
                        controller.install()
                self.assertFalse(controller.bin.exists())
            finally:
                if controller.artifact_server:
                    controller.artifact_server.shutdown(); controller.artifact_server.server_close()
                verify.shutil.rmtree(controller.work)
                with contextlib.suppress(OSError):
                    controller.work.parent.rmdir()

    def test_uninstall_residue_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            report = Path(directory) / 'report'; report.mkdir()
            controller = verify.Verification(verify.arguments(['v1.0.0', '--method', 'archive']), report)
            try:
                controller.bin.parent.mkdir(parents=True)
                controller.bin.write_text('candidate')
                (controller.home / 'unexpected-file').write_text('residue')
                os.mkfifo(controller.work / 'tmp' / 'unexpected-fifo')
                (controller.cwd / 'unexpected-state').write_text('residue')
                offline = controller.cwd / 'offline-data'
                offline.mkdir()
                smoke_database = offline / 'sessions.db'
                smoke_database.write_text('offline smoke')
                controller.offline_smoke_files.add(smoke_database)
                (offline / 'unexpected-file').write_text('residue')
                (controller.home / '.config/squad').mkdir(parents=True)
                (controller.home / '.config/squad/retained').write_text('config')
                (controller.home / '.config/squad/unexpected-link').symlink_to('/dev/null')
                controller.uninstall()
                self.assertEqual(controller.data['checks']['uninstall']['status'], 'FAIL')
                self.assertCountEqual(controller.data['uninstall']['unexpected'],
                                      ['unexpected-file', '.config/squad/unexpected-link',
                                       'tmp/unexpected-fifo', 'working/unexpected-state',
                                       'working/offline-data/unexpected-file'])
                self.assertEqual(controller.data['uninstall']['retained_product_files'], ['.config/squad/retained'])
            finally:
                verify.shutil.rmtree(controller.work)
                with contextlib.suppress(OSError):
                    controller.work.parent.rmdir()

    def test_summary_captures_workflow_run_before_clearing_product_environment(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as directory:
            report=Path(directory)/'report';report.mkdir()
            with patch.dict(os.environ,{'GITHUB_RUN_ID':'123','GITHUB_RUN_ATTEMPT':'2'}):
                controller=verify.Verification(verify.arguments(['v1.0.0','--method','archive']),report)
            try:
                self.assertEqual(controller.data['workflow_run'],{'id':'123','attempt':'2'})
                self.assertNotIn('GITHUB_RUN_ID',controller.env)
            finally:
                verify.shutil.rmtree(controller.work)
                with contextlib.suppress(OSError):controller.work.parent.rmdir()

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
        self.assertEqual(row['status'], 'FAIL')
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
