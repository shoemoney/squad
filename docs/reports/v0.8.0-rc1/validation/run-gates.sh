#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.."
export CARGO_TARGET_DIR=/data/cache/targets/v080-rc1 CARGO_BUILD_JOBS=10
validation=docs/reports/v0.8.0-rc1/validation
phase=${1:-all}
case "$phase" in all|full|nextest) ;; *) printf 'Usage: %s [all|full|nextest]\n' "$0" >&2; exit 2 ;; esac
if [[ "$phase" != nextest ]]; then
    git rev-parse HEAD > "$validation/gate-source.txt"
fi
run_check() {
    local name=$1 status=0
    shift
    rm -f -- "$validation/$name.exit" "$validation/$name.json"
    "$@" > "$validation/$name.log" 2>&1 || status=$?
    printf '%s\n' "$status" > "$validation/$name.exit"
    printf '%s: %s\n' "$name" "$status"
    return "$status"
}
if [[ "$phase" != nextest ]]; then
run_check full-gate env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
python3 "$validation/summarize-gates.py" cargo
run_check setup scripts/test-setup.sh
run_check setup-doctor scripts/test-setup-doctor.sh
run_check tap scripts/test-update-homebrew-tap.sh
run_check shellcheck bash -c 'git ls-files -z -- "scripts/*.sh" setup.sh install.sh | xargs -0 shellcheck'
fi
if [[ "$phase" == full || -f "$validation/defer-ci" ]]; then
    printf "Serial Nextest is a separate validation phase.\n"
    exit 0
fi
run_check nextest env RUST_TEST_THREADS=1 NEXTEST_TEST_THREADS=1 CARGO_BUILD_JOBS=4 OPENROUTER_API_KEY= SQUAD_TEST_TIMEOUT_MULTIPLIER=10 cargo nextest run --workspace --locked --profile ci

python3 "$validation/summarize-gates.py" nextest
