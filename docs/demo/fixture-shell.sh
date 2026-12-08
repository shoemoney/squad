#!/usr/bin/env bash
# Source this from a bash shell (do not execute it) to get a disposable offline room.
#
#   . docs/demo/fixture-shell.sh [scenario]
#
# It starts the loopback fixture provider (docs/offline-fixture.md), exports the
# fixture environment, puts a `squad` on PATH that points at this checkout's debug
# build, and drops you into an empty scratch directory. Everything is synthetic: no
# network, no real key, no spend. Unlike scripts/offline-room.sh, the session
# survives quitting the room, so `squad` then `squad -r` can be recorded in one shell.
# Leaving the shell stops the provider and deletes the scratch directory.
#
# Build first: cargo build -p squad-cli --bin squad --example mock_openrouter

SQUAD_FIXTURE_REPO=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
for fixture_binary in "$SQUAD_FIXTURE_REPO/target/debug/squad" "$SQUAD_FIXTURE_REPO/target/debug/examples/mock_openrouter"; do
    if [[ ! -x $fixture_binary ]]; then
        echo "Missing $fixture_binary. Build first: cargo build -p squad-cli --bin squad --example mock_openrouter" >&2
        return 2
    fi
done
SQUAD_FIXTURE_ROOT=$(mktemp -d)
fixture_args=()
read -r -a fixture_args <<< "${SQUAD_FIXTURE_ARGS:-}"
"$SQUAD_FIXTURE_REPO/target/debug/examples/mock_openrouter" --scenario "${1:-happy}" ${fixture_args[@]+"${fixture_args[@]}"} \
    > "$SQUAD_FIXTURE_ROOT/environment" &
SQUAD_FIXTURE_PID=$!
disown "$SQUAD_FIXTURE_PID" 2>/dev/null
fixture_ready=false
for ((fixture_attempt=0; fixture_attempt<200; fixture_attempt++)); do
    if [[ $(tail -n 1 "$SQUAD_FIXTURE_ROOT/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]]; then fixture_ready=true; break; fi
    kill -0 "$SQUAD_FIXTURE_PID" 2>/dev/null || break
    sleep 0.05
done
if ! $fixture_ready; then
    kill "$SQUAD_FIXTURE_PID" 2>/dev/null || true
    wait "$SQUAD_FIXTURE_PID" 2>/dev/null || true
    rm -rf -- "$SQUAD_FIXTURE_ROOT"
    echo 'Fixture failed to start. Rebuild mock_openrouter, then source this script again.' >&2
    return 2
fi
# shellcheck disable=SC1091
. "$SQUAD_FIXTURE_ROOT/environment"
mkdir -p "$SQUAD_FIXTURE_ROOT/bin" "$SQUAD_FIXTURE_ROOT/work"
ln -s "$SQUAD_FIXTURE_REPO/target/debug/squad" "$SQUAD_FIXTURE_ROOT/bin/squad"
export PATH="$SQUAD_FIXTURE_ROOT/bin:$PATH"
export SQUAD_DATA_DIR="$SQUAD_FIXTURE_ROOT/data"
unset NO_COLOR
export TERM=xterm-256color COLORTERM=truecolor
# shellcheck disable=SC2064
trap "kill $SQUAD_FIXTURE_PID 2>/dev/null; rm -rf -- '$SQUAD_FIXTURE_ROOT'" EXIT
cd -- "$SQUAD_FIXTURE_ROOT/work" || return
