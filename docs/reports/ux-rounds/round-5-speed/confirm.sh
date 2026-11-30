#!/usr/bin/env bash
# A second matched series; original attempts, including failures, stay in the report.
set -uo pipefail
report=docs/reports/ux-rounds/round-5-speed
artifacts=${1:?frozen executable directory}
for size in 140x42 80x24; do
    for phase in before after; do
        UX_SPEED_VIEWPORT=$size scripts/ux-speed.sh "$report/confirmed-$phase-typing-$size.log" python3 "$report/real-room.py" "$artifacts/$phase" target/release/examples/mock_openrouter "$artifacts/room" typing
        UX_SPEED_VIEWPORT=$size scripts/ux-speed.sh "$report/confirmed-$phase-keys-$size.log" python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py "$artifacts/$phase" target/release/examples/mock_openrouter "$artifacts/room/data"
    done
done
