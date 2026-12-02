#!/usr/bin/env bash
set -uo pipefail
export PATH=/home/shoemoney/.cargo/bin:$PATH
export CARGO_TARGET_DIR=/data/cache/targets/v080-merged CARGO_BUILD_JOBS=8
out="$PWD/docs/reports/v0.8.0-merged/validation"
stage() {
 local name=$1
 shift
 "$@" > "$out/$name.log" 2>&1
 local code=$?
 echo "$code" > "$out/$name.exit"
 (( code == 0 )) || exit "$code"
}
stage full-gate env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
stage setup bash scripts/test-setup.sh
stage setup-doctor bash scripts/test-setup-doctor.sh
stage tap bash scripts/test-update-homebrew-tap.sh
stage shellcheck bash -c 'shellcheck setup.sh scripts/*.sh'
stage nextest env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG RUST_TEST_THREADS=1 NEXTEST_TEST_THREADS=1 CARGO_BUILD_JOBS=4 OPENROUTER_API_KEY= SQUAD_TEST_TIMEOUT_MULTIPLIER=10 cargo nextest run --workspace --locked --profile ci
stage captures env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG python3 scripts/onramp-evidence.py --themes --output docs/reports/v0.8.0-merged/captures
