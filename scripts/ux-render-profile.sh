#!/usr/bin/env bash
# Profile only the warm measured render_path loops; fixture setup stays disabled.
# Usage: scripts/ux-render-profile.sh PREBUILT_BINARY OUTPUT_PREFIX
set -euo pipefail
binary=${1:?prebuilt render_path binary required}
prefix=${2:?output prefix required}
mkdir -p -- "$(dirname -- "$prefix")"
profile_tmp=$(mktemp -d /tmp/squad-render-profile.XXXXXX)
original=$(cat /proc/sys/kernel/perf_event_paranoid)
cleanup() {
    sudo -n sysctl -q -w "kernel.perf_event_paranoid=$original"
    rm -rf -- "$profile_tmp"
}
trap cleanup EXIT
curl -fsSL https://raw.githubusercontent.com/brendangregg/FlameGraph/master/stackcollapse-perf.pl -o "$profile_tmp/collapse.pl"
curl -fsSL https://raw.githubusercontent.com/brendangregg/FlameGraph/master/flamegraph.pl -o "$profile_tmp/flamegraph.pl"
sudo -n sysctl -q -w kernel.perf_event_paranoid=1
mkfifo "$profile_tmp/control"
RENDER_MESSAGES=400 RENDER_FRAMES=4000 RENDER_PERF_CONTROL="$profile_tmp/control" 
export RENDER_MESSAGES RENDER_FRAMES RENDER_PERF_CONTROL
# cpu_core explicitly selects P-core events on this hybrid Intel host.
perf record --delay=-1 --control="fifo:$profile_tmp/control" -e cpu_core/cycles/u -F 499 \
    --call-graph dwarf,16384 -o "$profile_tmp/perf.data" -- "$binary" > "$prefix.log" 2>&1
perf report -i "$profile_tmp/perf.data" --stdio --no-children --call-graph none \
    --sort symbol --percent-limit 0.8 > "$prefix.txt"
perf script -i "$profile_tmp/perf.data" | perl "$profile_tmp/collapse.pl" \
    --event-filter=cpu_core/cycles/u > "$profile_tmp/stacks.folded"
perl "$profile_tmp/flamegraph.pl" --title 'Squad render path: warm frames, P-core cycles' \
    "$profile_tmp/stacks.folded" > "$prefix.svg"
