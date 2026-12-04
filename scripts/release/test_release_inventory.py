import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT=Path(__file__).resolve().parents[2]
class Inventory(unittest.TestCase):
    def test_clean_source_generation_and_policy_pin(self):
        with tempfile.TemporaryDirectory() as directory:
            output=Path(directory)/'FEATURES.md'
            result=subprocess.run([sys.executable, str(ROOT/'scripts/release/prepare_inventory.py'), '--root',str(ROOT),'--output',str(output)],capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stderr)
            manifest=json.loads(output.with_name('cli-inventory.json').read_text())
            self.assertEqual(manifest['inventory_sha256'],hashlib.sha256(output.read_bytes()).hexdigest())
            self.assertEqual(set(manifest['ids']),set(json.loads((ROOT/'scripts/release/row-policy.json').read_text())['cli']))
            self.assertIn('scripts/e2e/cli-surface.json',manifest['inputs'])
            self.assertEqual(manifest['source_commit'],subprocess.check_output(['git','-C',str(ROOT),'rev-parse','HEAD'],text=True).strip())

    def test_packaged_inventory_cannot_change_commit_or_denominator(self):
        import verify_release as verify
        expected=dict(source_commit='1'*40,ids=['one'],inventory_sha256='hash')
        for actual in ({},dict(expected,source_commit='2'*40),dict(expected,ids=[])):
            with self.assertRaises(RuntimeError):
                verify.check_inventory_manifest(actual,expected)
        with self.assertRaises(RuntimeError):verify.check_inventory_manifest(expected,expected)

    def test_third_review_source_pin_alone_is_not_artifact_proof(self):
        import verify_release as verify
        source=dict(source_commit='1'*40,ids=['one'],inventory_sha256='hash')
        with self.assertRaises(RuntimeError):verify.check_inventory_manifest(dict(source),source)

    def test_final_binding_rejects_different_bytes_version_and_target(self):
        import verify_release as verify
        with tempfile.TemporaryDirectory() as directory:
            binary=Path(directory)/'squad';binary.write_bytes(b'candidate')
            source=dict(source_commit='1'*40,ids=['one'])
            target = 'x86_64-unknown-linux-gnu'
            version = f'squad 1.0.0 (commit {source["source_commit"]}; built 2026-12-04T00:00:00Z; target {target})'
            binding=dict(sha256=hashlib.sha256(binary.read_bytes()).hexdigest(),version=version,target=target)
            actual=dict(source,artifact=binding)
            verify.check_inventory_manifest(actual,source,binary,version,target)
            for field,value in [('sha256','0'*64),('version','other'),('target','other')]:
                with self.assertRaises(RuntimeError):verify.check_inventory_manifest(dict(source,artifact=dict(binding,**{field:value})),source,binary,version,target)
            for wrong in (version.replace(target, 'aarch64-apple-darwin'), version.split('; target')[0] + ')'):
                with self.assertRaisesRegex(RuntimeError, 'embedded binary target'):
                    verify.check_inventory_manifest(dict(actual, artifact=dict(binding, version=wrong)), source, binary, wrong, target)
            binary.write_bytes(b'substituted')
            with self.assertRaises(RuntimeError):verify.check_inventory_manifest(actual,source,binary,version,target)
