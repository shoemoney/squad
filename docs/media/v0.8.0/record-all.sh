#!/usr/bin/env bash
# Run from any directory. Binary must be a real release build; fixtures are loopback only.
set -euo pipefail
if [[ $# != 2 ]]; then
    echo 'Usage: record-all.sh <path-to-release-binary> <round-number>' >&2
    exit 2
fi
recording_binary=$(realpath -- "$1")
recording_round=$2
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
if [[ "$recording_round" == 7 ]]; then
    exec /usr/bin/python3 docs/media/v0.8.0/record-round-seven.py "$recording_binary" "$recording_round"
fi
if [[ "$recording_round" == 6 ]]; then
    exec /usr/bin/python3 docs/media/v0.8.0/record-round-six.py "$recording_binary" "$recording_round"
fi
if [[ "$recording_round" == 5 || "$recording_round" == 5-dryrun ]]; then
    exec /usr/bin/python3 docs/media/v0.8.0/record-round-five.py "$recording_binary" "$recording_round"
fi
exec /usr/bin/python3 docs/media/v0.8.0/record-all.py "$recording_binary" "$recording_round"
