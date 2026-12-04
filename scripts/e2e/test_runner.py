#!/usr/bin/env python3
"""Process contracts for installed artifact selection and owner passthrough."""
import json
import copy
import sqlite3
import shutil
from types import SimpleNamespace
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.dont_write_bytecode = True
sys.pycache_prefix = str(Path(tempfile.gettempdir()) / f'squad-e2e-source-{os.getpid()}')
import inventory
from acceptance import aggregate_green, final_green, validate_report
from artifact import Artifact, IdentityError, digest
from manifest import capture as capture_manifest, recorded_mapping, validate as validate_manifest
from collect import pinned_identity
from observations import bus_log, completed_message, deferred_ack, doctor_check, json_error, quiet_send
from suite import Room, completions


class InventoryDecisions(unittest.TestCase):
    def test_session_delete_retains_recommended_keep_as_a_required_choice(self):
        choices = {row['id']: row for row in inventory.derive()
                   if row['id'].startswith('tui.session-picker.delete-choice.')}
        self.assertEqual(set(choices), {
            'tui.session-picker.delete-choice.keep',
            'tui.session-picker.delete-choice.delete-conversation-keep-files',
            'tui.session-picker.delete-choice.delete-conversation-and-session-files',
        })
        self.assertIn('Keep (recommended)',
                      choices['tui.session-picker.delete-choice.keep']['feature'])


