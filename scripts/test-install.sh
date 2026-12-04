#!/usr/bin/env bash
# Reruns the installer test matrix: install.sh is served from a local web
# server and piped into bash inside clean Docker images, exactly as a user
# would run it, once with only curl and once with only wget.
#
#   scripts/test-install.sh            # all cases required
#   SQUAD_TEST_VERSION=v0.8.0 scripts/test-install.sh
#
# Needs: python3, shellcheck, curl, tar, network access to github.com.
# Linux also needs xz; macOS system tar reads .xz without it.
# Docker runs the Linux x64 matrix. Run as an unprivileged user to cover
# permission refusal. Use SQUAD_TEST_HOST_ONLY=1 to deliberately omit Docker.
# Docker Desktop uses host.docker.internal; override SQUAD_TEST_DOCKER_HOST
# when using a different VM. SQUAD_TEST_HOST_ONLY=1 runs native cases only.
# Tests the checkout's installer with a published release resolved once per run.
# For exact-byte qualification of a local build, use the strict release verifier
# or release/check_installer_archive.py. The host installs into a temp directory.

# shellcheck disable=SC2015,SC2012
set -euo pipefail

if [[ ${1:-} == --help ]]; then
  cat <<'EOF'
Usage: scripts/test-install.sh
Run as an unprivileged user with Python 3, shellcheck, curl, tar and network access.
  Full matrix (default)   Start Docker and run every case against one published release.
  Native-only matrix     Set SQUAD_TEST_HOST_ONLY=1 to omit the seven Docker cases.
Set SQUAD_TEST_VERSION to select a published tag. The default resolves latest once.
Use scripts/release/verify_release.py for local candidate qualification.
EOF
  exit 0
fi
for tool in python3 shellcheck curl tar; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Missing $tool. Install the test-driver prerequisites listed at the top of scripts/test-install.sh, then retry." >&2; exit 2; }
done
ROOT=$(cd "$(dirname "$0")/.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/squad-install-test.XXXXXX")
PORT="${SQUAD_TEST_PORT:-$(python3 -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])')}"
PASS=0
FAIL=0
SKIP=0
SERVER_PID=""
ACTIVE_CONTAINER=""
HOST_OS=$(uname -s)
HOST_TARGET=x86_64-unknown-linux-gnu
DOCKER_TARGET=x86_64-unknown-linux-gnu
EXPECTED_SKIPS=0
SERVER_BIND=127.0.0.1
DOCKER_HOST_ADDRESS=${SQUAD_TEST_DOCKER_HOST:-127.0.0.1}
DOCKER_OPTIONS=(--platform linux/amd64 --network host)
if [[ $HOST_OS == Darwin ]]; then
  HOST_TARGET=aarch64-apple-darwin
  SERVER_BIND=0.0.0.0
  DOCKER_HOST_ADDRESS=${SQUAD_TEST_DOCKER_HOST:-host.docker.internal}
  DOCKER_OPTIONS=(--platform linux/amd64)
fi

