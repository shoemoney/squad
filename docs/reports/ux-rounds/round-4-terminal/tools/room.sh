#!/usr/bin/env bash
# room.sh [--scenario NAME]: like scripts/offline-room.sh --run, but also passes SQUAD_MOUSE through
# (the stock launcher only forwards NO_COLOR, COLORTERM and SQUAD_THEME) and honours
# R4E_SCENARIO, R4E_CONFIRM_USD (cost-preview threshold) and R4E_BIN_DIR (a directory holding
# `squad` and `mock_openrouter`; default is this worktree's debug build).
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
bin=${R4E_BIN_DIR:-$repo/target/r4e-bin}
if [[ -z ${R4E_BIN_DIR:-} ]]; then
  mkdir -p "$bin"; ln -sf "$repo/target/debug/squad" "$bin/squad" 2>/dev/null || true; ln -sf "$repo/target/debug/examples/mock_openrouter" "$bin/mock_openrouter" 2>/dev/null || true
fi
scenario=${R4E_SCENARIO:-happy}; [[ ${1:-} == --scenario ]] && scenario=$2
root=$(mktemp -d); provider=
trap '[[ -n $provider ]] && kill "$provider" 2>/dev/null; rm -rf -- "$root"' EXIT
"$bin/mock_openrouter" --scenario "$scenario" ${R4E_DELAY_MS:+--delay-ms "$R4E_DELAY_MS"} > "$root/environment" &
provider=$!
for _ in $(seq 200); do [[ $(tail -n 1 "$root/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]] && break; sleep 0.05; done
mapfile -t exports < <(sed -e 's/^export //' -e "s/'//g" "$root/environment")
[[ -n ${R4E_CONFIRM_USD:-} ]] && exports+=("SQUAD_DEBATE_CONFIRM_USD=$R4E_CONFIRM_USD")
mkdir -p "$root/home" "$root/data"; cd "$root/home"
pass=(); for n in NO_COLOR COLORTERM SQUAD_THEME SQUAD_MOUSE COLORFGBG DISPLAY WAYLAND_DISPLAY SSH_TTY SSH_CONNECTION; do [[ -v $n ]] && pass+=("$n=${!n}"); done
env -i "PATH=$PATH" "HOME=$root/home" "TERM=${TERM:-xterm-256color}" "${pass[@]}" "${exports[@]}" \
  "$bin/squad" --env-file /dev/null --data-dir "$root/data"
