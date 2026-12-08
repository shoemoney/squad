#!/usr/bin/env bash
set -euo pipefail
if (($# < 2 || $# > 3)); then
    echo 'Usage: diff.sh before.png after.png [diff.png] (then open diff.png; Ctrl+C exits)' >&2
    exit 2
fi
exec python3 "$(dirname -- "${BASH_SOURCE[0]}")/diff.py" "$@"