cleanup() {
  [ -z "$ACTIVE_CONTAINER" ] || docker rm -f "$ACTIVE_CONTAINER" >/dev/null 2>&1 || true
  if [ -n "$SERVER_PID" ]; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  chmod -R u+rwx "$WORK" 2>/dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT

record() { # record <name> <rc> <detail>
  if [ "$2" -eq 77 ]; then
    SKIP=$((SKIP + 1)); printf 'NOT_RUN  %s  %s\n' "$1" "$3"
  elif [ "$2" -eq 0 ]; then
    PASS=$((PASS + 1)); printf 'PASS  %s  %s\n' "$1" "$3"
  else
    FAIL=$((FAIL + 1)); printf 'FAIL  %s  %s\n' "$1" "$3"
  fi
}

# Offline native stock-PATH contracts run before the network release matrix.
python3 "$ROOT/scripts/test-stock-machine.py"
python3 "$ROOT/scripts/test-installer-matrix-contracts.py"

mkdir -p "$WORK/serve" "$WORK/mirror"
cp "$ROOT/install.sh" "$WORK/serve/install.sh"
python3 -m http.server "$PORT" --bind "$SERVER_BIND" --directory "$WORK/serve" >/dev/null 2>&1 &
SERVER_PID=$!
sleep 1

# 1. Static analysis.
if shellcheck -s bash "$ROOT/install.sh"; then record shellcheck 0 clean; else record shellcheck 1 findings; fi

# Release assets for the mirror-based cases.
TAG="${SQUAD_TEST_VERSION:-$(curl -fsSLI -o /dev/null -w '%{url_effective}' https://github.com/shoemoney/squad/releases/latest | sed 's|.*/||')}"
TAG="v${TAG#v}"
A="squad-cli-$HOST_TARGET.tar.xz"
for target in x86_64-unknown-linux-gnu aarch64-apple-darwin; do
  archive="squad-cli-$target.tar.xz"
  for f in "$archive" "$archive.sha256"; do
    curl -fsSL -o "$WORK/mirror/$f" "https://github.com/shoemoney/squad/releases/download/$TAG/$f"
  done
done
echo "release under test: $TAG"

# 2. Docker matrix: image x fetcher.
prep() { # prep <image> <tool>
  case "$1" in
    ubuntu* | debian*) echo "apt-get update -qq >/dev/null && apt-get install -y -qq $2 xz-utils python3 ca-certificates >/dev/null" ;;
    fedora*) if [ "$2" = wget ]; then echo "dnf install -y -q wget xz python3 >/dev/null && rpm -e --nodeps curl"; else echo "dnf install -y -q xz python3 >/dev/null"; fi ;;
    alpine*) echo "apk add -q bash $2 xz ca-certificates" ;;
  esac
}

snapshot_container() {
  docker exec "$ACTIVE_CONTAINER" sh -c '
    set -e
    for root in /home/tester /tmp /var/tmp /dev/shm; do
      if [ -d "$root" ]; then
        find "$root" -exec ls -ldn {} \;
        find "$root" -type f -exec cksum {} \;
      fi
    done
  ' | LC_ALL=C sort
}

