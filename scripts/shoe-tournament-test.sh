#!/usr/bin/env bash
# Repeatable private tournament evidence; the brief is always read from a file.
# --out is the private run root; the driver reserves run-NN-DATE-SHA.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
export PATH="$HOME/.local/bin:$PATH"
exec python3 "$root/scripts/shoe-tournament-driver.py" "$@"
