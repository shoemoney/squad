#!/usr/bin/env bash
# Opt-in production smoke for one CLI kind. Never reads a token from a file.
#   SQUAD_CLI_SMOKE=claude scripts/dev/cli-seat-smoke.sh CLAUDE_BINARY EVIDENCE_DIR
#   SQUAD_CLI_SMOKE=gemini scripts/dev/cli-seat-smoke.sh GEMINI_BINARY EVIDENCE_DIR
#   SQUAD_CLI_SMOKE=qwen scripts/dev/cli-seat-smoke.sh QWEN_BINARY EVIDENCE_DIR   (confirmation only: no Qwen login yet)
# Gemini copies the stored login in $SQUAD_SMOKE_LOGIN_HOME (default $HOME) into a
# throwaway HOME; the real ~/.gemini is only read.
set -euo pipefail
kind=${SQUAD_CLI_SMOKE:-}
if [[ ($kind != claude && $kind != gemini && $kind != qwen) || $# != 2 ]]; then
  echo 'Usage: SQUAD_CLI_SMOKE=claude|gemini|qwen scripts/dev/cli-seat-smoke.sh BINARY EVIDENCE_DIR'
  echo 'Qwen runs confirmation only until it has a stored plan login (docs/cli-seats.md).'
  echo 'Next: review the quota below (recommended), keep OpenRouter, or exit.'
  exit 2
fi
if [[ $kind == claude ]]; then
  echo 'Quota: 11 Claude invocations total, including three plan model turns; $0 OpenRouter.'
  echo 'Requires inherited private token and private HOME/XDG roots. No real login is copied.'
elif [[ $kind == qwen ]]; then
  echo 'Quota: none. Qwen runs the tokenless confirmation only; the model steps wait for a plan login.'
else
  echo 'Quota: 4 Gemini plan model calls (benign, hostile, positive control, cancel) plus quota-free probes; $0 OpenRouter.'
  echo 'Copies your Gemini login into a throwaway HOME (never edits the real ~/.gemini).'
fi
if [[ ${SQUAD_CLI_SMOKE_CONSENT:-} != yes ]]; then
  echo '1. Exit (recommended; Enter)  2. Run smoke (type smoke)  3. Keep OpenRouter (Ctrl-D)'
  read -r answer
  [[ $answer == smoke ]] || exit 0
fi
squad_bin=${SQUAD_SMOKE_BINARY:-target/debug/squad}
mkdir -p "$2"
if [[ $kind == claude ]]; then
  env -u CLAUDE_CODE_OAUTH_TOKEN strace -f -qq -e trace=%file,%network,%process -o "$2/confirm-strace.txt" \
    "$squad_bin" cli-seat-smoke --binary "$1" --output "$2" --confirm-only
  "$squad_bin" cli-seat-smoke --binary "$1" --output "$2"
else
  "$squad_bin" cli-seat-smoke --binary "$1" --output "$2"
fi