docker_case() { # docker_case <image> <tool> <expect: ok|refuse>
  local image=$1 tool=$2 expect=$3 log="$WORK/$1-$2.log" url="http://$DOCKER_HOST_ADDRESS:$PORT/install.sh" pipe rc install_args state_rc=1 version
  if [ "$tool" = curl ]; then pipe="curl -fsSL $url | bash"; else pipe="wget -qO- $url | bash"; fi
  printf -v install_args ' -s -- --version %q' "$TAG"
  pipe+=$install_args
  set +e
  ACTIVE_CONTAINER="squad-install-test-${WORK##*.}-${image//[:\/]/_}-$tool"
  docker run -d --name "$ACTIVE_CONTAINER" --cpus 2 --memory 4g "${DOCKER_OPTIONS[@]}" "$image" sleep infinity >"$log" 2>&1
  rc=$?
  if [ "$rc" -eq 0 ]; then
    docker exec "$ACTIVE_CONTAINER" sh -c "
    set -e
    $(prep "$image" "$tool")
    command -v $tool >/dev/null
    $( [ "$tool" = wget ] && echo '! command -v curl >/dev/null' || echo '! command -v wget >/dev/null' )
    mkdir -p /home/tester
    chown 1000:1000 /home/tester
  " >>"$log" 2>&1
    rc=$?
  fi
  if [ "$rc" -eq 0 ] && [ "$expect" = ok ]; then
    # The supported glibc images must still install when musl tooling is present.
    # This file is inside this owned throwaway container, never the host /lib.
    docker exec "$ACTIVE_CONTAINER" sh -c '
      set -e
      test -e /lib/ld-musl-x86_64.so.1 || test -L /lib/ld-musl-x86_64.so.1 || : > /lib/ld-musl-x86_64.so.1
      echo "Fixture: supported glibc runtime with a stray musl loader file"
    ' >>"$log" 2>&1
    rc=$?
  fi
  if [ "$rc" -eq 0 ] && [ "$expect" = refuse ]; then
    snapshot_container >"$log.before" 2>>"$log"
    rc=$?
  fi
  if [ "$rc" -eq 0 ]; then
    docker exec --user 1000:1000 --workdir /home/tester "$ACTIVE_CONTAINER" env -i HOME=/home/tester PATH=/usr/local/bin:/usr/bin:/bin TERM=xterm bash -c "
    set -eo pipefail
    $pipe
  " >"$log.install" 2>&1
    rc=$?
    cat "$log.install" >>"$log"
    if [ "$expect" = refuse ]; then
      # Compare the audited home and temp directories before container removal.
      snapshot_container >"$log.after" 2>>"$log" && cmp -s "$log.before" "$log.after"
      state_rc=$?
    fi
  fi
  if [ "$rc" -eq 0 ] && [ "$expect" = ok ]; then
    local -a installed=(docker exec --user 1000:1000 --workdir /home/tester "$ACTIVE_CONTAINER"
      env -i HOME=/home/tester PATH=/usr/local/bin:/usr/bin:/bin TERM=xterm /home/tester/.local/bin/squad)
    version=$("${installed[@]}" --version 2>>"$log")
    rc=$?
    printf '%s\n' "$version" >>"$log"
    if [ "$rc" -eq 0 ]; then
      python3 "$ROOT/scripts/installer_matrix_contracts.py" version "$TAG" "$DOCKER_TARGET" "$version" >>"$log" 2>&1
      rc=$?
    fi
    if [ "$rc" -eq 0 ]; then
      "${installed[@]}" doctor --setup-status >"$log.doctor" 2>&1
      rc=$?
      cat "$log.doctor" >>"$log"
      printf 'doctor_rc=%s\n' "$rc" >>"$log"
      python3 "$ROOT/scripts/installer_matrix_contracts.py" doctor "$rc" "$log.doctor"
      rc=$?
    fi
  fi
  # Run the same offline regression contracts inside each supported image.
  # Alpine keeps its real musl refusal above; it has no supported install route.
  if [ "$rc" -eq 0 ] && [ "$expect" = ok ]; then
    # The fetcher-only install above has completed. Curl is now a test-driver
    # dependency for the independent real-HTTP recovery probes, including wget cases.
    if [ "$tool" = wget ]; then
      case "$image" in
        ubuntu*|debian*) docker exec "$ACTIVE_CONTAINER" sh -c 'apt-get install -y -qq curl >/dev/null' >>"$log" 2>&1 ;;
        fedora*) docker exec "$ACTIVE_CONTAINER" sh -c 'dnf install -y -q curl >/dev/null' >>"$log" 2>&1 ;;
      esac
      rc=$?
    fi
    [ "$rc" -eq 0 ] && docker exec "$ACTIVE_CONTAINER" mkdir -p /input/scripts /input/docs >>"$log" 2>&1 &&
      docker cp "$ROOT/install.sh" "$ACTIVE_CONTAINER:/input/install.sh" >>"$log" 2>&1 &&
      docker cp "$ROOT/setup.sh" "$ACTIVE_CONTAINER:/input/setup.sh" >>"$log" 2>&1 &&
      docker cp "$ROOT/docs/install.md" "$ACTIVE_CONTAINER:/input/docs/install.md" >>"$log" 2>&1 &&
      docker cp "$ROOT/scripts/test-installer-recovery.py" "$ACTIVE_CONTAINER:/input/scripts/test-installer-recovery.py" >>"$log" 2>&1 &&
      docker cp "$ROOT/scripts/test-installer-unit.sh" "$ACTIVE_CONTAINER:/input/scripts/test-installer-unit.sh" >>"$log" 2>&1 &&
      docker exec "$ACTIVE_CONTAINER" bash /input/scripts/test-installer-unit.sh >>"$log" 2>&1
    rc=$?
  fi
  docker rm -f "$ACTIVE_CONTAINER" >/dev/null 2>&1
  ACTIVE_CONTAINER=""
  set -e
  if [ "$expect" = ok ]; then
    if [ "$rc" -eq 0 ]; then
      record "$image/$tool" 0 "$version, doctor diagnosed missing API key"
    else
      record "$image/$tool" 1 "see $log"; tail -20 "$log"
    fi
  else
    if [ "$state_rc" -eq 0 ] && [ -f "$log.install" ] && python3 "$ROOT/scripts/installer_matrix_contracts.py" musl-refusal "$rc" "$log.install"; then
      record "$image/$tool" 0 "refused: $(grep -i -m1 'musl' "$log")"
    else
      record "$image/$tool" 1 "expected musl refusal with unchanged /home/tester, /tmp, /var/tmp and /dev/shm; see $log"; tail -20 "$log"
    fi
  fi
}

