#!/usr/bin/env bash
# Run via ux-speed.sh: one paired control per wrapper iteration, never builds.
set -euo pipefail
before=${1:?baseline executable}
after=${2:?after executable}
fixture=${3:?offline fixture executable}
python=${4:-python3}
probe=$(dirname -- "${BASH_SOURCE[0]}")/perf-event-loop.py
for build in before after; do
    binary=$before
    if [[ $build == after ]]; then binary=$after; fi
    PERF_PHASE=$build PERF_STREAM_TYPING_ONLY=1 "$python" "$probe" "$binary" "$fixture"
done
