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
# permission refusal. Use --host-only to deliberately omit Docker.
# Docker Desktop uses host.docker.internal; override SQUAD_TEST_DOCKER_HOST
# when using a different VM. Inherited host-only settings never weaken the default.
# Tests the checkout's installer with a published release resolved once per run.
# Archives are captured once, checksum-pinned at install time, and remeasured.
# Use the strict release verifier for source/inventory qualification of a local build.

# shellcheck disable=SC2015,SC2012
set -euo pipefail

if [[ ${1:-} == --help ]]; then
  cat <<'EOF'
Usage: scripts/test-install.sh [--full | --host-only]
Run as an unprivileged user with Python 3, shellcheck, curl, tar and network access.
  Full matrix (default)   Start Docker and run every case against one published release.
  Native-only matrix     Pass --host-only to omit the seven Docker cases (NOT_RUN).
Set SQUAD_TEST_VERSION to select a published tag. The default resolves latest once.
Set SQUAD_TEST_PREVIOUS_VERSION to override the published upgrade base.
Use scripts/release/verify_release.py for local candidate qualification.
EOF
  exit 0
fi
matrix_mode() {
  # Explicit invocation controls coverage; inherited environment cannot omit rows.
  case "${1:---full}" in
    --full) HOST_ONLY=0 ;;
    --host-only) HOST_ONLY=1 ;;
    *) printf 'Unknown mode. Choose --full (recommended), --host-only, or --help.\n' >&2; return 2 ;;
  esac
  [ "$#" -le 1 ] || return 2
}
matrix_mode "$@"
for tool in python3 shellcheck curl tar; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Missing $tool. Install the test-driver prerequisites listed at the top of scripts/test-install.sh, then retry." >&2; exit 2; }
done
ROOT=$(cd "$(dirname "$0")/.." && pwd)
WORK=$(mktemp -d "${TMPDIR:-/tmp}/squad-install-test.XXXXXX")
PORT="${SQUAD_TEST_PORT:-0}"
PASS=0
FAIL=0
SKIP=0
SERVER_PID=""
ACTIVE_CONTAINER=""
HOST_OS=$(uname -s)
HOST_TARGET=x86_64-unknown-linux-gnu
DOCKER_TARGET=x86_64-unknown-linux-gnu
EXPECTED_SKIPS=0
CONTAINER_PATH=/usr/local/bin:/usr/bin:/bin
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
  local status=$?
  if [ -n "$ACTIVE_CONTAINER" ]; then
    if docker rm -f "$ACTIVE_CONTAINER" >/dev/null 2>&1; then ACTIVE_CONTAINER=""
    else
      printf 'Cleanup incomplete: owned container %s remains; run docker rm -f on that name. Logs retained at %s.\n' "$ACTIVE_CONTAINER" "$WORK" >&2
      status=1
    fi
  fi
  if [ -n "$SERVER_PID" ]; then
    kill "$SERVER_PID" 2>/dev/null || true
    wait "$SERVER_PID" 2>/dev/null || true
  fi
  chmod -R u+rwx "$WORK" 2>/dev/null || true
  if [ -z "$ACTIVE_CONTAINER" ] && [ "$status" -eq 0 ] && [ "$FAIL" -eq 0 ]; then
    rm -rf "$WORK"
  else
    printf 'Run evidence retained at %s. Inspect logs and retry the selected matrix, or cancel.\n' "$WORK" >&2
  fi
  exit "$status"
}
trap cleanup EXIT

record() { # record <name> <rc> <detail>
  if [ "$2" -eq 77 ]; then
    SKIP=$((SKIP + 1)); printf 'NOT_RUN  %s  %s\n' "$1" "$3"
  elif [ "$2" -eq 0 ]; then
    local evidence="non-install contract"
    if [ "$#" -ge 4 ]; then evidence=$4; fi
    case "$1" in
      host/install|host/upgrade-over-existing|host/home-unset-with-dir|host/no-stray-files|host/uninstall*) evidence="archive=${A:-unavailable} sha256=${HOST_ARCHIVE_SHA256:-unavailable}" ;;
      ubuntu*|debian*|fedora*) evidence="archive=squad-cli-${DOCKER_TARGET:-unavailable}.tar.xz sha256=${DOCKER_ARCHIVE_SHA256:-unavailable}" ;;
    esac
    PASS=$((PASS + 1)); printf 'PASS  %s  %s; %s\n' "$1" "$3" "$evidence"
  else
    FAIL=$((FAIL + 1)); printf 'FAIL  %s  %s\n' "$1" "$3"
  fi
}