# Run sequentially: CI may share this Docker daemon with other jobs.
if [[ ${SQUAD_TEST_HOST_ONLY:-0} == 1 ]]; then
  EXPECTED_SKIPS=7
  SKIP=$EXPECTED_SKIPS
  printf 'NOT_RUN  Linux container matrix  7 cases omitted in native-only mode\n'
elif command -v docker >/dev/null && docker info >/dev/null 2>&1; then
  for image in ubuntu:24.04 debian:12 fedora:latest; do
    for tool in curl wget; do
      docker_case "$image" "$tool" ok >"$WORK/out-${image//[:\/]/_}-$tool" 2>&1
    done
  done
  docker_case alpine:latest curl refuse >"$WORK/out-alpine" 2>&1
  cat "$WORK"/out-*
else
  printf 'Docker is required for the Linux container matrix. Start Docker, or use SQUAD_TEST_HOST_ONLY=1 for native checks.\n' >&2
  exit 1
fi

# 3. Host cases against a local mirror (no GitHub round trips for these).
# Keep native cases out of the caller's shell profiles and installer settings.
# Do this after Docker so its real connection context remains available.
mkdir -p "$WORK/home"
export HOME="$WORK/home" SQUAD_MODIFY_PATH=0
unset SQUAD_INSTALL_DIR SQUAD_VERSION
export SQUAD_BASE_URL="http://127.0.0.1:$PORT/mirror"
ln -s "$WORK/mirror" "$WORK/serve/mirror"
run() { env -i HOME="$HOME" PATH=/usr/bin:/bin:/usr/sbin:/sbin TERM=xterm-256color SQUAD_BASE_URL="$SQUAD_BASE_URL" SQUAD_VERSION="$TAG" /bin/bash "$ROOT/install.sh" "$@"; }

D="$WORK/inst"
if out=$(run --dir "$D" 2>&1) && [ -x "$D/squad" ] && version=$("$D/squad" --version) && python3 "$ROOT/scripts/installer_matrix_contracts.py" version "$TAG" "$HOST_TARGET" "$version"; then
  record host/install 0 "$version"
else
  record host/install 1 "$out"
  printf 'Native install failed; stopping before dependent upgrade/uninstall cases. Fix the error above and rerun.\n' >&2
  exit 1
fi
out=$(run --dir "$D" 2>&1) && record host/upgrade-over-existing 0 "reinstalled, $(ls -A "$D" | tr '\n' ' ')" || record host/upgrade-over-existing 1 "$out"
[ "$(ls -A "$D")" = squad ] && record host/no-stray-files 0 "only squad in dir" || record host/no-stray-files 1 "$(ls -A "$D")"

out=$(run --dir "$WORK/dry" --dry-run 2>&1) && [ ! -e "$WORK/dry" ] && record host/dry-run 0 "nothing created" || record host/dry-run 1 "$out"

# Corrupt archive: checksum must refuse and install nothing.
mkdir -p "$WORK/bad"
cp "$WORK/mirror/$A.sha256" "$WORK/bad/"
{ cat "$WORK/mirror/$A"; printf 'x'; } >"$WORK/bad/$A"
ln -s "$WORK/bad" "$WORK/serve/bad"
set +e
out=$(SQUAD_BASE_URL="http://127.0.0.1:$PORT/bad" run --dir "$WORK/badinst" 2>&1)
rc=$?
set -e
if [ $rc -ne 0 ] && grep -q 'checksum mismatch' <<< "$out" && [ ! -e "$WORK/badinst/squad" ]; then
  record host/checksum-mismatch 0 "refused, nothing installed"
else
  record host/checksum-mismatch 1 "$out"
fi

