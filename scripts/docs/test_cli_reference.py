"""Capture provenance regression without executing the app."""
import importlib.util
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location(
    "cli_reference", Path(__file__).resolve().parents[1] / "generate-cli-reference.py")
generator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(generator)


class CaptureIdentity(unittest.TestCase):
    def test_fresh_capture_uses_supplied_binary_identity(self):
        for version in ("squad 1.0.0 (commit abc)", "squad 1.1.0 (commit xyz)"):
            with self.subTest(version=version), patch.object(
                generator.subprocess, "check_output", return_value=version + "\n"
            ) as version_call, patch.object(
                generator.subprocess, "run",
                return_value=subprocess.CompletedProcess([], 0, stdout="Fixture help\n")
            ):
                rendered = generator.generate(Path("/synthetic/not-executed"))
                self.assertIn(version, rendered)
                self.assertNotIn("61613deb0", rendered)
                self.assertNotIn("{{capture_identity}}", rendered)
                self.assertEqual(version_call.call_args.args[0][-1], "--version")


if __name__ == "__main__":
    unittest.main()