# Offline native stock-PATH contracts run before the network release matrix.
python3 "$ROOT/scripts/test-stock-machine.py"
python3 "$ROOT/scripts/test-installer-matrix-contracts.py"

mkdir -p "$WORK/serve" "$WORK/mirror"
cp "$ROOT/install.sh" "$WORK/serve/install.sh"
python3 "$ROOT/scripts/installer_matrix_contracts.py" serve "$WORK/serve" "$SERVER_BIND" "$PORT" "$WORK/server.ready" >"$WORK/server.log" 2>&1 &
SERVER_PID=$!
for _ in {1..100}; do
  [ ! -s "$WORK/server.ready" ] || break
  kill -0 "$SERVER_PID" 2>/dev/null || { cat "$WORK/server.log" >&2; echo "Mirror startup failed. Choose a free SQUAD_TEST_PORT and retry, or cancel." >&2; exit 1; }
  sleep 0.05
done
[ -s "$WORK/server.ready" ] && kill -0 "$SERVER_PID" 2>/dev/null || { echo 'Mirror server did not become ready. Retry with a free SQUAD_TEST_PORT, or cancel.' >&2; exit 1; }
PORT=$(cat "$WORK/server.ready")
curl -fsSL "http://127.0.0.1:$PORT/install.sh" -o "$WORK/served-installer"
cmp "$ROOT/install.sh" "$WORK/served-installer"
ln -s "$WORK/mirror" "$WORK/serve/mirror"

# 1. Static analysis.
if shellcheck -s bash "$ROOT/install.sh"; then record shellcheck 0 clean; else record shellcheck 1 findings; fi

# Release assets for the mirror-based cases.
TAG="${SQUAD_TEST_VERSION:-$(curl -fsSLI -o /dev/null -w '%{url_effective}' https://github.com/shoemoney/squad/releases/latest | sed 's|.*/||')}"
TAG="v${TAG#v}"
DEFAULT_PREVIOUS_TAG=v0.8.0
if [[ $TAG == "$DEFAULT_PREVIOUS_TAG" ]]; then DEFAULT_PREVIOUS_TAG=v0.7.0; fi
PREVIOUS_TAG=${SQUAD_TEST_PREVIOUS_VERSION:-$DEFAULT_PREVIOUS_TAG}
PREVIOUS_TAG="v${PREVIOUS_TAG#v}"
if [[ $TAG == "$PREVIOUS_TAG" ]]; then
  printf 'Choose a distinct older published tag with SQUAD_TEST_PREVIOUS_VERSION and rerun (recommended), or cancel.\n' >&2
  exit 2
fi
A="squad-cli-$HOST_TARGET.tar.xz"
for target in x86_64-unknown-linux-gnu aarch64-apple-darwin; do
  archive="squad-cli-$target.tar.xz"
  for f in "$archive" "$archive.sha256"; do
    curl -fsSL -o "$WORK/mirror/$f" "https://github.com/shoemoney/squad/releases/download/$TAG/$f"
  done
done
python3 "$ROOT/scripts/installer_matrix_contracts.py" pin "$WORK/mirror" >"$WORK/archive-pins.json"
archive_pin() { python3 "$ROOT/scripts/installer_matrix_contracts.py" digest "$WORK/archive-pins.json" "$1"; }
HOST_ARCHIVE_SHA256=$(archive_pin "$A")
DOCKER_ARCHIVE_SHA256=$(archive_pin "squad-cli-$DOCKER_TARGET.tar.xz")
mkdir "$WORK/previous"
for f in "$A" "$A.sha256"; do
  curl -fsSL -o "$WORK/previous/$f" "https://github.com/shoemoney/squad/releases/download/$PREVIOUS_TAG/$f"
done
python3 "$ROOT/scripts/installer_matrix_contracts.py" pin "$WORK/previous" >"$WORK/previous-pins.json"
PREVIOUS_SHA256=$(python3 "$ROOT/scripts/installer_matrix_contracts.py" digest "$WORK/previous-pins.json" "$A")
ln -s "$WORK/previous" "$WORK/serve/previous"
chmod -R a-w "$WORK/mirror" "$WORK/previous"
echo "release under test: $TAG"
cat "$WORK/archive-pins.json"

