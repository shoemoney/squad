#!/usr/bin/env bash
set -uo pipefail
artifacts=${1:?frozen executable directory}
size=${2:?viewport}
status=0
for phase in before after; do
    echo "phase=$phase"
    if UX_SPEED_VIEWPORT=$size python3 docs/reports/ux-rounds/round-5-speed/real-room.py "$artifacts/$phase" target/release/examples/mock_openrouter "$artifacts/room" typing; then :; else status=$?; fi
done
exit "$status"