class InstalledRunner(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='squad runner with spaces ')
        self.addCleanup(self.temp.cleanup)
        # macOS hands out /var/... for a folder whose real path is /private/var/...; compare real paths.
        self.root = Path(self.temp.name).resolve()
        self.binary = self.root / 'installed squad'
        self.binary.write_text('#!/bin/sh\nprintf "squad 1.0.0 (commit ' + '0' * 40 + '; built seeded; target fixture)\\n"\n')
        self.binary.chmod(0o700)
        self.env = dict(PATH=os.defpath, HOME=str(self.root), TERM='dumb', SQUAD_BIN=str(self.binary))

    def test_room_paths_use_real_directory_before_comparing_product_output(self):
        alias = self.root / 'temporary alias'
        target = self.root / 'real temporary directory'
        target.mkdir()
        alias.symlink_to(target, target_is_directory=True)
        room = Room(str(self.binary), alias, {}, SimpleNamespace())
        self.assertEqual(room.root, target.resolve())
        self.assertEqual(room.data, target.resolve() / 'data')
        self.assertEqual(room.home, target.resolve() / 'home')

    def test_pinned_artifact_accepts_an_alias_for_the_same_executable(self):
        alias = self.root / 'binary alias'
        alias.symlink_to(self.binary)
        identity = self.identity()
        identity['executionBinary'] = str(alias)
        artifact = Artifact(str(self.binary), supplied=identity)
        artifact.verify()
        self.assertEqual(artifact.identity['executionBinary'], str(alias))

    def completion_room(self, advertised=None, generated=None):
        promised = ('bash', 'zsh', 'fish', 'powershell', 'elvish')
        advertised = promised if advertised is None else advertised
        generated = promised if generated is None else generated
        test = self

        class ShellRoom:
            data = test.root / 'no session data'

            def invoke(room, *args, code=0, **kwargs):
                if args == ('completions', '--help'):
                    return SimpleNamespace(stdout='[possible values: '+', '.join(advertised)+']', stderr='')
                if args[1] not in generated:
                    test.assertEqual(code, 2, 'missing generation must fail an exit-0 expectation')
                    return SimpleNamespace(stdout='', stderr=f"invalid value {args[1]}; possible values: {', '.join(advertised)}; --help")
                test.assertEqual(code, 0)
                text = 'squad sessions rename delete with-files ' * 10
                if kwargs.get('json_output'):
                    return [dict(command='completions', text=text)]
                return SimpleNamespace(stdout=text, stderr='')

        return ShellRoom()

    def test_completions_accept_all_five_documented_shells(self):
        completions(self.completion_room())

    def test_completions_reject_each_removed_shell(self):
        promised = ('bash', 'zsh', 'fish', 'powershell', 'elvish')
        for missing in promised:
            remaining = tuple(shell for shell in promised if shell != missing)
            with self.subTest(missing=missing), self.assertRaises(AssertionError):
                completions(self.completion_room(advertised=remaining, generated=remaining))

    def test_completions_reject_missing_advertisement_even_when_generation_works(self):
        promised = ('bash', 'zsh', 'fish', 'powershell', 'elvish')
        for missing in promised:
            with self.subTest(missing=missing), self.assertRaises(AssertionError):
                completions(self.completion_room(advertised=tuple(s for s in promised if s != missing)))

    def test_completions_reject_missing_generation_even_when_advertised(self):
        promised = ('bash', 'zsh', 'fish', 'powershell', 'elvish')
        for missing in promised:
            with self.subTest(missing=missing), self.assertRaises(AssertionError):
                completions(self.completion_room(generated=tuple(s for s in promised if s != missing)))

    def test_completions_require_reviewed_contract_for_an_extra_shell(self):
        with self.assertRaises(AssertionError):
            completions(self.completion_room(advertised=('bash','zsh','fish','powershell','elvish','new-shell')))

    def owner(self, name, status, mutation=None):
        script = self.root / name
        script.write_text('#!' + sys.executable + '\n' +
                          'import json,os,sys,hashlib\nfrom pathlib import Path\n' +
                          'identity=json.loads(Path(os.environ["SQUAD_E2E_IDENTITY"]).read_text())\n' +
                          'manifest=json.loads(Path(os.environ["SQUAD_E2E_MANIFEST"]).read_text())\n' +
                          'assert sys.argv[1] == os.environ["SQUAD_BIN"] == os.environ["SQUAD_E2E_BINARY"] == identity["executionBinary"]\n' +
                          'rows=json.loads(Path(os.environ["SQUAD_E2E_REQUIRED_REGISTRY"]).read_text())\n' +
                          'for r in rows:r.update(status=' + repr(status) + ',test="seed")\n' +
                          ('rows.pop()\n' if mutation == 'drop' else '') +
                          'p=Path(os.environ["SQUAD_E2E_RESULTS"]);p.parent.mkdir(parents=True)\n' +
                          'fixture=os.environ.get("SQUAD_E2E_FIXTURE")\n' +
                          'fi={"path":str(Path(fixture).resolve()),"sha256":hashlib.sha256(Path(fixture).read_bytes()).hexdigest()} if fixture and Path(fixture).is_file() else None\n' +
                          ('fi=None\n' if mutation == 'ignore-fixture' else '') +
                          'p.write_text(json.dumps({**identity,"identity":identity,"manifest":manifest,"runValid":True,"fixtureIdentity":fi,"features":rows,"tests":{"seed":{"status":"PASS","commands":[{"exit":0,"binarySha256":identity["binarySha256"]}]}}}))\n' +
                          'print("JSON results: "+str(p))\n')
        script.chmod(0o700)
        return str(script)

    def test_environment_selects_installed_binary_and_forwards_all_owners(self):
        output = self.root / 'all.json'
        self.env.update(SQUAD_E2E_TUI_RUNNER=self.owner('tui owner', 'FAIL'),
                        SQUAD_E2E_MCP_DATA_RUNNER=self.owner('mcp owner', 'NEEDS_DEV_BUILD'))
        banned = self.root / 'no gnu'; banned.mkdir()
        for name in ('xz', 'gawk', 'gsed', 'timeout', 'sha256sum'):
            p = banned / name
            p.write_text('#!/bin/sh\necho forbidden > "' + str(self.root / 'gnu-used') + '"\nexit 99\n')
            p.chmod(0o700)
        self.env['PATH'] = str(banned) + os.pathsep + os.defpath
        result = subprocess.run(['bash', str(HERE / 'run-all.sh'), '--output', str(output)],
                                env=self.env, capture_output=True, text=True, timeout=30)
        self.assertEqual(result.returncode, 1, result.stderr)
        saved = json.loads(output.read_text())
        self.assertEqual(saved['binary'], str(self.binary))
        self.assertEqual(saved['requestedAreas'], ['cli', 'mcp-data', 'tui'])
        self.assertEqual(saved['owners']['tui']['features'][0]['status'], 'FAIL')
        self.assertEqual(saved['owners']['mcp-data']['status'], 'NEEDS_DEV_BUILD')
        self.assertGreater(saved['needsDevBuild'], 0)
        self.assertEqual(saved['owners']['mcp-data']['counts']['NEEDS_DEV_BUILD'],
                         sum(row['area']=='mcp-data' for row in inventory.derive()))
        self.assertFalse((self.root / 'gnu-used').exists())

    def test_conflicting_binary_never_falls_back_to_a_development_build(self):
        other = self.root / 'dev squad'; other.write_bytes(self.binary.read_bytes()); other.chmod(0o700)
        result = subprocess.run([sys.executable, str(HERE / 'run_all.py'), str(other)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 2)
        self.assertIn('different executables', result.stderr)

    def test_missing_fixture_is_counted_as_needing_development_support(self):
        output = self.root / 'missing.json'
        result = subprocess.run([sys.executable, str(HERE / 'suite.py'), '--fixture', str(self.root/'missing fixture'), '--case', 'mode_debate', '--output', str(output)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 1, result.stderr)
        saved = json.loads(output.read_text())
        self.assertEqual(saved['tests']['mode_debate']['status'], 'NEEDS_DEV_BUILD')
        self.assertEqual(saved['tests']['mode_debate']['commands'], [])
        self.assertGreater(saved['counts']['NEEDS_DEV_BUILD'], 0)
        feature = next(f for f in saved['features'] if f['id'] == 'mode.debate')
        self.assertEqual(feature['status'], 'NEEDS_DEV_BUILD')
        self.assertIn('offline test support', feature['reason'])

    def identity(self):
        return dict(binary=str(self.binary), executionBinary=str(self.binary), binarySha256=digest(self.binary),
                    binaryVersion='seeded', sourceCommit='0'*40, identityValid=True)

    def seeded_report(self, root=inventory.ROOT):
        identity = self.identity()
        required = inventory.derive()
        coverage = json.loads((HERE/'coverage.json').read_text())
        manifest = capture_manifest(identity, None, required, coverage, inventory.NOT_APPLICABLE, root=root)
        rows = [dict(r, status='NOT_APPLICABLE' if r['id'] in inventory.NOT_APPLICABLE else 'PASS',
                     reason=inventory.NOT_APPLICABLE.get(r['id']), test=coverage.get(r['id'],'seed')) for r in required]
        report = dict(identity, identity=identity, features=rows,
                      manifest=manifest,
                      runValid=True, headlessDriverSha256=digest(HERE/'suite.py'),
                      tests={name: {'status':'PASS', 'commands':[{'exit':0,'binarySha256':identity['binarySha256'],
                                                              'args':[], 'stdout':'', 'stderr':''}]}
                             for name in set(coverage.values()) | {'seed'}})
        return required, identity, report

    def recorded_checkout(self):
        root = self.root/'isolated checkout'
        shutil.copytree(HERE, root/'scripts/e2e', ignore=shutil.ignore_patterns('__pycache__','*.pyc'))
        for source in (inventory.ROOT/'crates').glob('*/src/**/*.rs'):
            destination = root/source.relative_to(inventory.ROOT)
            destination.parent.mkdir(parents=True,exist_ok=True)
            shutil.copy2(source,destination)
        required,identity,report = self.seeded_report(root)
        recorded = self.root/'recorded.json';recorded.write_text(json.dumps(report))
        command = [sys.executable,str(root/'scripts/e2e/collect.py'),str(recorded),'--output']
        baseline = subprocess.run(command+[str(self.root/'baseline')],capture_output=True,text=True,timeout=30)
        self.assertEqual(baseline.returncode,0,baseline.stderr)
        return root, report, command

    def test_collector_refuses_helper_assertion_edited_after_recording(self):
        root,report,command = self.recorded_checkout()
        helper = root/'scripts/e2e/observations.py'
        before = helper.read_text()
        after = before.replace("assert output.stdout == '' and output.stderr == ''", 'assert True')
        self.assertNotEqual(before,after)
        helper.write_text(after)
        output = self.root/'changed helper'
        result = subprocess.run(command+[str(output)],capture_output=True,text=True,timeout=30)
        self.assertNotEqual(result.returncode,0)
        self.assertIn('run manifest files changed',result.stderr)
        self.assertIn('observations.py',result.stderr)
        self.assertFalse((output/'cli-results.json').exists())

    def test_collector_refuses_new_feature_mapped_to_an_old_passing_case(self):
        root,report,command = self.recorded_checkout()
        feature = 'cli.command.squad.seeded-contract'
        surface = root/'scripts/e2e/cli-surface.json'
        rows = json.loads(surface.read_text())
        rows.append(dict(id=feature,feature='squad seeded-contract',area='cli'))
        surface.write_text(json.dumps(rows))
        coverage = root/'scripts/e2e/coverage.json'
        mapping = json.loads(coverage.read_text());mapping[feature]='send_resume_export'
        coverage.write_text(json.dumps(mapping))
        self.assertEqual(report['tests']['send_resume_export']['status'],'PASS')
        with self.assertRaisesRegex(AssertionError,'did not exist in the run manifest'):
            recorded_mapping(report['manifest'],feature,'send_resume_export')
        output = self.root/'new contract'
        result = subprocess.run(command+[str(output)],capture_output=True,text=True,timeout=30)
        self.assertNotEqual(result.returncode,0)
        self.assertIn('run manifest files changed',result.stderr)
        self.assertFalse((output/'cli-results.json').exists())

    def test_manifest_pins_fixture_bytes_and_absent_external_runners(self):
        required,identity,report=self.seeded_report()
        fixture=self.root/'fixture';fixture.write_text('recorded fixture')
        missing=self.root/'not yet present runner'
        contract=report['manifest']['contract']
        manifest=capture_manifest(identity,fixture,required,contract['coverage'],inventory.NOT_APPLICABLE,
                                  external_paths=[missing])
        def verify():
            validate_manifest(manifest,identity,required,contract['coverage'],inventory.NOT_APPLICABLE)
        verify()
        fixture.write_text('changed fixture')
        with self.assertRaisesRegex(AssertionError,'fixture/runner changed'):
            verify()
        fixture.write_text('recorded fixture');verify()
        missing.write_text('new runner after recording')
        with self.assertRaisesRegex(AssertionError,'fixture/runner changed'):
            verify()

    def test_binary_swap_mid_run_fails_and_invalidates_identity(self):
        marker = self.root / 'version captured'
        version = 'squad 1.0.0 (commit ' + '0'*40 + '; built seed; target fixture)'
        self.binary.write_text('#!' + sys.executable + '\nfrom pathlib import Path\n' +
            'marker=Path(' + repr(str(marker)) + ')\n' +
            'if marker.exists():\n Path(' + repr(str(self.binary)) + ').write_text("swapped executable")\n' +
            'else:marker.write_text("captured")\n' + 'print(' + repr(version) + ')\n')
        output = self.root / 'swapped.json'
        result = subprocess.run([sys.executable,str(HERE/'suite.py'),'--case','version_identity','--output',str(output)],
                                env=self.env,capture_output=True,text=True,timeout=15)
        self.assertEqual(result.returncode,1,result.stderr)
        saved=json.loads(output.read_text())
        self.assertFalse(saved['identityValid'])
        self.assertEqual(saved['tests']['version_identity']['status'],'FAIL')
        self.assertIn('SHA-256 changed',saved['identityError'])

    def test_collector_rejects_mixed_hashes_at_the_same_binary_path(self):
        required,identity,report=self.seeded_report()
        report['headlessDriverSha256']=digest(HERE/'suite.py')
        pinned_identity([report])
        changed=copy.deepcopy(report)
        changed['identity']['binarySha256']='f'*64
        with self.assertRaisesRegex(AssertionError,'different candidate hashes'):
            pinned_identity([report,changed])

    def test_exact_registry_and_candidate_identity_are_required(self):
        required,identity,report=self.seeded_report()
        validate_report(report,required,identity)
        mutations=[]
        dropped=copy.deepcopy(report);dropped['features'].pop();mutations.append(dropped)
        duplicate=copy.deepcopy(report);duplicate['features'].append(duplicate['features'][0]);mutations.append(duplicate)
        wrong=copy.deepcopy(report);wrong['identity']['binarySha256']='f'*64;mutations.append(wrong)
        no_commit=copy.deepcopy(report);no_commit['identity']['sourceCommit']=None;mutations.append(no_commit)
        unproved=copy.deepcopy(report);unproved['tests']={};mutations.append(unproved)
        for mutated in mutations:
            with self.subTest(mutation=mutated['features'][-1]['id']),self.assertRaises(AssertionError):
                validate_report(mutated,required,identity)

    def test_delegated_gaps_and_xfails_never_exit_green(self):
        required,identity,report=self.seeded_report()
        self.assertTrue(final_green(report['features'],required,inventory.NOT_APPLICABLE))
        for status in ('DELEGATED','GAP','XFAIL','NOT_RUN','NEEDS_DEV_BUILD'):
            rows=copy.deepcopy(report['features'])
            next(r for r in rows if r['id'] not in inventory.NOT_APPLICABLE)['status']=status
            self.assertFalse(final_green(rows,required,inventory.NOT_APPLICABLE),status)

    def test_owner_nonzero_exit_cannot_hide_behind_all_pass_rows(self):
        required,identity,report=self.seeded_report()
        report.update(owners={'tui':dict(status='PASS',exit=0)},cliExitCode=0,acceptanceErrors={})
        self.assertTrue(aggregate_green(report,report['features'],required,inventory.NOT_APPLICABLE))
        report['owners']['tui']['exit']=1
        self.assertFalse(aggregate_green(report,report['features'],required,inventory.NOT_APPLICABLE))
        report['owners']['tui'].update(exit=0,status='FAIL')
        self.assertFalse(aggregate_green(report,report['features'],required,inventory.NOT_APPLICABLE))

    def test_owner_omitting_a_registry_row_is_rejected_in_a_process(self):
        output=self.root/'dropped.json';self.env['SQUAD_E2E_TUI_RUNNER']=self.owner('partial owner','PASS','drop')
        result=subprocess.run(['bash',str(HERE/'run-all.sh'),'--areas','tui','--output',str(output)],
                              env=self.env,capture_output=True,text=True,timeout=15)
        saved=json.loads(output.read_text())
        self.assertEqual(result.returncode,1)
        self.assertFalse(saved['accepted'])
        self.assertIn('registry mismatch',saved['owners']['tui']['reason'])

    def test_ignored_explicit_fixture_fails_loudly(self):
        fixture=self.root/'explicit fixture';fixture.write_text('#!/bin/sh\nexit 0\n');fixture.chmod(0o700)
        self.env.update(SQUAD_E2E_FIXTURE=str(fixture),SQUAD_E2E_TUI_RUNNER=self.owner('ignoring owner','PASS','ignore-fixture'))
        output=self.root/'ignored.json'
        result=subprocess.run(['bash',str(HERE/'run-all.sh'),'--areas','tui','--output',str(output)],
                              env=self.env,capture_output=True,text=True,timeout=15)
        saved=json.loads(output.read_text())
        self.assertEqual(result.returncode,1)
        self.assertIn('SQUAD_E2E_FIXTURE',saved['owners']['tui']['reason'])
        self.assertEqual(saved['owners']['tui']['status'],'FAIL')

    def test_missing_explicit_fixture_is_not_silently_replaced(self):
        self.env.update(SQUAD_E2E_FIXTURE=str(self.root/'missing requested fixture'),
                        SQUAD_E2E_TUI_RUNNER=self.owner('unused owner','PASS'))
        output=self.root/'missing-explicit.json'
        result=subprocess.run(['bash',str(HERE/'run-all.sh'),'--areas','tui','--output',str(output)],
                              env=self.env,capture_output=True,text=True,timeout=15)
        saved=json.loads(output.read_text())
        self.assertEqual(result.returncode,1)
        self.assertIn('explicit SQUAD_E2E_FIXTURE',saved['acceptanceErrors']['fixture'])
        self.assertEqual(saved['owners']['tui']['status'],'NEEDS_DEV_BUILD')

    def observations_db(self,queued=False):
        db=sqlite3.connect(':memory:');self.addCleanup(db.close)
        db.executescript('CREATE TABLE events(id TEXT,kind TEXT,payload TEXT);CREATE TABLE work(work_id TEXT,kind TEXT,target TEXT,trigger_event_id TEXT,status TEXT,error_json TEXT,attempt INTEGER);')
        db.execute('INSERT INTO events VALUES (?,?,?)',('r','user.message',json.dumps({'text':'@member0 quiet'})))
        db.execute('INSERT INTO work VALUES (?,?,?,?,?,?,?)',('w','reply','member0','r','queued' if queued else 'completed',None,0))
        if not queued:db.execute('INSERT INTO events VALUES (?,?,?)',('f','message.final',json.dumps({'workId':'w','triggerEventId':'r','content':'SOURCE_fixture/member0'})))
        return db

    def test_quiet_and_deferred_cannot_pass_without_specific_saved_work(self):
        db=self.observations_db();quiet_send(SimpleNamespace(stdout='',stderr=''),db,'@member0 quiet')
        with self.assertRaises(AssertionError):quiet_send(SimpleNamespace(stdout='leak',stderr=''),db,'@member0 quiet')
        db.execute("UPDATE work SET status='queued'")
        with self.assertRaises(AssertionError):quiet_send(SimpleNamespace(stdout='',stderr=''),db,'@member0 quiet')
        queued=self.observations_db(True);ack=[dict(type='ack',requestId='r',eventIds=['r'],cursor='1')]
        deferred_ack(ack,queued,'@member0 quiet')
        with self.assertRaises(AssertionError):deferred_ack(ack+[{'type':'usage.total'}],queued,'@member0 quiet')
        queued.execute('DELETE FROM events')
        with self.assertRaises(AssertionError):deferred_ack(ack,queued,'@member0 quiet')

    def test_bus_rows_must_prove_request_commits_and_body_policy(self):
        def row(kind,fields):return dict(timestamp_ms=1,kind=kind,fields=fields)
        rows=[row('request',{'request_id':'r'}),row('commit',{'event_id':'r','seq':1,'commit_size':1}),row('mailbox',{'executor':'member0'}),row('body',{'text':'bus'}),row('body',{'text':'SOURCE_fixture/member0'})]
        bus_log(rows,'r','bus',True)
        for bad in ([r for r in rows if r['kind']!='request'],[r for r in rows if r['kind']!='body']):
            with self.assertRaises(AssertionError):bus_log(bad,'r','bus',True)
        with self.assertRaises(AssertionError):bus_log(rows,'r','bus',False)

    def test_exit_categories_and_doctor_checks_are_specific(self):
        with self.assertRaises(AssertionError):json_error([{'type':'error','error':{'code':'INTERNAL_ERROR','message':'failed'}}],'DAILY_MAX_REACHED')
        with self.assertRaises(AssertionError):doctor_check('Overall: PASS\nUnrelated: PASS','OpenRouter key validity','PASS')
        coverage=json.loads((HERE/'coverage.json').read_text())
        for label in ('diagnostics','logging','model-resolution','online-checks'):
            self.assertEqual(coverage['cli.doctor.'+label],'doctor_faults')

    def test_palette_origin_mutation_is_rejected(self):
        rows=inventory.derive();inventory.validate_palette_origins(rows)
        changed=copy.deepcopy(next(r for r in rows if r['id'].startswith('tui.palette.mode.')))
        changed['source']='crates/squad-cli/src/mcp/mod.rs:1'
        with self.assertRaisesRegex(AssertionError,'palette origin'):
            inventory.validate_palette_origins([changed])


if __name__ == '__main__':
    unittest.main()
