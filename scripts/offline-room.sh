#!/usr/bin/env bash
# Run the real TUI against a disposable loopback provider. No inherited credentials.
set -euo pipefail
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
scenario=happy
size=
run=false
members=6
confirm_usd=100
state_dir=
while (($#)); do
    case "$1" in
        --scenario) scenario=${2:?scenario required}; shift 2 ;;
        --tmux) size=${2:?WxH required}; shift 2 ;;
        --members) members=${2:?count required}; shift 2 ;;
        --run) run=true; shift ;;
        --state-dir) state_dir=${2:?state directory required}; shift 2 ;;
        --confirm-usd) confirm_usd=${2:?confirmation threshold required}; shift 2 ;;
        *) echo "Usage: $0 [--scenario NAME] [--members N] [--tmux WxH] [--confirm-usd USD] [--state-dir DIR]" >&2; exit 2 ;;
    esac
done
[[ $confirm_usd =~ ^[0-9]+([.][0-9]+)?$ ]] || { echo 'Expected a nonnegative confirmation threshold' >&2; exit 2; }
# Validate optional developer tools before starting any owned provider.
if ! $run && ! command -v cargo >/dev/null 2>&1; then
    echo 'Missing cargo. Run ./setup.sh first, then rerun scripts/offline-room.sh; put ~/.cargo/bin on PATH.' >&2
    exit 2
fi
if [[ -n $size ]] && ! command -v tmux >/dev/null 2>&1; then
    echo 'Missing tmux for --tmux. Install tmux (macOS: brew install tmux; Debian/Ubuntu: apt-get install tmux), or omit --tmux.' >&2
    exit 2
fi
cd -- "$repo"
# CARGO_TARGET_DIR is deliberately ignored: use this worktree's artifacts.
if ! $run; then
    CARGO_BUILD_JOBS=12 CARGO_TARGET_DIR="$repo/target" cargo build -p squad-cli --bin squad --example mock_openrouter
fi
if [[ -n $size ]]; then
    [[ $size =~ ^([0-9]+)x([0-9]+)$ ]] || { echo 'Expected --tmux WxH' >&2; exit 2; }
    width=${BASH_REMATCH[1]}; height=${BASH_REMATCH[2]}
    printf -v command '%q --run --scenario %q --members %q --confirm-usd %q' "$repo/scripts/offline-room.sh" "$scenario" "$members" "$confirm_usd"
    if [[ -n $state_dir ]]; then printf -v state_arg ' --state-dir %q' "$state_dir"; command+=$state_arg; fi
    session="squad-offline-$$"
    # A tmux server keeps its own environment, so hand the presentation variables over by name.
    tmux_env=()
    for name in NO_COLOR COLORTERM SQUAD_THEME; do
        if [[ -n ${!name+set} ]]; then tmux_env+=(-e "$name=${!name}"); fi
    done
    socket="squad-fixture-$$"
    tmux -L "$socket" new-session -d -s "$session" -x "$width" -y "$height" ${tmux_env[@]+"${tmux_env[@]}"} "$command"
    tmux -L "$socket" set-option -g status off
    echo "tmux -L $socket attach -t $session"
    exit
fi
for binary in "$repo/target/debug/squad" "$repo/target/debug/examples/mock_openrouter"; do
    [[ -x $binary ]] || { echo "Missing $binary. Run scripts/offline-room.sh without --run to build it first." >&2; exit 2; }
done
persistent=false
if [[ -n $state_dir ]]; then
    [[ ! -L $state_dir ]] || { echo 'State directory must not be a symlink' >&2; exit 2; }
    if [[ -d $state_dir && ! -f $state_dir/.squad-fixture && -n $(ls -A -- "$state_dir") ]]; then
        echo 'Use an empty owned directory or an existing fixture state directory' >&2; exit 2
    fi
    # Prefix relative paths so leading '-' is safe without GNU option markers.
    [[ $state_dir = /* ]] || state_dir=./$state_dir
    mkdir -p "$state_dir"
    [[ -O $state_dir ]] || { echo 'State directory must be owned by you' >&2; exit 2; }
    chmod 700 "$state_dir"
    root=$(cd -- "$state_dir" && pwd)
    touch "$root/.squad-fixture"
    persistent=true
else
    root=$(mktemp -d)
fi
provider=
cleanup() {
    if [[ -n $provider ]]; then kill "$provider" 2>/dev/null || true; wait "$provider" 2>/dev/null || true; fi
    if $persistent; then
        echo "Fixture state kept at $root; rerun with --state-dir to resume. Release URL is in $root/environment." >&2
    else
        rm -rf -- "$root"
    fi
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
if [[ $scenario == stream-barrier ]]; then
    base=$(sed -n "s/^export OPENROUTER_BASE_URL='\(.*\)api\/v1\/'/\1/p" "$root/environment")
    echo "Stream barrier: after a visible token, release with: curl -fsS ${base}fixture/release" >&2
fi
# Only fixture-owned exports enter the cleared child environment.
# Stock macOS Bash 3.2 has no mapfile. Keep each export intact, including a
# final line without a newline, without running the loop in a subshell.
exports=()
export_line=
while IFS= read -r export_line || [[ -n $export_line ]]; do
    exports+=("$export_line")
done < <(sed -e 's/^export //' -e "s/'//g" "$root/environment")
exports+=("SQUAD_DEBATE_CONFIRM_USD=$confirm_usd")
mkdir -p "$root/home" "$root/data"
resume=()
if $persistent && compgen -G "$root/data/sessions/*/squad.db" > /dev/null; then resume=(-r); fi
cd -- "$root/home"
# Terminal presentation is the only caller environment that crosses the sanitised boundary.
passthrough=()
for name in NO_COLOR COLORTERM SQUAD_THEME; do
    if [[ -n ${!name+set} ]]; then passthrough+=("$name=${!name}"); fi
done
env -i "PATH=$PATH" "HOME=$root/home" "TERM=${TERM:-xterm-256color}" ${passthrough[@]+"${passthrough[@]}"} "${exports[@]}" \
    "$repo/target/debug/squad" --env-file /dev/null --data-dir "$root/data" ${resume[@]+"${resume[@]}"}
