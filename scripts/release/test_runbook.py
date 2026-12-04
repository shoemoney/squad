"""Parse documented commands without executing controllers, builds or providers."""
import contextlib
import io
import os
from pathlib import Path
import shlex
import tempfile
import unittest
from unittest.mock import patch

import yaml

from verify_release import arguments

ROOT = Path(__file__).resolve().parents[2]
OVERRIDES = (
    'SQUAD_VERIFY_FIXTURE', 'SQUAD_VERIFY_TOOLS_MANIFEST',
    'SQUAD_VERIFY_MCP_TESTS', 'SQUAD_VERIFY_PTY_HARNESS',
)


def published_commands():
    text = (ROOT / 'docs/release/v1.0.0-runbook.md').read_text()
    start = '<!-- published-verification-commands:start -->'
    end = '<!-- published-verification-commands:end -->'
    if text.count(start) != 1 or text.count(end) != 1:
        raise AssertionError('published commands need one marked snippet')
    snippet = text.split(start)[1].split(end)[0]
    commands = []
    for line in snippet.splitlines():
        if line.strip() and not line.startswith(('#', '```')):
            commands.append(shlex.split(line))
    return commands


class Runbook(unittest.TestCase):
    def test_exact_published_commands_parse_with_clean_environment(self):
        commands = published_commands()
        self.assertEqual(len(commands), 4)
        platforms = []
        for command in commands:
            with self.subTest(command=command):
                # Only this explicit env -u grammar is accepted: shell operators,
                # assignments, extra executables or flags cannot escape the parser.
                expected_prefix = ['env']
                for key in OVERRIDES:
                    expected_prefix += ['-u', key]
                self.assertEqual(command[:9], expected_prefix)
                self.assertEqual(command[9], 'scripts/release/verify-release.sh')
                env = {key: '/inherited/rehearsal/helper' for key in OVERRIDES}
                for key in command[2:9:2]:
                    env.pop(key)
                with patch.dict(os.environ, env, clear=True):
                    parsed = arguments(command[10:])
                self.assertEqual(parsed.tag, 'v1.0.0')
                self.assertEqual(parsed.relaxations, [])
                self.assertEqual(parsed.suite_refs, {})
                self.assertIsNone(parsed.artifacts_dir)
                self.assertFalse(parsed.live)
                self.assertEqual(parsed.method, 'installer')
                platforms.append(parsed.image if parsed.linux else 'native-mac')
        self.assertCountEqual(platforms, ['ubuntu:24.04', 'debian:stable-slim', 'fedora:latest', 'native-mac'])

    def test_each_override_and_suite_ref_stays_forbidden(self):
        # Check both published and strict pre-publication entry paths. Do not
        # construct a Controller: argument parsing must be all this test runs.
        with tempfile.TemporaryDirectory() as directory:
            for command in published_commands():
                argv = command[10:]
                for strict in ([], ['--publication-candidate', '--artifacts-dir', directory]):
                    for key in OVERRIDES:
                        with self.subTest(key=key, strict=bool(strict)), patch.dict(os.environ, {key: '/external/helper'}, clear=True), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
                            arguments(argv + strict)
                        self.assertEqual(raised.exception.code, 2)
                    for owner in ('cli', 'tui', 'mcp-data'):
                        with self.subTest(owner=owner, strict=bool(strict)), patch.dict(os.environ, {}, clear=True), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as raised:
                            arguments(argv + strict + ['--suite-ref', owner + '=' + '1' * 40])
                        self.assertEqual(raised.exception.code, 2)

    def test_ci_discovers_all_release_tests_without_builds(self):
        workflow = yaml.safe_load((ROOT / '.github/workflows/ci.yml').read_text())
        job = workflow['jobs']['release-contracts']
        self.assertEqual(job['runs-on'], 'ubuntu-latest')
        self.assertNotIn('if', job)
        self.assertNotIn('needs', job)
        self.assertEqual(job['steps'][-1]['run'], "python3 -m unittest discover -s scripts/release -p 'test*.py' -v")
        self.assertIn('actions/setup-python@v5', [step.get('uses') for step in job['steps']])
        self.assertIn('python3 -m pip install PyYAML==6.0.2', [step.get('run') for step in job['steps']])
        for step in job['steps']:
            self.assertNotIn('if', step)
            self.assertNotIn('continue-on-error', step)
        self.assertNotIn('continue-on-error', job)


if __name__ == '__main__':
    unittest.main()
