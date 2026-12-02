#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.."
export CARGO_TARGET_DIR=/data/cache/targets/v080-rc1 CARGO_BUILD_JOBS=10
validation=docs/reports/v0.8.0-rc1/validation
git rev-parse HEAD > "$validation/checkpoint-support-source.txt"
run_check() {
    local name=$1 status=0
    shift
    rm -f -- "$validation/$name.exit"
    "$@" > "$validation/$name.log" 2>&1 || status=$?
    printf '%s\n' "$status" > "$validation/$name.exit"
    printf '%s: %s\n' "$name" "$status"
    return "$status"
}
run_check setup scripts/test-setup.sh
run_check setup-doctor scripts/test-setup-doctor.sh
run_check tap scripts/test-update-homebrew-tap.sh
run_check shellcheck bash -c 'git ls-files -z -- "scripts/*.sh" setup.sh install.sh | xargs -0 shellcheck'
