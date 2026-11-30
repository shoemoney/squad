#!/usr/bin/env bash
# Run the real TUI against a disposable loopback provider. No inherited credentials.
set -euo pipefail
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
scenario=happy
size=
run=false
members=6
confirm_usd=100
while (($#)); do
    case "$1" in
        --scenario) scenario=${2:?scenario required}; shift 2 ;;
        --tmux) size=${2:?WxH required}; shift 2 ;;
        --members) members=${2:?count required}; shift 2 ;;
        --run) run=true; shift ;;
        --confirm-usd) confirm_usd=${2:?confirmation threshold required}; shift 2 ;;
        *) echo "Usage: $0 [--scenario NAME] [--members N] [--tmux WxH] [--confirm-usd USD]" >&2; exit 2 ;;
    esac
done
[[ $confirm_usd =~ ^[0-9]+([.][0-9]+)?$ ]] || { echo 'Expected a nonnegative confirmation threshold' >&2; exit 2; }
cd -- "$repo"
# CARGO_TARGET_DIR is deliberately ignored: use this worktree's artifacts.
if ! $run; then
    CARGO_BUILD_JOBS=12 CARGO_TARGET_DIR="$repo/target" cargo build -p squad-cli --bin squad --example mock_openrouter
fi
if [[ -n $size ]]; then
    [[ $size =~ ^([0-9]+)x([0-9]+)$ ]] || { echo 'Expected --tmux WxH' >&2; exit 2; }
    width=${BASH_REMATCH[1]}; height=${BASH_REMATCH[2]}
    printf -v command '%q --run --scenario %q --members %q --confirm-usd %q' "$repo/scripts/offline-room.sh" "$scenario" "$members" "$confirm_usd"
    session="squad-offline-$$"
    # A tmux server keeps its own environment, so hand the presentation variables over by name.
    tmux_env=()
    for name in NO_COLOR COLORTERM SQUAD_THEME; do
        if [[ -n ${!name+set} ]]; then tmux_env+=(-e "$name=${!name}"); fi
    done
    tmux -L "${SQUAD_TMUX_SERVER:-squad-offline}" new-session -d -s "$session" -x "$width" -y "$height" ${tmux_env[@]+"${tmux_env[@]}"} "$command"
    echo "tmux -L ${SQUAD_TMUX_SERVER:-squad-offline} attach -t $session"
    exit
fi
root=$(mktemp -d)
provider=
cleanup() {
    if [[ -n $provider ]]; then kill "$provider" 2>/dev/null || true; wait "$provider" 2>/dev/null || true; fi
    rm -rf -- "$root"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
"$repo/target/debug/examples/mock_openrouter" --scenario "$scenario" --members "$members" > "$root/environment" &
provider=$!
ready=false
for ((i=0; i<200; i++)); do
    if ! kill -0 "$provider" 2>/dev/null; then echo 'Fixture failed to start' >&2; exit 1; fi
    if [[ $(tail -n 1 "$root/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]]; then ready=true; break; fi
    sleep 0.05
done
$ready || { echo 'Fixture startup timed out' >&2; exit 1; }
# Only fixture-owned exports enter the cleared child environment.
mapfile -t exports < <(sed -e 's/^export //' -e "s/'//g" "$root/environment")
exports+=("SQUAD_DEBATE_CONFIRM_USD=$confirm_usd")
mkdir -p "$root/home" "$root/data"
cd -- "$root/home"
# Terminal presentation is the only caller environment that crosses the sanitised boundary.
passthrough=()
for name in NO_COLOR COLORTERM SQUAD_THEME; do
    if [[ -n ${!name+set} ]]; then passthrough+=("$name=${!name}"); fi
done
env -i "PATH=$PATH" "HOME=$root/home" "TERM=${TERM:-xterm-256color}" ${passthrough[@]+"${passthrough[@]}"} "${exports[@]}" \
    "$repo/target/debug/squad" --env-file /dev/null --data-dir "$root/data"
