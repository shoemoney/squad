#!/usr/bin/env bash
# Repeatable private tournament evidence; the brief is always read from a file.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
export PATH="$HOME/.local/bin:$PATH"
exec python3 "$root/scripts/shoe-tournament-driver.py" "$@"