# 2. Docker matrix: image x fetcher.
prep() { # prep <image> <tool>
  case "$1" in
    ubuntu* | debian*) echo "apt-get update -qq >/dev/null && apt-get install -y -qq $2 xz-utils python3 ca-certificates dash >/dev/null && apt-get remove -y -qq $([ "$2" = curl ] && echo wget || echo curl) >/dev/null" ;;
    fedora*) if [ "$2" = wget ]; then echo "dnf install -y -q wget xz python3 dash >/dev/null && if command -v curl >/dev/null; then rm -f \$(command -v curl); fi"; else echo "dnf install -y -q --allowerasing curl xz python3 dash >/dev/null && if command -v wget >/dev/null; then rpm -e --nodeps wget; fi"; fi ;;
    alpine*) echo "apk add -q bash $2 xz ca-certificates && rm -f /usr/bin/$([ "$2" = curl ] && echo wget || echo curl) /bin/$([ "$2" = curl ] && echo wget || echo curl)" ;;
  esac
}

snapshot_container() {
  docker exec "$ACTIVE_CONTAINER" sh -c '
    set -e
    for root in /home/tester /tmp /var/tmp /dev/shm; do
      test -d "$root" || exit 1
      find "$root" -exec ls -ldn {} +
      find "$root" -type f -exec sh -c '"'"'for path do cksum "$path" || exit 1; done'"'"' sh {} +
    done
  ' | LC_ALL=C sort
}

