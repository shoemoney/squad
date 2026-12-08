#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.."
export CARGO_TARGET_DIR=/data/cache/targets/v080-rc1 CARGO_BUILD_JOBS=10
validation=docs/reports/v0.8.0-rc1/validation
run_check() {
    local name=$1 status=0
    shift
    "$@" > "$validation/$name.log" 2>&1 || status=$?
    printf '%s\n' "$status" > "$validation/$name.exit"
    printf '%s: %s\n' "$name" "$status"
    return "$status"
}
run_check setup-final scripts/test-setup.sh
run_check setup-doctor-final scripts/test-setup-doctor.sh
run_check shellcheck-final bash -c 'git ls-files -z -- "scripts/*.sh" setup.sh install.sh | xargs -0 shellcheck && shellcheck docs/reports/v0.8.0-rc1/validation/*.sh'
