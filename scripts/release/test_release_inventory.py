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
        verify.check_inventory_manifest(expected,expected)
