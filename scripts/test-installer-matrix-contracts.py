#!/usr/bin/env python3
"""Offline regression tests for the release matrix's real shell classifiers."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from installer_matrix_contracts import MUSL_REFUSAL, version_matches

ROOT = Path(__file__).resolve().parents[1]
DRIVER = (ROOT / "scripts/test-install.sh").read_text()
RECORD = DRIVER.split('record() {', 1)[1].split('\n}\n', 1)[0]
RECORD = 'record() {' + RECORD + '\n}\n'
DOCKER = DRIVER.split('prep() {', 1)[1].split('# Run sequentially:', 1)[0]
DOCKER = 'prep() {' + DOCKER


class MatrixContracts(unittest.TestCase):
    def shell(self, body, **extra):
        with tempfile.TemporaryDirectory(prefix="squad-matrix-contract-") as work:
            env = {"PATH": "/usr/bin:/bin", "WORK": work, "ROOT": str(ROOT), **extra}
            result = subprocess.run(['bash', '-c', 'set -euo pipefail\n' + body],
                                    env=env, text=True, capture_output=True, timeout=10)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            return result.stdout

    def test_plain_and_provenance_versions(self):
        for suffix in ['', ' (commit ' + 'a' * 40 + '; built 2026-12-04T01:02:03Z; target x86_64-unknown-linux-gnu)',
                       ' (commit unknown; built 1796342400 UTC Unix seconds; target aarch64-apple-darwin)',
                       ' (commit unknown; built unknown; target x86_64-unknown-linux-gnu)']:
            with self.subTest(suffix=suffix):
                self.assertTrue(version_matches('squad 1.0.0' + suffix, 'v1.0.0'))
        self.assertTrue(version_matches('squad 1.0.0-rc.1+build.42', 'v1.0.0-rc.1+build.42'))

    def test_wrong_and_malformed_versions(self):
        for output in ['squad 1.0.01', 'squad 1.0.0evil', 'squad 1.0.0 garbage',
                       'squad 1.0.0 (commit abc; built today; target linux)',
                       'squad 1.0.0\nsquad 1.0.1', 'squad 1.0.1',
                       'squad 1.0.0 (commit ' + 'a' * 40 + '; built 2026-13-04T01:02:03Z; target x86_64-unknown-linux-gnu)']:
            with self.subTest(output=output):
                self.assertFalse(version_matches(output, 'v1.0.0'))
        self.assertFalse(version_matches('squad 1.0.0-01', 'v1.0.0-01'))

    def docker_refusal(self, output, mutation='0', status='1'):
        # Exercise docker_case and snapshot_container unchanged, substituting
        # only Docker's process boundary. No daemon, image, network, or Cargo.
        return self.shell(RECORD + DOCKER + '''
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS=127.0.0.1; DOCKER_OPTIONS=(); SNAPSHOTS=0
ACTIVE_CONTAINER=""
docker() {
  case "$1" in
    run) echo fake-container ;;
    exec)
      if [[ "$*" == *'find "$root"'* ]]; then
        SNAPSHOTS=$((SNAPSHOTS + 1))
        # Snapshot runs in a pipeline subshell; a host fixture tracks calls.
        if [ -e "$WORK/snapshotted" ]; then
          echo "home-state-${MUTATION}"
        else
          touch "$WORK/snapshotted"; echo home-state-0
        fi
      elif [[ "$*" == *"echo '--- squad --version'"* ]]; then
        printf '%s\\n' "$FIXTURE_OUTPUT"; return "$FIXTURE_STATUS"
      fi ;;
    rm) test -e "$WORK/snapshotted" ;;
  esac
}
docker_case alpine:latest curl refuse
printf 'COUNTS %s %s %s\\n' "$PASS" "$FAIL" "$SKIP"
''', FIXTURE_OUTPUT=output, MUTATION=mutation, FIXTURE_STATUS=status)

    def test_actual_clean_musl_refusal(self):
        self.assertIn('COUNTS 1 0 0', self.docker_refusal(MUSL_REFUSAL))

    def test_unrelated_musl_failure_is_not_pass(self):
        self.assertIn('COUNTS 0 1 0', self.docker_refusal('apk: musl package network failure'))
        self.assertIn('COUNTS 0 1 0', self.docker_refusal(MUSL_REFUSAL, status='2'))

    def test_incomplete_refusal_and_install_state_are_not_pass(self):
        self.assertIn('COUNTS 0 1 0', self.docker_refusal(MUSL_REFUSAL.replace('(recommended)', '')))
        self.assertIn('COUNTS 0 1 0', self.docker_refusal(MUSL_REFUSAL, mutation='installed-binary'))

    def test_root_non_writable_is_not_run(self):
        section = DRIVER.split('# Non-writable directory.', 1)[1].split('# HOME unset', 1)[0]
        output = self.shell(RECORD + '''
PASS=0; FAIL=0; SKIP=0
id() { echo 0; }
run() { echo 'INSTALLER MUST NOT RUN' >&2; exit 99; }
''' + section + '\nprintf "COUNTS %s %s %s\\n" "$PASS" "$FAIL" "$SKIP"\n')
        self.assertIn('NOT_RUN  host/non-writable-dir', output)
        self.assertIn('COUNTS 0 0 1', output)
        self.assertNotIn('INSTALLER MUST NOT RUN', output)


if __name__ == '__main__':
    unittest.main()
