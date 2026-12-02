#!/usr/bin/env bash
set -euo pipefail
if (($# < 2 || $# > 3)); then
    echo 'Usage: diff-dir.sh before/ after/ [diffs/] (then read the table; Ctrl+C exits)' >&2
    exit 2
fi
exec python3 "$(dirname -- "${BASH_SOURCE[0]}")/diff.py" --directories "$@"
