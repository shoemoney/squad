#!/usr/bin/env bash
# Source this from a bash shell (do not execute it) to get the offline room used by
# docs/demo/peer-tournament.tape: the `peer-showcase` fixture scenario (docs/offline-fixture.md)
# with five members nicked claude, fable, gemini, grok and muse, and an empty HOME so nothing
# from the real account can reach the screen.
#
#   . docs/demo/peer-tournament-shell.sh
#
# PEER_DELAY_MS sets the reply delay in milliseconds (default 450, the pace of the recording). Build first:
#   cargo build -p squad-cli --bin squad --example mock_openrouter

# shellcheck disable=SC2034  # read by fixture-shell.sh
SQUAD_FIXTURE_ARGS="--members 5 --delay-ms ${PEER_DELAY_MS:-450}"
# shellcheck disable=SC1091
. "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/fixture-shell.sh" peer-showcase || return $?
unset SQUAD_FIXTURE_ARGS
while read -r name; do unset "$name"; done < <(compgen -e | grep '^SQUAD_MODEL_')
export SQUAD_MODEL_CLAUDE=fixture/member0 SQUAD_MODEL_FABLE=fixture/member1 \
    SQUAD_MODEL_GEMINI=fixture/member2 SQUAD_MODEL_GROK=fixture/member3 \
    SQUAD_MODEL_MUSE=fixture/member4
export HOME="$SQUAD_FIXTURE_ROOT/home"
mkdir -p "$HOME"
