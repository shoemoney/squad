#!/usr/bin/env python3
"""Offline regression tests for the release matrix's real shell classifiers."""
import hashlib
import os
import socket
import time
from pathlib import Path
import subprocess
import tempfile
import unittest

from installer_matrix_contracts import MUSL_REFUSAL, version_matches, pin_archives, remeasure_archives

ROOT = Path(__file__).resolve().parents[1]
DRIVER = (ROOT / "scripts/test-install.sh").read_text()
RECORD = DRIVER.split('record() {', 1)[1].split('\n}\n', 1)[0]
RECORD = 'record() {' + RECORD + '\n}\n'
DOCKER = DRIVER.split('prep() {', 1)[1].split('# Run sequentially:', 1)[0]
DOCKER = 'prep() {' + DOCKER
FINAL = DRIVER[DRIVER.index('if [ "$SKIP" -ne "$EXPECTED_SKIPS" ]'):]
LINUX = "x86_64-unknown-linux-gnu"
MAC = "aarch64-apple-darwin"
MISSING_KEY = "SQUAD_DOCTOR_STATUS=missing_api_key"


class MatrixContracts(unittest.TestCase):
    def shell(self, body, **extra):
        with tempfile.TemporaryDirectory(prefix="squad-matrix-contract-") as work:
            env = {"PATH": "/usr/bin:/bin", "WORK": work, "ROOT": str(ROOT), **extra}
            result = subprocess.run(['bash', '-c', 'set -euo pipefail\n' + body],
                                    env=env, text=True, capture_output=True, timeout=10)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            return result.stdout

    def test_plain_and_provenance_versions(self):
        for suffix, target in [
            ('', LINUX),
            (' (commit ' + 'a' * 40 + f'; built 2026-12-04T01:02:03Z; target {LINUX})', LINUX),
            (f' (commit unknown; built 1796342400 UTC Unix seconds; target {MAC})', MAC),
            (f' (commit unknown; built unknown; target {LINUX})', LINUX),
        ]:
            with self.subTest(suffix=suffix):
                self.assertTrue(version_matches('squad 1.0.0' + suffix, 'v1.0.0', target))
        self.assertTrue(version_matches('squad 1.0.0-rc.1+build.42', 'v1.0.0-rc.1+build.42', LINUX))

    def test_wrong_and_malformed_versions(self):
        for output in ['squad 1.0.01', 'squad 1.0.0evil', 'squad 1.0.0 garbage',
                       'squad 1.0.0 (commit abc; built today; target linux)',
                       'squad 1.0.0\nsquad 1.0.1', 'squad 1.0.1',
                       'squad 1.0.0 (commit ' + 'a' * 40 + '; built 2026-13-04T01:02:03Z; target x86_64-unknown-linux-gnu)']:
            with self.subTest(output=output):
                self.assertFalse(version_matches(output, 'v1.0.0', LINUX))
        self.assertFalse(version_matches('squad 1.0.0-01', 'v1.0.0-01', LINUX))
        self.assertFalse(version_matches(
            f'squad 1.0.0 (commit unknown; built unknown; target {MAC})', 'v1.0.0', LINUX))

    def docker_refusal(self, output, mutation='0', status='1'):
        # Exercise docker_case and snapshot_container unchanged, substituting
        # only Docker's process boundary. No daemon, image, network, or Cargo.
        return self.shell(RECORD + DOCKER + '''
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS=127.0.0.1; DOCKER_OPTIONS=(); CONTAINER_PATH=/usr/local/bin:/usr/bin:/bin; DOCKER_ARCHIVE_SHA256=fixture
ACTIVE_CONTAINER=""; DOCKER_ARCHIVE_SHA256=fixture
docker() {
  case "$1" in
    run) echo fake-container ;;
    exec)
      if [[ "$*" == *'find "$root"'* ]]; then
        [[ "$*" == *'/dev/shm'* ]] || return 90
        # Snapshot runs in a pipeline subshell; a host fixture tracks calls.
        if [ -e "$WORK/snapshotted" ]; then
          echo "home-state-${MUTATION}"
        else
          touch "$WORK/snapshotted"; echo home-state-0
        fi
      elif [[ "$*" == *'| bash -s -- --version v1.0.0'* ]]; then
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

    def docker_install(self, doctor_status, doctor_output, version="squad 1.0.0"):
        return self.shell(RECORD + DOCKER + r'''
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS=127.0.0.1; DOCKER_OPTIONS=(); CONTAINER_PATH=/usr/local/bin:/usr/bin:/bin; DOCKER_ARCHIVE_SHA256=fixture
ACTIVE_CONTAINER=""; DOCKER_ARCHIVE_SHA256=fixture
docker() {
  case "$1" in
    run) echo fake-container ;;
    exec)
      case "$*" in
        *'| bash'*) [[ "$*" == *'| bash -s -- --version v1.0.0'* ]] || return 90
                    touch "$WORK/pinned" ;;
        *'cat /home/tester/.archive-receipt') printf '%s\n' "$DOCKER_ARCHIVE_SHA256" ;;
        *'/home/tester/.local/bin/squad --version') printf '%s\n' "$FIXTURE_VERSION" ;;
        *'/home/tester/.local/bin/squad doctor --setup-status')
          printf '%s\n' "$FIXTURE_DOCTOR_OUTPUT"; return "$FIXTURE_DOCTOR_STATUS" ;;
      esac ;;
  esac
}
docker_case ubuntu:24.04 curl ok
test -f "$WORK/pinned"
printf 'COUNTS %s %s %s\n' "$PASS" "$FAIL" "$SKIP"
''', DOCKER_HOST_ADDRESS='127.0.0.1', PORT='1', DOCKER_TARGET=LINUX, FIXTURE_VERSION=version,
            FIXTURE_DOCTOR_OUTPUT=doctor_output, FIXTURE_DOCTOR_STATUS=str(doctor_status))

    def test_install_pins_resolved_tag_and_requires_missing_key_doctor_outcome(self):
        self.assertIn('COUNTS 1 0 0', self.docker_install(1, MISSING_KEY))
        for status, output in [
            (99, 'database error'),
            (1, 'SQUAD_DOCTOR_STATUS=failed'),
            (1, 'OPENROUTER_API_KEY is required, but another check also failed'),
            (0, MISSING_KEY),
            (126, MISSING_KEY),
            (1, MISSING_KEY + '\nSQUAD_DOCTOR_STATUS=failed'),
        ]:
            with self.subTest(status=status, output=output):
                self.assertIn('COUNTS 0 1 0', self.docker_install(status, output))

    def test_container_rejects_provenance_for_other_target(self):
        version = f'squad 1.0.0 (commit unknown; built unknown; target {MAC})'
        self.assertIn('COUNTS 0 1 0', self.docker_install(1, MISSING_KEY, version))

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

    def test_full_coverage_fails_for_any_skip(self):
        for expected, skipped, failed, status in [(0, 0, 0, 0), (0, 1, 0, 1),
                                                  (7, 7, 0, 0), (7, 8, 0, 1),
                                                  (0, 0, 1, 1)]:
            with self.subTest(expected=expected, skipped=skipped, failed=failed):
                output = self.shell(
                    f'(EXPECTED_SKIPS={expected}; SKIP={skipped}; FAIL={failed}\n{FINAL}'
                    f') 2>&1 && status=0 || status=$?\ntest "$status" -eq {status}\n'
                )
                self.assertEqual('Required coverage is incomplete' in output, skipped != expected)


    def test_inherited_host_only_never_weakens_full_mode(self):
        mode = 'matrix_mode() {' + DRIVER.split('matrix_mode() {', 1)[1].split('\nmatrix_mode "$@"', 1)[0]
        self.shell(mode + """
export SQUAD_TEST_HOST_ONLY=1
matrix_mode; test "$HOST_ONLY" -eq 0
matrix_mode --full; test "$HOST_ONLY" -eq 0
matrix_mode --host-only; test "$HOST_ONLY" -eq 1
if matrix_mode --unknown; then exit 1; fi
""")

    def test_both_fetchers_are_not_run_before_installation(self):
        self.shell(RECORD + DOCKER + """
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS=127.0.0.1; DOCKER_OPTIONS=(); CONTAINER_PATH=/usr/local/bin:/usr/bin:/bin
DOCKER_ARCHIVE_SHA256=fixture; ACTIVE_CONTAINER=""
mkdir "$WORK/fetchers"
for executable in curl wget; do
  printf '#!/bin/sh\\nexit 99\\n' >"$WORK/fetchers/$executable"
  chmod +x "$WORK/fetchers/$executable"
done
CONTAINER_PATH="$WORK/fetchers"
prep() { echo :; }
docker() {
  case "$1" in
    run) echo fixture ;;
    exec)
      if [ "$3" = sh ]; then
        shift 2
        "$@"
      else
        echo 'UNEXPECTED INSTALL' >&2; return 99
      fi ;;
    rm) return 0 ;;
  esac
}
docker_case ubuntu:24.04 curl ok
test "$PASS $FAIL $SKIP" = '0 0 1'
test ! -f "$WORK/ubuntu:24.04-curl.log.install"
docker_case ubuntu:24.04 wget ok
test "$PASS $FAIL $SKIP" = '0 0 2'
test ! -f "$WORK/ubuntu:24.04-wget.log.install"
""")

    def test_nonfinal_provisioning_failure_stops_before_refusal(self):
        output = self.shell(RECORD + DOCKER + r"""
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS=127.0.0.1; DOCKER_OPTIONS=(); CONTAINER_PATH=/usr/bin:/bin
DOCKER_ARCHIVE_SHA256=fixture; ACTIVE_CONTAINER=""
mkdir "$WORK/bin"
printf '#!/bin/sh\nexit 1\n' >"$WORK/bin/apk"
chmod +x "$WORK/bin/apk"
docker() {
  case "$1" in
    run|rm) return 0 ;;
    exec)
      if [[ "$*" == *'apk add'* ]]; then
        shift 2
        PATH="$WORK/bin:/usr/bin:/bin" "$@"
      else
        touch "$WORK/unexpected"
      fi ;;
  esac
}
docker_case alpine:latest curl refuse
test ! -e "$WORK/unexpected"
test "$PASS $FAIL $SKIP" = '0 1 0'
""")
        self.assertIn('container provisioning failed', output)

    def test_upgrade_requires_replacement_version_receipt_and_no_leftovers(self):
        helpers = DRIVER[DRIVER.index('check_receipt()'):DRIVER.index('D="$WORK/inst"')]
        upgrade = DRIVER[DRIVER.index('# Upgrade a separate'):DRIVER.index('[ "$(ls -A "$D")"')]
        for fixture, pass_expected in [('actual', True), ('no-op', False),
                                       ('no-op-with-receipt', False), ('missing-receipt', False),
                                       ('keeps-old-binary', False)]:
            with self.subTest(fixture=fixture):
                output = self.shell(RECORD + helpers + r"""
PASS=0; FAIL=0; SKIP=0; PORT=1
TAG=v1.0.0; PREVIOUS_TAG=v0.9.0; HOST_ARCHIVE_SHA256=new; PREVIOUS_SHA256=old
HOST_TARGET=x86_64-unknown-linux-gnu; A="candidate.tar.xz"
run() {
  local version=${INSTALL_TAG:-$TAG} destination=$2
  mkdir -p "$destination"
  if [[ "$version" == "$TAG" ]]; then
    if [[ "$FIXTURE" == no-op ]]; then return; fi
    if [[ "$FIXTURE" == no-op-with-receipt ]]; then
      printf 'new\n' >"$INSTALL_RECEIPT"
      return
    fi
    if [[ "$FIXTURE" == keeps-old-binary ]]; then
      cp "$destination/squad" "$destination/squad.old"
    fi
  fi
  printf '#!/bin/sh\necho squad %s\n' "${version#v}" >"$destination/squad"
  chmod +x "$destination/squad"
  if [[ "$version" != "$TAG" || "$FIXTURE" != missing-receipt ]]; then
    printf '%s\n' "${INSTALL_SHA256:-$HOST_ARCHIVE_SHA256}" >"$INSTALL_RECEIPT"
  fi
}
""" + upgrade, FIXTURE=fixture)
                self.assertIn(('PASS' if pass_expected else 'FAIL') + '  host/upgrade-over-existing', output)

    def test_snapshot_checksum_error_and_missing_root_fail_closed(self):
        snapshot = 'snapshot_container() {' + DRIVER.split('snapshot_container() {', 1)[1].split('\n}\n', 1)[0] + '\n}\n'
        self.shell(snapshot + r"""
ACTIVE_CONTAINER=fixture
mkdir -p "$WORK/root" "$WORK/bin"
echo data >"$WORK/root/input"
printf '#!/bin/sh\nexit 99\n' >"$WORK/bin/cksum"
chmod +x "$WORK/bin/cksum"
docker() {
  local code=${5}
  code=${code/'/home/tester /tmp /var/tmp /dev/shm'/"$WORK/root"}
  PATH="$WORK/bin:/usr/bin:/bin" sh -c "$code"
}
if snapshot_container >/dev/null; then exit 1; fi
rm "$WORK/bin/cksum"
snapshot_container >/dev/null
rm -rf "$WORK/root"
if snapshot_container >/dev/null; then exit 1; fi
""")

    def test_cleanup_failure_retains_handle_and_fails_case(self):
        self.shell(RECORD + DOCKER + r"""
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS=127.0.0.1; DOCKER_OPTIONS=(); CONTAINER_PATH=/usr/local/bin:/usr/bin:/bin
DOCKER_ARCHIVE_SHA256=fixture; ACTIVE_CONTAINER=""
docker() {
  case "$1" in
    run) return 99 ;;
    rm) return 1 ;;
  esac
}
if docker_case ubuntu:24.04 curl ok; then exit 1; fi
test -n "$ACTIVE_CONTAINER"
test "$PASS $FAIL $SKIP" = '0 1 0'
""")

    def test_url_is_single_shell_argument_and_container_pin_is_installed(self):
        self.shell(RECORD + DOCKER + r"""
PASS=0; FAIL=0; SKIP=0; PORT=1; TAG=v1.0.0
DOCKER_HOST_ADDRESS='host with spaces; false'; DOCKER_OPTIONS=(); CONTAINER_PATH=/usr/local/bin:/usr/bin:/bin
DOCKER_ARCHIVE_SHA256=abcdef; DOCKER_TARGET=x86_64-unknown-linux-gnu
ACTIVE_CONTAINER=""
docker() {
  case "$1" in
    run) echo fixture ;;
    exec)
      case "$*" in
        *'| bash'*)
          [[ "$*" == *'SQUAD_EXPECTED_ARCHIVE_SHA256=abcdef'* ]] || return 91
          [[ "$*" == *'SQUAD_BASE_URL=http://host with spaces; false:1/mirror'* ]] || return 92
          printf '%s' "${@: -1}" >"$WORK/command" ;;
        *'cat /home/tester/.archive-receipt') printf '%s\n' "$DOCKER_ARCHIVE_SHA256" ;;
        *'/home/tester/.local/bin/squad --version') echo 'squad 1.0.0' ;;
        *'/home/tester/.local/bin/squad doctor --setup-status')
          echo 'SQUAD_DOCTOR_STATUS=missing_api_key'; return 1 ;;
      esac ;;
  esac
}
docker_case ubuntu:24.04 curl ok
test "$PASS $FAIL $SKIP" = '1 0 0'
curl() {
  test "$#" -eq 2 && test "$1" = -fsSL &&
    test "$2" = 'http://host with spaces; false:1/install.sh' || return 99
  echo :
}
export -f curl
bash "$WORK/command"
""")

    def test_refusal_diagnostic_with_wrong_exit_is_failure(self):
        checks = [
            ("if [ \"$rc\" -eq 1 ] && grep -q 'checksum mismatch'", '# Non-writable directory.', 'checksum mismatch'),
            ("if [ \"$rc\" -eq 1 ] && grep -q 'HOME is not set'", 'out=$(env -i', 'HOME is not set'),
        ]
        for start, end, text in checks:
            section = DRIVER[DRIVER.index(start):].split(end, 1)[0]
            output = self.shell(RECORD + f'PASS=0; FAIL=0; SKIP=0; rc=99; out="{text}"\n' + section +
                                '\ntest "$PASS $FAIL $SKIP" = "0 1 0"\n')
            self.assertIn('FAIL', output)

    def test_archive_pin_detects_repack_even_with_same_sidecar_update(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / 'squad-cli-x86_64-unknown-linux-gnu.tar.xz'
            sidecar = archive.with_name(archive.name + '.sha256')
            archive.write_bytes(b'original archive bytes')
            sidecar.write_text(hashlib.sha256(archive.read_bytes()).hexdigest())
            pins = pin_archives(root)
            self.assertTrue(remeasure_archives(root, pins))
            archive.write_bytes(b'repacked archive with same executable')
            with self.assertRaises(ValueError):
                pin_archives(root)
            sidecar.write_text(hashlib.sha256(archive.read_bytes()).hexdigest())
            self.assertFalse(remeasure_archives(root, pins))

    def test_sidecar_filename_change_and_integrity_line(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            archive = root / 'squad-cli-x86_64-unknown-linux-gnu.tar.xz'
            sidecar = archive.with_name(archive.name + '.sha256')
            archive.write_bytes(b'archive bytes')
            checksum = hashlib.sha256(archive.read_bytes()).hexdigest()
            sidecar.write_text(f'{checksum}  {archive.name}\n')
            pins = pin_archives(root)
            self.assertTrue(remeasure_archives(root, pins))
            output = self.shell(RECORD + 'PASS=0; FAIL=0; SKIP=0\n' +
                                'record archive/end-remeasurement 0 complete "$EVIDENCE"\n',
                                EVIDENCE=str(pins))
            self.assertIn(archive.name, output)
            self.assertIn(checksum, output)
            self.assertIn(pins[archive.name]['sidecar_sha256'], output)
            sidecar.write_text(f'{checksum}  changed.tar.xz\n')
            self.assertFalse(remeasure_archives(root, pins))

    def test_server_port_conflict_and_owned_server(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'install.sh').write_text('owned installer')
            ready = root / 'ready'
            helper = ROOT / 'scripts/installer_matrix_contracts.py'
            with socket.socket() as occupied:
                occupied.bind(('127.0.0.1', 0))
                occupied.listen()
                result = subprocess.run(['python3', str(helper), 'serve', str(root), '127.0.0.1',
                                         str(occupied.getsockname()[1]), str(ready)], capture_output=True, timeout=5)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse(ready.exists())
            with open(os.devnull, 'w') as null:
                process = subprocess.Popen(['python3', str(helper), 'serve', str(root), '127.0.0.1', '0', str(ready)],
                                           stdout=null, stderr=null)
                try:
                    for _ in range(100):
                        if ready.exists():
                            break
                        time.sleep(.01)
                    self.assertTrue(ready.exists())
                    import urllib.request
                    with urllib.request.urlopen(f'http://127.0.0.1:{ready.read_text().strip()}/install.sh', timeout=3) as response:
                        self.assertEqual(response.read(), b'owned installer')
                finally:
                    process.terminate()
                    process.wait(timeout=3)


if __name__ == '__main__':
    unittest.main()
