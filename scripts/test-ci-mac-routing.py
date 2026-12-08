#!/usr/bin/env python3
"""Offline checks of the actual Mac setup routing and dependency expression."""
import json
from pathlib import Path
import re
import unittest

WORKFLOW = Path(__file__).resolve().parents[1] / '.github/workflows/ci.yml'


class MacSetupRoutingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        text = WORKFLOW.read_text()
        cls.job = text.split('\n  setup-macos:\n', 1)[1].split('\n  setup-containers:', 1)[0]
        cls.linux = text.split('\n  setup:\n', 1)[1].split('\n  setup-macos:', 1)[0]
        cls.expression = re.search(r'runs-on: \$\{\{ fromJSON\((.*?)\) \}\}', cls.job).group(1)

    def labels(self, event):
        # Evaluate this restricted literal &&/|| expression using Python's same
        # short-circuit operand semantics. No workflow functions or inputs execute.
        expression = self.expression.replace('github.event_name', 'event').replace('&&', 'and').replace('||', 'or')
        self.assertRegex(expression, r"^event != 'pull_request' and '\[.*\]' or '\[.*\]'$")
        return json.loads(eval(expression, {'__builtins__': {}}, {'event': event}))

    def test_push_and_dispatch_use_private_mac_pool(self):
        for event in ('push', 'workflow_dispatch'):
            self.assertEqual(self.labels(event), ['self-hosted', 'macOS', 'ARM64', 'squad-ci'])

    def test_all_pr_origins_stay_hosted(self):
        for origin in ('fork', 'same-repository', 'dependabot'):
            with self.subTest(origin=origin):
                self.assertEqual(self.labels('pull_request'), ['macos-latest'])
        self.assertNotIn('github.event.pull_request', self.expression)
        self.assertNotIn('vars.', self.expression)

    def test_shards_finish_first_and_failed_shard_does_not_skip_setup(self):
        self.assertIn('    needs: rust\n', self.job)
        self.assertIn('    if: ${{ !cancelled() }}\n', self.job)
        self.assertNotIn('matrix.', self.job)

    def test_every_installer_check_preserved(self):
        for command in ('./scripts/test-setup.sh', './scripts/ci-ensure-shellcheck.sh',
                        './scripts/test-bump-version.sh', './scripts/test-update-homebrew-tap.sh',
                        './setup.sh --yes', './scripts/test-setup-doctor.sh',
                        './scripts/ci-prune-target.sh', 'scripts/ci-disk-space.py'):
            self.assertIn(command, self.job)
            self.assertIn(command, self.linux)
        self.assertNotIn('os: macos-latest', self.linux)


if __name__ == '__main__':
    unittest.main()
