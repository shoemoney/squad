#!/usr/bin/env bash
# All edits are computed and checked before any file is written.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
exec python3 "$root/scripts/release/bump-version.py" "$@"