docker_case() { # docker_case <image> <tool> <expect: ok|refuse>
  local image=$1 tool=$2 expect=$3 log="$WORK/$1-$2.log" url="http://$DOCKER_HOST_ADDRESS:$PORT/install.sh" pipe rc install_args state_rc=1 version quoted_url cleanup_rc=0 isolation_missing=0
  printf -v quoted_url '%q' "$url"
  if [ "$tool" = curl ]; then pipe="curl -fsSL $quoted_url | bash"; else pipe="wget -qO- $quoted_url | bash"; fi
  printf -v install_args ' -s -- --version %q' "$TAG"
  pipe+=$install_args
  set +e
  ACTIVE_CONTAINER="squad-install-test-${WORK##*.}-${image//[:\/]/_}-$tool"
  docker run -d --name "$ACTIVE_CONTAINER" --cpus 2 --memory 4g "${DOCKER_OPTIONS[@]}" "$image" sleep infinity >"$log" 2>&1
  rc=$?
  if [ "$rc" -eq 0 ]; then
    docker exec "$ACTIVE_CONTAINER" sh -c "
    set -e
    $(prep "$image" "$tool") || { echo 'container provisioning failed' >&2; exit 1; }
    PATH=\"$CONTAINER_PATH\"; export PATH
    command -v $tool >/dev/null || { echo \"fetcher isolation unavailable: $tool missing\" >&2; exit 77; }
    $( [ "$tool" = wget ] && echo 'if command -v curl >/dev/null; then echo "fetcher isolation unavailable: curl remains" >&2; exit 77; fi' || echo 'if command -v wget >/dev/null; then echo "fetcher isolation unavailable: wget remains" >&2; exit 77; fi' )
    mkdir -p /home/tester
    chown 1000:1000 /home/tester
  " >>"$log" 2>&1
    rc=$?
    if [ "$rc" -eq 77 ] && grep -q "^fetcher isolation unavailable:" "$log"; then isolation_missing=1; fi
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
    docker exec --user 1000:1000 --workdir /home/tester "$ACTIVE_CONTAINER" env -i HOME=/home/tester PATH="$CONTAINER_PATH" TERM=xterm SQUAD_INSTALL_RECEIPT=/home/tester/.archive-receipt SQUAD_BASE_URL="http://$DOCKER_HOST_ADDRESS:$PORT/mirror" SQUAD_EXPECTED_ARCHIVE_SHA256="$DOCKER_ARCHIVE_SHA256" bash -c "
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
    docker exec "$ACTIVE_CONTAINER" cat /home/tester/.archive-receipt >"$log.receipt" 2>>"$log" &&
      python3 "$ROOT/scripts/installer_matrix_contracts.py" receipt "$DOCKER_ARCHIVE_SHA256" "$log.receipt"
    rc=$?
    if [ "$rc" -ne 0 ]; then echo "missing or wrong archive-use receipt" >>"$log"; fi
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
  if docker rm -f "$ACTIVE_CONTAINER" >>"$log" 2>&1; then
    ACTIVE_CONTAINER=""
  else
    cleanup_rc=1
    rc=1
    # Preserve the handle for EXIT cleanup and stop before creating another.
    printf 'Container cleanup failed: %s. Retry docker rm -f for this owned container or cancel.\n' "$ACTIVE_CONTAINER" >&2
  fi
  set -e
  if [ "$cleanup_rc" -eq 0 ] && [ "$isolation_missing" -eq 1 ]; then
    record "$image/$tool" 77 "fetcher isolation unavailable. A — Repair the image so only $tool is on the test PATH, then rerun scripts/test-install.sh --full (recommended). B — Cancel and keep the NOT_RUN result. See $log."
    return 0
  fi
  if [ "$expect" = ok ]; then
    if [ "$rc" -eq 0 ]; then
      record "$image/$tool" 0 "$version, doctor diagnosed missing API key"
    else
      record "$image/$tool" 1 "see $log"; tail -20 "$log"
    fi
  else
    if [ "$cleanup_rc" -eq 0 ] && [ "$state_rc" -eq 0 ] && [ -f "$log.install" ] && python3 "$ROOT/scripts/installer_matrix_contracts.py" musl-refusal "$rc" "$log.install"; then
      record "$image/$tool" 0 "refused: $(grep -i -m1 'musl' "$log")"
    else
      record "$image/$tool" 1 "expected musl refusal with unchanged /home/tester, /tmp, /var/tmp and /dev/shm; see $log"; tail -20 "$log"
    fi
  fi
  [ "$cleanup_rc" -eq 0 ] || return 1
}

# Run sequentially: CI may share this Docker daemon with other jobs.
if [[ $HOST_ONLY == 1 ]]; then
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
  printf 'Docker is required for the Linux container matrix. Start Docker, or pass --host-only for native checks.\n' >&2
  exit 1
fi

# 3. Host cases against a local mirror (no GitHub round trips for these).
# Keep native cases out of the caller's shell profiles and installer settings.
# Do this after Docker so its real connection context remains available.
mkdir -p "$WORK/home"
export HOME="$WORK/home" SQUAD_MODIFY_PATH=0
unset SQUAD_INSTALL_DIR SQUAD_VERSION
export SQUAD_BASE_URL="http://127.0.0.1:$PORT/mirror"
run() { env -i HOME="$HOME" PATH=/usr/bin:/bin:/usr/sbin:/sbin TERM=xterm-256color SQUAD_BASE_URL="$SQUAD_BASE_URL" SQUAD_VERSION="${INSTALL_TAG:-$TAG}" SQUAD_EXPECTED_ARCHIVE_SHA256="${INSTALL_SHA256:-$HOST_ARCHIVE_SHA256}" SQUAD_INSTALL_RECEIPT="${INSTALL_RECEIPT:-$WORK/native-unused.receipt}" /bin/bash "$ROOT/install.sh" "$@"; }
check_receipt() { python3 "$ROOT/scripts/installer_matrix_contracts.py" receipt "$1" "$2"; }
check_version() {
  local output
  output=$("$1" --version) && python3 "$ROOT/scripts/installer_matrix_contracts.py" version "$2" "$HOST_TARGET" "$output"
}

D="$WORK/inst"
if out=$(INSTALL_RECEIPT="$WORK/fresh.receipt" run --dir "$D" 2>&1) && check_receipt "$HOST_ARCHIVE_SHA256" "$WORK/fresh.receipt" && [ -x "$D/squad" ] && version=$("$D/squad" --version) && python3 "$ROOT/scripts/installer_matrix_contracts.py" version "$TAG" "$HOST_TARGET" "$version"; then
  record host/install 0 "$version"
else
  record host/install 1 "$out"
  printf 'Native install failed; stopping before dependent upgrade/uninstall cases. Fix the error above and rerun.\n' >&2
  exit 1
fi
# Upgrade a separate prefix seeded with a different, independently pinned release.
U="$WORK/upgrade"
if out=$(SQUAD_BASE_URL="http://127.0.0.1:$PORT/previous" INSTALL_TAG="$PREVIOUS_TAG" INSTALL_SHA256="$PREVIOUS_SHA256" INSTALL_RECEIPT="$WORK/previous.receipt" run --dir "$U" 2>&1) &&
  check_receipt "$PREVIOUS_SHA256" "$WORK/previous.receipt" &&
  check_version "$U/squad" "$PREVIOUS_TAG" &&
  old_binary_sha256=$(python3 "$ROOT/scripts/installer_matrix_contracts.py" identity "$U/squad") &&
  out=$(INSTALL_RECEIPT="$WORK/upgrade.receipt" run --dir "$U" 2>&1) &&
  check_receipt "$HOST_ARCHIVE_SHA256" "$WORK/upgrade.receipt" &&
  check_version "$U/squad" "$TAG" &&
  new_binary_sha256=$(python3 "$ROOT/scripts/installer_matrix_contracts.py" identity "$U/squad") &&
  [ "$old_binary_sha256" != "$new_binary_sha256" ] && [ "$(ls -A "$U")" = squad ]; then
  record host/upgrade-over-existing 0 "$PREVIOUS_TAG (archive $PREVIOUS_SHA256, binary $old_binary_sha256) replaced by $TAG (binary $new_binary_sha256), only squad remains"
else
  record host/upgrade-over-existing 1 "old version, new version, binary replacement or archive receipt check failed; $out"
fi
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
if [ "$rc" -eq 1 ] && grep -q 'checksum mismatch' <<< "$out" && [ ! -e "$WORK/badinst/squad" ]; then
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
elif [ "$rc" -eq 1 ] && grep -q 'not writable' <<< "$out"; then record host/non-writable-dir 0 "refused cleanly"
else record host/non-writable-dir 1 "$out"; fi

# HOME unset, no --dir.
set +e
out=$(env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin SQUAD_BASE_URL="$SQUAD_BASE_URL" SQUAD_VERSION="$TAG" SQUAD_EXPECTED_ARCHIVE_SHA256="$HOST_ARCHIVE_SHA256" /bin/bash "$ROOT/install.sh" 2>&1); rc=$?
set -e
if [ "$rc" -eq 1 ] && grep -q 'HOME is not set' <<< "$out"; then record host/home-unset 0 "refused cleanly"; else record host/home-unset 1 "$out"; fi
out=$(env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin SQUAD_BASE_URL="$SQUAD_BASE_URL" SQUAD_VERSION="$TAG" SQUAD_EXPECTED_ARCHIVE_SHA256="$HOST_ARCHIVE_SHA256" SQUAD_INSTALL_RECEIPT="$WORK/nohome.receipt" /bin/bash "$ROOT/install.sh" --dir "$WORK/nohome" 2>&1) && check_receipt "$HOST_ARCHIVE_SHA256" "$WORK/nohome.receipt" && check_version "$WORK/nohome/squad" "$TAG" && record host/home-unset-with-dir 0 "installed with --dir" || record host/home-unset-with-dir 1 "$out"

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
  if [ "$rc" -eq 1 ] && grep -q 'no prebuilt release' <<< "$out" && grep -qi 'no verified' <<< "$out" && ! grep -q './setup.sh' <<< "$out" && grep -q '(recommended)' <<< "$out"; then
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
if python3 "$ROOT/scripts/installer_matrix_contracts.py" remeasure "$WORK/mirror" "$WORK/archive-pins.json" &&
   python3 "$ROOT/scripts/installer_matrix_contracts.py" remeasure "$WORK/previous" "$WORK/previous-pins.json"; then
  record archive/end-remeasurement 0 "archive and sidecar bytes match initial pins" "target=$(cat "$WORK/archive-pins.json") previous=$PREVIOUS_TAG:$(cat "$WORK/previous-pins.json")"
else
  record archive/end-remeasurement 1 "archive bytes changed; discard this run and retry"
fi
echo "passed: $PASS  failed: $FAIL  skipped: $SKIP"
if [ "$SKIP" -ne "$EXPECTED_SKIPS" ]; then
  printf 'Required coverage is incomplete. A — Fix each NOT_RUN prerequisite above and rerun the selected matrix (recommended). B — Cancel.\n' >&2
  exit 1
fi
[ "$FAIL" -eq 0 ]