# Non-writable directory.
mkdir -p "$WORK/ro" && chmod 555 "$WORK/ro"
set +e
if [ "$(id -u)" -eq 0 ]; then rc=77; out=""
else out=$(run --dir "$WORK/ro" 2>&1); rc=$?; fi
set -e
if [ "$(id -u)" -eq 0 ]; then record host/non-writable-dir 77 "running as root; permission refusal cannot be tested"
elif [ $rc -ne 0 ] && grep -q 'not writable' <<< "$out"; then record host/non-writable-dir 0 "refused cleanly"
else record host/non-writable-dir 1 "$out"; fi

# HOME unset, no --dir.
set +e
out=$(env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin SQUAD_BASE_URL="$SQUAD_BASE_URL" SQUAD_VERSION="$TAG" /bin/bash "$ROOT/install.sh" 2>&1); rc=$?
set -e
if [ $rc -ne 0 ] && grep -q 'HOME is not set' <<< "$out"; then record host/home-unset 0 "refused cleanly"; else record host/home-unset 1 "$out"; fi
out=$(env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin SQUAD_BASE_URL="$SQUAD_BASE_URL" SQUAD_VERSION="$TAG" /bin/bash "$ROOT/install.sh" --dir "$WORK/nohome" 2>&1) && [ -x "$WORK/nohome/squad" ] && record host/home-unset-with-dir 0 "installed with --dir" || record host/home-unset-with-dir 1 "$out"

# Uninstall removes only the binary.
touch "$D/other-file"
out=$(run --dir "$D" --uninstall 2>&1) && [ ! -e "$D/squad" ] && [ -e "$D/other-file" ] && record host/uninstall 0 "binary removed, other file kept" || record host/uninstall 1 "$out"
out=$(run --dir "$D" --uninstall 2>&1) && record host/uninstall-twice 0 "$out" || record host/uninstall-twice 1 "$out"

# Fake uname: unsupported platforms and Rosetta.
mkdir -p "$WORK/fake"
fake() { # fake <os> <arch> [rosetta]
  cat >"$WORK/fake/uname" <<EOF
#!/bin/sh
case "\$1" in -s) echo $1 ;; -m) echo $2 ;; *) echo $1 ;; esac
EOF
  cat >"$WORK/fake/sysctl" <<EOF
#!/bin/sh
[ "${3:-}" = rosetta ] && echo 1 || exit 1
EOF
  chmod +x "$WORK/fake/uname" "$WORK/fake/sysctl"
}
for combo in "Linux aarch64" "Linux armv7l" "Darwin x86_64" "FreeBSD amd64" "Linux riscv64"; do
  # shellcheck disable=SC2086
  fake $combo
  set +e
  out=$(PATH="$WORK/fake:$PATH" "$BASH" "$ROOT/install.sh" --dry-run 2>&1); rc=$?
  set -e
  if [ $rc -ne 0 ] && grep -q 'no prebuilt release' <<< "$out" && grep -qi 'no verified' <<< "$out" && ! grep -q './setup.sh' <<< "$out" && grep -q '(recommended)' <<< "$out"; then
    record "detect/$combo" 0 "unsupported, exit $rc"
  else
    record "detect/$combo" 1 "$out"
  fi
done
fake Darwin x86_64 rosetta
out=$(PATH="$WORK/fake:$PATH" "$BASH" "$ROOT/install.sh" --dry-run 2>&1) && grep -q 'aarch64-apple-darwin' <<< "$out" && record detect/rosetta 0 "x86_64 shell on Apple silicon picks aarch64-apple-darwin" || record detect/rosetta 1 "$out"
fake Darwin arm64
out=$(PATH="$WORK/fake:$PATH" "$BASH" "$ROOT/install.sh" --dry-run 2>&1) && grep -q 'aarch64-apple-darwin' <<< "$out" && record detect/macos-arm64 0 "aarch64-apple-darwin" || record detect/macos-arm64 1 "$out"

echo
echo "passed: $PASS  failed: $FAIL  skipped: $SKIP"
if [ "$SKIP" -ne "$EXPECTED_SKIPS" ]; then
  printf 'Required coverage is incomplete. Run as an unprivileged user and rerun the selected matrix.\n' >&2
  exit 1
fi
[ "$FAIL" -eq 0 ]
