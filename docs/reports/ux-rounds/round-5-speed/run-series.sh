#!/usr/bin/env bash
# Freeze release executables under the supplied root before running. Never builds.
set -uo pipefail
artifacts=${1:?frozen executable directory}
report=docs/reports/ux-rounds/round-5-speed
fixture=target/release/examples/mock_openrouter
seed=$artifacts/room/data
for size in 140x42 80x24; do
    for phase in before after; do
        binary=$artifacts/$phase
        UX_SPEED_VIEWPORT=$size scripts/ux-speed.sh "$report/$phase-typing-$size.log" python3 "$report/real-room.py" "$binary" "$fixture" "$artifacts/room" typing
        UX_SPEED_VIEWPORT=$size scripts/ux-speed.sh "$report/$phase-keys-$size.log" python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py "$binary" "$fixture" "$seed"
        UX_SPEED_VIEWPORT=$size UX_SPEED_SERVER=r5speed scripts/ux-speed.sh --startup "$binary" "$fixture" > "$report/$phase-start-$size.log" 2>&1
        UX_SPEED_VIEWPORT=$size UX_SPEED_SERVER=r5speed scripts/ux-speed.sh --startup "$binary" "$fixture" "$seed" > "$report/$phase-resume-$size.log" 2>&1
        UX_SPEED_VIEWPORT=$size python3 "$report/real-room.py" "$binary" "$fixture" "$artifacts/room" idle > "$report/$phase-idle-$size.log" 2>&1
        COMPOSED_VIEWPORT=$size scripts/ux-speed.sh "$report/$phase-composed-$size.log" env COMPOSED_SECS=7 "$artifacts/$phase-composed"
    done
done
for phase in before after; do
    scripts/ux-speed.sh "$report/$phase-component.log" "$artifacts/$phase-speed" --ignored --nocapture --test-threads=1 long_session_
done
