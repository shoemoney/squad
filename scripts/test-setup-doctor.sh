#!/usr/bin/env bash
# Exercise setup against the real built doctor, with isolated configuration/state.
set -euo pipefail
if [[ ${1:-} == --help ]]; then
    echo 'Usage: scripts/test-setup-doctor.sh; needs cargo and Python 3.9+, builds Squad via setup with disposable configuration and no provider calls'
    exit 0
fi
# setup.sh installs the pinned toolchain under CARGO_HOME without requiring it on PATH (CI containers run this
# script as a fresh user through sudo), so look there before declaring cargo missing.
if ! command -v cargo >/dev/null 2>&1 && [[ -x "${CARGO_HOME:-$HOME/.cargo}/bin/cargo" ]]; then
    PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
    export PATH
fi
for tool in cargo python3; do
    command -v "$tool" >/dev/null 2>&1 || { echo "Missing $tool. Install the developer prerequisites with ./setup.sh and put ~/.cargo/bin on PATH, then retry this test." >&2; exit 2; }
done
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$root"
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export HOME="$fixture/home" XDG_CONFIG_HOME="$fixture/config"
export SQUAD_DATA_DIR="$fixture/data" OPENROUTER_API_KEY=''
mkdir -p "$HOME"

status=0
./setup.sh --yes --config-dir > "$fixture/output" 2>&1 || status=$?
cat "$fixture/output"
printf 'missing-key setup exit: %s\n' "$status"
test "$status" -eq 0
grep -qx 'SQUAD_DOCTOR_STATUS=missing_api_key' "$fixture/output"
grep -q 'Install complete: set your key, then run squad doctor' "$fixture/output"
grep -q 'Get a key: https://openrouter.ai/keys' "$fixture/output"
grep -q 'Setup file:' "$fixture/output"
grep -q "KEY='your-key-here'" "$fixture/output"
grep -q 'Check: squad doctor --env-file' "$fixture/output"
if grep -q 'squad doctor failed' "$fixture/output"; then exit 1; fi
# The displayed command must launch the binary that setup just built, including
# when the caller uses a dedicated Cargo target directory.
python3 - "$fixture/output" <<'PY_CHECK'
from pathlib import Path
import shlex,subprocess,sys
lines=Path(sys.argv[1]).read_text().splitlines()
command=shlex.split(next(line.removeprefix('Next command: ') for line in lines if line.startswith('Next command: ')))
assert len(command)==1,command
result=subprocess.run([*command,'--version'],capture_output=True,text=True,check=True)
assert result.stdout.startswith('squad '),result.stdout
PY_CHECK

# A regular file cannot be a writable data directory, even when run as root.
printf 'obstructed\n' > "$fixture/blocked"
export SQUAD_DATA_DIR="$fixture/blocked/data"
for key in '' sk-ci-dummy; do
    export OPENROUTER_API_KEY="$key"
    status=0
    ./setup.sh --yes --config-dir > "$fixture/output" 2>&1 || status=$?
    cat "$fixture/output"
    printf 'broken-data setup exit: %s\n' "$status"
    test "$status" -ne 0
    grep -qx 'SQUAD_DOCTOR_STATUS=failed' "$fixture/output"
    grep -q 'squad doctor failed' "$fixture/output"
    if grep -q 'Install complete: set your key' "$fixture/output"; then exit 1; fi
done
printf 'Real doctor setup checks passed.\n'
