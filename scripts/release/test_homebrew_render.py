"""Packaging contracts: real digests, fail-closed production, explicit local scope."""
import hashlib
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
            (root / 'target/distrib/squad-cli-aarch64-apple-darwin.tar.xz').write_bytes(b'local fixture archive')
            self.assertNotEqual(self.render(root, '--base-url', 'http://127.0.0.1:1234').returncode, 0)
            self.assertEqual(self.render(root, '--rehearsal-target', 'aarch64-apple-darwin', '--base-url', 'http://127.0.0.1:1234').returncode, 0)
            formula = (root / 'target/homebrew/squad.rb').read_text()
            self.assertIn('LOCAL REHEARSAL ONLY', formula)
            self.assertIn('http://127.0.0.1:1234/squad-cli-aarch64-apple-darwin.tar.xz', formula)
            self.assertNotIn('on_linux', formula)
            self.assertNotRegex(formula, r'@[A-Z0-9_]+@')
            self.assertNotIn('\n\n\n', formula)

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
