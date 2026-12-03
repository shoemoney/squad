#!/usr/bin/env bash
# Retain warm self-hosted builds unless the target or its disk needs space.
set -euo pipefail
if [[ ${RUNNER_ENVIRONMENT:-} != self-hosted ]]; then
    exit 0
fi
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v cargo >/dev/null 2>&1; then
    printf 'Cargo is not installed; no build artifacts to prune.\n'
    exit 0
fi
metadata=$(cargo metadata --no-deps --format-version 1 --offline)
target=$(printf '%s\n' "$metadata" | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
if [[ ! -d "$target" ]]; then
    printf 'Build target does not exist yet: %s\n' "$target"
    exit 0
fi
used_kib=$(du -sk "$target" | awk '{print $1}')
free_kib=$(df -Pk "$target" | awk 'END {print $4}')
printf 'Build target: %s; used=%s KiB; available=%s KiB\n' "$target" "$used_kib" "$free_kib"
if (( used_kib > 157286400 || free_kib < 62914560 )); then
    printf 'Disk limit reached; pruning Cargo artifacts. Next run rebuilds automatically.\n'
    cargo clean --offline
else
    printf 'Disk limits satisfied; retaining warm build artifacts.\n'
fi
