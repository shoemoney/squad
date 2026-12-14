#!/usr/bin/env bash
# Opt-in Linux Claude 2.1.346 production smoke. No tokens are read from files.
set -euo pipefail
if [[ ${SQUAD_CLI_SMOKE:-} != claude || $# != 2 ]]; then
  echo 'Usage: SQUAD_CLI_SMOKE=claude scripts/dev/cli-seat-smoke.sh CLAUDE_BINARY EVIDENCE_DIR'
  echo 'Next: review the 11-invocation/three-model quota below (recommended), keep OpenRouter, or exit.'
  exit 2
fi
echo 'Quota: 11 Claude invocations total, including three plan model turns; $0 OpenRouter.'
echo 'Requires inherited private token and private HOME/XDG roots. No real login is copied.'
if [[ ${SQUAD_CLI_SMOKE_CONSENT:-} != yes ]]; then
  echo '1. Exit (recommended; Enter)  2. Run smoke (type smoke)  3. Keep OpenRouter (Ctrl-D)'
  read -r answer
  [[ $answer == smoke ]] || exit 0
fi
squad_bin=${SQUAD_SMOKE_BINARY:-target/debug/squad}
mkdir -p "$2"
env -u CLAUDE_CODE_OAUTH_TOKEN strace -f -qq -e trace=%file,%network,%process -o "$2/confirm-strace.txt"   "$squad_bin" cli-seat-smoke --binary "$1" --output "$2" --confirm-only
"$squad_bin" cli-seat-smoke --binary "$1" --output "$2"
