from pathlib import Path
import unittest

class PublicationGate(unittest.TestCase):
    def setUp(self):
        import os
        from unittest.mock import patch
        context=patch.dict(os.environ,{'GITHUB_RUN_ID':'123','GITHUB_RUN_ATTEMPT':'2'})
        context.start();self.addCleanup(context.stop)

    def test_host_depends_on_acceptance_before_release_steps(self):
        root=Path(__file__).resolve().parents[2]
        workflow=(root/'.github/workflows/release.yml').read_text()
        self.assertNotIn('host --steps=create',workflow.split('\n  build-local-artifacts:',1)[0])
        host=workflow.split('\n  host:\n',1)[1].split('\n  announce:',1)[0]
        self.assertIn('- acceptance',host.split('    env:',1)[0])
        self.assertIn("needs.acceptance.result == 'success'",host)
        self.assertLess(host.index('python3 scripts/release/check_acceptance.py'),host.index('dist host '))
        self.assertIn('--run-id',host);self.assertIn('--run-attempt',host)

    def summary(self,target,commit,sha,version,policy):
        from check_acceptance import REQUIRED_CHECKS
        return dict(workflow_run={'id':'123','attempt':'2'},verdict='CANDIDATE_PASS',publication_candidate=True,rehearsal=False,relaxations=[],tag='v1.0.0',release_tag_commit=commit,release_target=target,method='installer',archive_sha256='archive',installer_archive_sha256='archive',archive_sha256_after='archive',binary_sha256=sha,installed_version=version,checks={key:dict(status='PASS', detail='archive') for key in REQUIRED_CHECKS},suites={owner:dict(status='PASS',exit_code=0,development_exit_code=None,expected_row_count=1,product_counts={'PASS':1},rows={'one':dict(status='PASS',execution=dict(role='shipping',source_commit=commit,sha256=sha))}) for owner in policy})

    def test_candidate_rehearsal_failed_skipped_and_wrong_bytes_refuse(self):
        import copy
        import check_acceptance as gate
        commit='1'*40;target='aarch64-apple-darwin'
        version='squad 1.0.0 (commit '+commit+'; built now; target '+target+')'
        policy={owner:{'one':dict(execution='shipping')} for owner in gate.SUITES}
        good=self.summary(target,commit,'binary',version,policy)
        gate.validate_summary(good,'v1.0.0',commit,policy,'archive','binary',version)
        for change in (dict(verdict='REHEARSAL_PASS'),dict(rehearsal=True),dict(relaxations=['--source-ref']),dict(archive_sha256='other'),dict(installer_archive_sha256='other'),dict(archive_sha256_after='other'),dict(binary_sha256='other'),dict(release_tag_commit='2'*40)):
            with self.assertRaises(RuntimeError):gate.validate_summary(dict(good,**change),'v1.0.0',commit,policy,'archive','binary',version)
        for status in ('FAIL','SKIP','NOT_RUN','XFAIL'):
            bad=copy.deepcopy(good);bad['suites']['cli']['rows']['one']['status']=status
            with self.assertRaises(RuntimeError):gate.validate_summary(bad,'v1.0.0',commit,policy,'archive','binary',version)
        missing_check=copy.deepcopy(good);missing_check['checks'].pop('terminal-restoration')
        with self.assertRaises(RuntimeError):gate.validate_summary(missing_check,'v1.0.0',commit,policy,'archive','binary',version)
        missing_receipt=copy.deepcopy(good);missing_receipt['checks'].pop('installer-archive-use')
        with self.assertRaises(RuntimeError):gate.validate_summary(missing_receipt,'v1.0.0',commit,policy,'archive','binary',version)
        wrong_receipt=copy.deepcopy(good);wrong_receipt['checks']['installer-archive-use']['detail']='other'
        with self.assertRaises(RuntimeError):gate.validate_summary(wrong_receipt,'v1.0.0',commit,policy,'archive','binary',version)
        bad=copy.deepcopy(good);bad['suites']['cli']['rows']={}
        with self.assertRaises(RuntimeError):gate.validate_summary(bad,'v1.0.0',commit,policy,'archive','binary',version)

    def test_previous_workflow_run_or_attempt_is_refused(self):
        import copy,os
        from unittest.mock import patch
        import check_acceptance as gate
        commit='1'*40;target='aarch64-apple-darwin'
        version='squad 1.0.0 (commit '+commit+'; built now; target '+target+')'
        policy={owner:{'one':dict(execution='shipping')} for owner in gate.SUITES}
        good=self.summary(target,commit,'binary',version,policy)
        good['workflow_run']={'id':'123','attempt':'2'}
        with patch.dict(os.environ,{'GITHUB_RUN_ID':'123','GITHUB_RUN_ATTEMPT':'2'}):
            gate.validate_summary(good,'v1.0.0',commit,policy,'archive','binary',version)
            for context in ({'id':'122','attempt':'2'},{'id':'123','attempt':'1'},None):
                bad=copy.deepcopy(good);bad['workflow_run']=context
                with self.assertRaises(RuntimeError):
                    gate.validate_summary(bad,'v1.0.0',commit,policy,'archive','binary',version)

    def test_run_binding_is_mandatory_and_cannot_be_optimized_away(self):
        import os
        from unittest.mock import patch
        import check_acceptance as gate
        commit='1'*40;target='aarch64-apple-darwin'
        version='squad 1.0.0 (commit '+commit+'; built now; target '+target+')'
        policy={owner:{'one':dict(execution='shipping')} for owner in gate.SUITES}
        good=self.summary(target,commit,'binary',version,policy)
        with patch.dict(os.environ,{},clear=True):
            with self.assertRaises(RuntimeError):gate.validate_summary(good,'v1.0.0',commit,policy,'archive','binary',version)
            gate.validate_summary(good,'v1.0.0',commit,policy,'archive','binary',version,'123','2')
            for value in ('', '0', '-1', '2junk'):
                with self.assertRaises(RuntimeError):gate.validate_summary(good,'v1.0.0',commit,policy,'archive','binary',version,'123',value)

    def test_zero_native_parser_tests_do_not_count(self):
        import check_parser_test
        name='every_parser_command_and_argument_has_an_inventory_row'
        check_parser_test.check('test '+name+' ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored;')
        for text in ('test result: ok. 0 passed; 0 failed; 0 ignored;', 'test '+name+' ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored;'):
            with self.assertRaises(RuntimeError):check_parser_test.check(text)

    def test_two_current_run_platform_archives_required_and_bound(self):
        import hashlib,io,json,tarfile,tempfile
        from unittest.mock import patch
        import check_acceptance as gate
        commit='1'*40
        policy={owner:{'one':dict(execution='shipping')} for owner in gate.SUITES}
        source=dict(source_commit=commit,ids=['one'],inventory_sha256='inventory')
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);(root/'scripts/release').mkdir(parents=True)
            (root/'scripts/release/row-policy.json').write_text(json.dumps(policy))
            reports=root/'reports';artifacts=root/'artifacts';artifacts.mkdir()
            for target in gate.TARGETS:
                binary=('fixture-'+target).encode();binary_sha=hashlib.sha256(binary).hexdigest()
                version='squad 1.0.0 (commit '+commit+'; built now; target '+target+')'
                archive=artifacts/('squad-cli-'+target+'.tar.xz')
                pin=dict(source,artifact=dict(sha256=binary_sha,version=version,target=target))
                with tarfile.open(archive,'w:xz') as package:
                    for name,body in [('squad',binary),('cli-inventory.json',json.dumps(pin).encode())]:
                        member=tarfile.TarInfo('squad-cli-'+target+'/'+name);member.size=len(body);package.addfile(member,io.BytesIO(body))
                archive_sha=hashlib.sha256(archive.read_bytes()).hexdigest()
                archive.with_name(archive.name+'.sha256').write_text(archive_sha+'  '+archive.name)
                summary=self.summary(target,commit,binary_sha,version,policy);summary.update(archive_sha256=archive_sha, installer_archive_sha256=archive_sha, archive_sha256_after=archive_sha)
                summary['checks']['installer-archive-use']['detail']=archive_sha
                folder=reports/target;folder.mkdir(parents=True);(folder/'summary.json').write_text(json.dumps(summary))
            with patch.object(gate.subprocess,'check_output',return_value=commit),patch.object(gate,'prepare',return_value=source):
                gate.check(reports,artifacts,'v1.0.0',commit,root)
                last=next(reports.rglob('summary.json'));saved=last.read_bytes();last.unlink()
                with self.assertRaises(RuntimeError):gate.check(reports,artifacts,'v1.0.0',commit,root)
                last.write_bytes(saved)
                duplicate=reports/'duplicate';duplicate.mkdir();(duplicate/'summary.json').write_bytes(saved)
                with self.assertRaises(RuntimeError):gate.check(reports,artifacts,'v1.0.0',commit,root)
