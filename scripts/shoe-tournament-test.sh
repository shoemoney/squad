#!/usr/bin/env bash
# Repeatable private tournament evidence; the brief is always read from a file.
# --out is the private run root; the driver reserves run-NN-DATE-SHA.
# --guided walks native startup/result menus and chained follow-ups.
# Modes: free | paid-cheap | paid-flagship | both (paid-cheap, then free).
set -euo pipefail
export PATH="$HOME/.local/bin:$PATH"
exec python3 "$(dirname -- "${BASH_SOURCE[0]}")/shoe-tournament-driver.py" "$@"
