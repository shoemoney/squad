"""Packaging contracts: real digests, fail-closed production, explicit local scope."""
import hashlib
import io
import json
import tarfile
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]


class Renderer(unittest.TestCase):
    def test_production_requires_both_archives_and_renders_their_digests(self):
        with tempfile.TemporaryDirectory() as directory:
            root = self.prepare(directory)
            artifacts = root / 'target/distrib'
            mac = artifacts / 'squad-cli-aarch64-apple-darwin.tar.xz'
            mac.write_bytes(b'mac fixture archive')
            result = self.render(root)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse((root / 'target/homebrew/squad.rb').exists())
            linux = artifacts / 'squad-cli-x86_64-unknown-linux-gnu.tar.xz'
            linux.write_bytes(b'linux fixture archive')
            self.assertEqual(self.render(root).returncode, 0)
            formula = (root / 'target/homebrew/squad.rb').read_text()
            for archive in (mac, linux):
                self.assertIn(hashlib.sha256(archive.read_bytes()).hexdigest(), formula)
            self.assertNotIn('@SHA256', formula)

    def test_local_render_is_explicit_and_omits_unbuilt_platform(self):
        with tempfile.TemporaryDirectory() as directory:
            root = self.prepare(directory)
            self.archive(root / 'target/distrib/squad-cli-aarch64-apple-darwin.tar.xz')
            self.assertNotEqual(self.render(root, '--base-url', 'http://127.0.0.1:1234').returncode, 0)
            self.assertEqual(self.render(root, '--rehearsal-target', 'aarch64-apple-darwin', '--base-url', 'http://127.0.0.1:1234').returncode, 0)
            formula = (root / 'target/homebrew/squad.rb').read_text()
            self.assertIn('LOCAL REHEARSAL ONLY', formula)
            self.assertIn('http://127.0.0.1:1234/squad-cli-aarch64-apple-darwin.tar.xz', formula)
            self.assertNotIn('on_linux', formula)
            self.assertNotRegex(formula, r'@[A-Z0-9_]+@')
            self.assertNotIn('\n\n\n', formula)

    def test_local_two_platform_formula_requires_both_real_inputs(self):
        with tempfile.TemporaryDirectory() as directory:
            root=self.prepare(directory)
            artifacts=root/'target/distrib'
            self.archive(artifacts/'squad-cli-aarch64-apple-darwin.tar.xz')
            self.assertNotEqual(self.render(root,'--rehearsal','--base-url','http://127.0.0.1:49195').returncode,0)
            self.assertFalse((root/'target/homebrew/squad.rb').exists())
            self.archive(artifacts/'squad-cli-x86_64-unknown-linux-gnu.tar.xz')
            result=self.render(root,'--rehearsal','--base-url','http://127.0.0.1:49195')
            self.assertEqual(result.returncode,0,result.stderr)
            formula=(root/'target/homebrew/squad.rb').read_text()
            self.assertIn('on_macos',formula);self.assertIn('on_linux',formula)
            self.assertIn('LOCAL REHEARSAL ONLY',formula)
            for path in artifacts.glob('*.tar.xz'):
                self.assertIn(hashlib.sha256(path.read_bytes()).hexdigest(),formula)
                self.assertIn('http://127.0.0.1:49195/'+path.name,formula)

    def test_rehearsal_version_comes_from_bound_binary_receipt(self):
        with tempfile.TemporaryDirectory() as directory:
            root=self.prepare(directory)
            path=root/'target/distrib/squad-cli-aarch64-apple-darwin.tar.xz'
            self.archive(path)
            result=self.render(root,'--rehearsal-target','aarch64-apple-darwin')
            self.assertEqual(result.returncode,0,result.stderr)
            self.assertIn('version "0.9.0-beta.1"',(root/'target/homebrew/squad.rb').read_text())
            self.archive(path,bad_hash=True)
            self.assertNotEqual(self.render(root,'--rehearsal-target','aarch64-apple-darwin').returncode,0)

    def test_two_platform_versions_must_match(self):
        with tempfile.TemporaryDirectory() as directory:
            root=self.prepare(directory)
            artifacts=root/'target/distrib'
            self.archive(artifacts/'squad-cli-aarch64-apple-darwin.tar.xz')
            self.archive(artifacts/'squad-cli-x86_64-unknown-linux-gnu.tar.xz',version='1.0.0')
            self.assertNotEqual(self.render(root,'--rehearsal').returncode,0)

    def test_two_platform_source_commits_must_match(self):
        with tempfile.TemporaryDirectory() as directory:
            root=self.prepare(directory)
            artifacts=root/'target/distrib'
            self.archive(artifacts/'squad-cli-aarch64-apple-darwin.tar.xz')
            self.archive(artifacts/'squad-cli-x86_64-unknown-linux-gnu.tar.xz',commit='b'*40)
            self.assertNotEqual(self.render(root,'--rehearsal').returncode,0)

    def archive(self,path,bad_hash=False,version='0.9.0-beta.1',commit='a'*40):
        target=path.name.removeprefix('squad-cli-').removesuffix('.tar.xz')
        binary=b'fixture binary'
        pin={'source_commit':commit,'artifact':{'sha256': '0'*64 if bad_hash else hashlib.sha256(binary).hexdigest(),
             'version':'squad '+version+' (commit '+commit+'; built fixture; target '+target+')', 'target':target}}
        with tarfile.open(path,'w:xz') as archive:
            for name,data in [('squad',binary),('cli-inventory.json',json.dumps(pin).encode())]:
                member=tarfile.TarInfo('squad-cli-'+target+'/'+name);member.size=len(data)
                archive.addfile(member,io.BytesIO(data))

    def prepare(self, directory):
        root = Path(directory)
        (root / 'dist/homebrew').mkdir(parents=True)
        (root / 'target/distrib').mkdir(parents=True)
        for name in ('render.py', 'squad.rb'):
            shutil.copy2(ROOT / 'dist/homebrew' / name, root / 'dist/homebrew' / name)
        shutil.copy2(ROOT / 'Cargo.toml', root / 'Cargo.toml')
        return root

    def render(self, root, *args):
        return subprocess.run([sys.executable, root / 'dist/homebrew/render.py', *args], capture_output=True, text=True)


if __name__ == '__main__':
    unittest.main()
