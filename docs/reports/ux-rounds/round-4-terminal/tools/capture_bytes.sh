#!/usr/bin/env bash
# capture_bytes.sh LABEL KEY=VALUE... : run the offline room in a pty under `script`, drive a Survey,
# quit with Ctrl+C, and keep the raw output stream. The environment is built from scratch:
# only TERM and the KEY=VALUE pairs given reach the launcher (an empty VALUE is passed as empty).
set -euo pipefail
label=$1; shift
repo=$(git rev-parse --show-toplevel)
out="$repo/docs/reports/ux-rounds/round-4-terminal/bytes/$label.raw"
env_args=("PATH=$PATH" "HOME=$HOME" "TERM=xterm")
for pair in "$@"; do env_args+=("$pair"); done
{ sleep 4; printf '@all $survey Why test software?\r'; sleep 14; printf '\x03'; sleep 1; } |
  env -i "${env_args[@]}" script -qefc "stty cols 100 rows 30; exec $repo/docs/reports/ux-rounds/round-4-terminal/tools/room.sh" "$out" >/dev/null 2>&1 || true
echo "$out"
