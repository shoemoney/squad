#!/usr/bin/env bash
# Run from any directory. Binary must be a real release build; fixtures are loopback only.
set -euo pipefail
if [[ ${1:-} == --help ]]; then
    echo 'Usage: record-all.sh <path-to-release-binary> <round-number>; needs Python 3 and recording dependencies documented in recording-pipeline.md'
    exit 0
fi
if [[ $# != 2 ]]; then
    echo 'Usage: record-all.sh <path-to-release-binary> <round-number>' >&2
    exit 2
fi
command -v python3 >/dev/null 2>&1 || { echo 'Missing python3. Install Python 3, then retry.' >&2; exit 2; }
recording_binary=$(python3 -c 'from pathlib import Path; import sys; print(Path(sys.argv[1]).resolve(strict=True))' "$1")
recording_round=$2
cd "$(dirname -- "${BASH_SOURCE[0]}")/../../.."
if [[ "$recording_round" == 7 ]]; then
    exec python3 docs/media/v0.8.0/record-round-seven.py "$recording_binary" "$recording_round"
fi
if [[ "$recording_round" == 6 ]]; then
    exec python3 docs/media/v0.8.0/record-round-six.py "$recording_binary" "$recording_round"
fi
if [[ "$recording_round" == 5 || "$recording_round" == 5-dryrun ]]; then
    exec python3 docs/media/v0.8.0/record-round-five.py "$recording_binary" "$recording_round"
fi
exec python3 docs/media/v0.8.0/record-all.py "$recording_binary" "$recording_round"
