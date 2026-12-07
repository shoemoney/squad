"""Run with: python3 -m unittest scripts/test_release_notes.py"""
import importlib.util
import subprocess
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("release_notes", HERE / "release-notes.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

MANIFEST = '[workspace.package]\nversion = "1.2.3"\n'
LOG = "# Changelog\n\n## [Unreleased]\n\n## [1.2.3] - 2026-01-01\n\nShipped.\n\n## [1.2.2]\n\nOld.\n"


class ReleaseNotes(unittest.TestCase):
    def test_prints_only_the_requested_section(self):
        out = mod.release_notes("v1.2.3", LOG, MANIFEST)
        self.assertIn("Shipped.", out)
        self.assertNotIn("Old.", out)

    def test_a_missing_section_is_refused(self):
        with self.assertRaises(ValueError):
            mod.release_notes("v1.2.3", "## [1.2.2]\n\nOld.\n", MANIFEST)

    def test_this_repository_has_a_changelog_the_script_can_read(self):
        root = HERE.parent
        self.assertTrue((root / "CHANGELOG.md").is_file())

    def test_a_missing_changelog_is_a_clean_error_not_a_traceback(self):
        import tempfile, shutil
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "scripts").mkdir()
            shutil.copy(HERE / "release-notes.py", Path(d) / "scripts")
            (Path(d) / "Cargo.toml").write_text(MANIFEST)
            r = subprocess.run([sys.executable, str(Path(d) / "scripts/release-notes.py"), "v1.2.3"],
                               capture_output=True, text=True)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("Release blocked", r.stderr)
        self.assertNotIn("Traceback", r.stderr)


if __name__ == "__main__":
    unittest.main()
