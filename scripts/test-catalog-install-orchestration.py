"""Offline failure/duplicate checks for install and catalog orchestration."""
import contextlib
import io
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent.parent


class Orchestration(unittest.TestCase):
    def install_matrix(self, fail_debian):
        calls = []

        def docker(args, **kwargs):
            calls.append(args)
            failed = fail_debian and args[1] == "run" and "debian:stable-slim" in args
            return SimpleNamespace(returncode=int(failed))

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "docs/reports/v0.9.0-catalog-install").mkdir(parents=True)
            with patch.object(Path, "cwd", return_value=root), patch.object(
                subprocess, "run", side_effect=docker
            ), patch.object(sys, "argv", ["matrix", "archive"]), contextlib.redirect_stdout(
                io.StringIO()
            ), contextlib.redirect_stderr(io.StringIO()):
                status = 0
                try:
                    runpy.run_path(
                        str(ROOT / "docs/reports/v0.9.0-catalog-install/run-install-matrix.py"),
                        run_name="__main__",
                    )
                except SystemExit as stopped:
                    status = stopped.code
            self.assertEqual(status, int(fail_debian))
        self.assertEqual(sum(args[1] == "run" for args in calls), 3)
        self.assertEqual(sum(args[1:3] == ["rm", "-f"] for args in calls), 3)
        return calls

    def test_failed_install_continues_cleans_up_and_exits_nonzero(self):
        calls = self.install_matrix(True)
        self.assertTrue(any("fedora:latest" in args for args in calls))

    def test_successful_install_matrix_exits_zero(self):
        self.install_matrix(False)

    def test_older_catalog_proposal_blocks_after_thirty_unrelated_prs(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            heads = [f"feature/unrelated-{i}" for i in range(31)] + [
                "automation/model-catalog-previous"
            ]
            gh = root / "gh"
            gh.write_text(
                "#!/usr/bin/env python3\n"
                "import json,os,sys\n"
                "heads=json.loads(os.environ['TEST_HEADS'])\n"
                "if sys.argv[1]=='api':\n"
                " assert '--paginate' in sys.argv\n"
                " assert 'repos/fixture/repo/pulls?state=open&per_page=100' in sys.argv\n"
                " for head in heads:\n"
                "  if head.startswith('automation/model-catalog'): print(head)\n"
                "elif sys.argv[1:3]==['pr','list']:\n"
                " print(sum(h.startswith('automation/model-catalog') for h in heads[:30]))\n"
                "else: raise SystemExit('unexpected GitHub mutation')\n"
            )
            gh.chmod(0o700)
            for name in ("curl", "git"):
                script = root / name
                script.write_text("#!/bin/sh\necho 'unexpected external action' >&2\nexit 78\n")
                script.chmod(0o700)
            env = dict(
                os.environ,
                PATH=str(root) + os.pathsep + os.environ["PATH"],
                GH_REPO="fixture/repo",
                DEFAULT_BRANCH="main",
                TEST_HEADS=json.dumps(heads),
            )
            result = subprocess.run(
                ["bash", str(ROOT / "scripts/propose-model-catalog.sh")],
                cwd=root, env=env, capture_output=True, text=True,
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("already open", result.stdout)


if __name__ == "__main__":
    unittest.main()
