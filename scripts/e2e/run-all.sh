#!/usr/bin/env bash
# Bash 3.2: selection, hashing, timeouts and aggregation use portable Python.
set -euo pipefail
repo=$(cd -- "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
exec python3 "$repo/scripts/e2e/run_all.py" "$@"
