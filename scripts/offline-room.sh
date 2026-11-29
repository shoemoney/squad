#!/usr/bin/env bash
# Run the real TUI against a disposable loopback provider. No inherited credentials.
set -euo pipefail
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
scenario=happy
size=
run=false
while (($#)); do
    case "$1" in
        --scenario) scenario=${2:?scenario required}; shift 2 ;;
        --tmux) size=${2:?WxH required}; shift 2 ;;
        --run) run=true; shift ;;
        *) echo "Usage: $0 [--scenario NAME] [--tmux WxH]" >&2; exit 2 ;;
    esac
done
cd -- "$repo"
# CARGO_TARGET_DIR is deliberately ignored: use this worktree's artifacts.
if ! $run; then
    CARGO_BUILD_JOBS=8 CARGO_TARGET_DIR="$repo/target" cargo build -p squad-cli --bin squad --example mock_openrouter
fi
if [[ -n $size ]]; then
    [[ $size =~ ^([0-9]+)x([0-9]+)$ ]] || { echo 'Expected --tmux WxH' >&2; exit 2; }
    width=${BASH_REMATCH[1]}; height=${BASH_REMATCH[2]}
    printf -v command '%q --run --scenario %q' "$repo/scripts/offline-room.sh" "$scenario"
    session="squad-offline-$$"
    tmux new-session -d -s "$session" -x "$width" -y "$height" "$command"
    echo "tmux attach -t $session"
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
"$repo/target/debug/examples/mock_openrouter" --scenario "$scenario" > "$root/environment" &
provider=$!
ready=false
for ((i=0; i<200; i++)); do
    if ! kill -0 "$provider" 2>/dev/null; then echo 'Fixture failed to start' >&2; exit 1; fi
    if [[ $(tail -n 1 "$root/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]]; then ready=true; break; fi
    sleep 0.05
done
$ready || { echo 'Fixture startup timed out' >&2; exit 1; }
# Only fixture-owned exports enter the cleared child environment.
# Use a read loop for macOS's Bash 3.2, which does not have mapfile.
exports=()
while IFS= read -r entry || [[ -n $entry ]]; do
    exports+=("$entry")
done < <(sed -e 's/^export //' -e "s/'//g" "$root/environment")
mkdir -p "$root/home" "$root/data"
cd -- "$root/home"
env -i "PATH=$PATH" "HOME=$root/home" "TERM=${TERM:-xterm-256color}" "${exports[@]}" \
    "$repo/target/debug/squad" --env-file /dev/null --data-dir "$root/data"
