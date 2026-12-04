import asyncio
import json
from pathlib import Path
import sqlite3
import subprocess
import tempfile
import types
import unittest

import cli_platform_rows as cli
import mcp_contract_rows as mcp
import verify_release as gate

class ContractRows(unittest.TestCase):
    def test_unix_variable_is_read_by_encoding_guard(self):
        with tempfile.TemporaryDirectory() as directory:
            calls=[]
            def invoke(command,**kwargs):
                calls.append(kwargs['env'])
                invalid=b'APPDATA' in kwargs['env']
                return subprocess.CompletedProcess(command,1 if invalid else 0,b'APPDATA must contain valid UTF-8.' if invalid else b'',b'')
            self.assertEqual(cli.observe(Path('/shipping/squad'),'APPDATA',Path(directory),invoke)['status'],'PASS')
            self.assertEqual(calls[1][b'APPDATA'],b'never-echo-invalid-value-\xff')
            def ignores_invalid(*args,**kwargs):return subprocess.CompletedProcess(args,0,b'',b'')
            with self.assertRaises(AssertionError):cli.observe(Path('/shipping/squad'),'APPDATA',Path(directory),ignores_invalid)

    def test_runtime_proof_cannot_rescue_failure_or_missing_row(self):
        proof={'features':{'env.APPDATA':dict(status='PASS')}}
        for features in ({'env.APPDATA':dict(status='FAIL')},{}):
            result=gate.apply_shipping_proofs(dict(features=features),proof,['env.APPDATA'])
            self.assertNotEqual(result['features']['env.APPDATA']['status'],'PASS')
        result=gate.apply_shipping_proofs(dict(features={'env.APPDATA':dict(status='NOT_APPLICABLE')}),proof,['env.APPDATA'])
        self.assertEqual(result['features']['env.APPDATA']['status'],'PASS')
        self.assertIn('legacy_inventory_projection',result['features']['env.APPDATA'])

    def schema_module(self,mutate,early=False):
        m=types.SimpleNamespace(CURRENT_SCHEMA=7,BINARY=Path('/shipping/squad'),RELEASE_EVIDENCE={})
        class Provider:
            async def __aenter__(self):return self
            async def __aexit__(self,*args):pass
        class Server:
            def __init__(self,directory,*args,**kwargs):self.root=Path(directory)/'room'
            async def __aenter__(self):
                if early and (self.root/'sessions/id/squad.db').exists():
                    self.process=types.SimpleNamespace(returncode=4)
                    (self.root.parent/'stdio-stderr.log').write_text('Newer store schema; upgrade Squad')
                    raise RuntimeError('MCP exited before initialize')
                return self
            async def __aexit__(self,*args):pass
            async def tool(self,name,args,error=False):
                dbpath=self.root/'sessions/id/squad.db'
                if not error:
                    dbpath.parent.mkdir(parents=True)
                    with sqlite3.connect(dbpath) as db:db.execute('PRAGMA user_version=7')
                    db.close()
                    (self.root/'sessions.db').write_bytes(b'index')
                    return {}
                with sqlite3.connect(dbpath) as db:assert db.execute('PRAGMA user_version').fetchone()[0]==8
                db.close()
                if mutate:(self.root/'sessions.db').write_bytes(b'changed')
                return dict(message='Newer data; upgrade Squad')
        m.Provider=Provider;m.Server=Server
        return m

    def test_schema_plus_one_preserves_all_store_files(self):
        m=self.schema_module(False);asyncio.run(mcp.newer_schema(m))
        self.assertEqual(m.RELEASE_EVIDENCE['candidatePlusOne']['dataSchema'],8)
        with self.assertRaisesRegex(AssertionError,'changed store'):
            asyncio.run(mcp.newer_schema(self.schema_module(True)))

    def test_only_named_pid_leases_may_change(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);(root/'sessions/id').mkdir(parents=True)
            leases=['sessions.lock','sessions/id/main.lock']
            for name in leases:(root/name).write_bytes(b'123')
            (root/'saved').write_bytes(b'payload')
            before=mcp.saved_data_snapshot(root,leases)
            for name in leases:(root/name).write_bytes(b'456')
            self.assertEqual(before,mcp.saved_data_snapshot(root,leases))
            (root/'sessions.lock').write_bytes(b'456 secret')
            with self.assertRaises(AssertionError):mcp.saved_data_snapshot(root,leases)
            (root/'sessions.lock').write_bytes(b'456');(root/'sessions.lock').chmod(0o400)
            self.assertNotEqual(before,mcp.saved_data_snapshot(root,leases))
            (root/'sessions.lock').chmod(0o644);(root/'other.lock').write_bytes(b'456')
            self.assertNotEqual(before,mcp.saved_data_snapshot(root,leases))

    def test_presence_is_gap_not_waiver_even_if_none_omission_passes(self):
        m=types.SimpleNamespace(RELEASE_EVIDENCE={'candidatePlusOne':{'unchanged':True}},RESULTS={'data-newer-schema-diagnostic':dict(status='PASS'),'mcp-stdio-startup-no-probes':dict(status='PASS'),'mcp-http-startup-no-probes':dict(status='PASS')},inventory_results=lambda:None,write_report=lambda:0)
        mcp.install(m);m.write_report()
        self.assertEqual(m.RESULTS['mcp-output-presence-error-code']['status'],'GAP')
        self.assertEqual(m.RESULTS['data-older-binary-newer-schema']['status'],'PASS')

    def test_missing_byte_proof_cannot_inherit_a_projected_pass(self):
        m=types.SimpleNamespace(RELEASE_EVIDENCE={},RESULTS={'data-newer-schema-diagnostic':dict(status='PASS')},inventory_results=lambda:None,write_report=lambda:0)
        mcp.install(m);m.write_report()
        self.assertEqual(m.RESULTS['data-older-binary-newer-schema']['status'],'NOT_RUN')

    def test_policy_withholds_unobserved_development_approvals(self):
        policy=json.loads(Path(gate.__file__).with_name('row-policy.json').read_text())
        for key in ('mcp-material-directory-swap','mcp-output-task-error'):
            self.assertEqual(policy['mcp-data'][key]['execution'],'shipping')
            self.assertEqual(policy['mcp-data'][key]['approval_gap']['status'],'NOT_APPROVED')
        for key in ('env.APPDATA','env.LOCALAPPDATA'):
            self.assertNotIn('not_applicable',policy['cli'][key])
            self.assertIn('shipping_adapter',policy['cli'][key])

    def test_schema_startup_refusal_is_valid_before_mcp_initialize(self):
        m=self.schema_module(False,early=True);asyncio.run(mcp.newer_schema(m))
        self.assertEqual(m.RELEASE_EVIDENCE['candidatePlusOne']['refusal'],'startup-exit-4')
