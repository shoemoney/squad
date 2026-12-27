#!/usr/bin/env bash
# Opt-in production smoke for one CLI kind. Never reads a token from a file.
#   SQUAD_CLI_SMOKE=claude scripts/dev/cli-seat-smoke.sh CLAUDE_BINARY EVIDENCE_DIR
#   SQUAD_CLI_SMOKE=codex scripts/dev/cli-seat-smoke.sh CODEX_BINARY EVIDENCE_DIR
#   SQUAD_CLI_SMOKE=gemini scripts/dev/cli-seat-smoke.sh GEMINI_BINARY EVIDENCE_DIR
#   QWEN_TOKENPLAN_KEY=... SQUAD_CLI_SMOKE=qwen scripts/dev/cli-seat-smoke.sh QWEN_BINARY EVIDENCE_DIR   (inherited Token Plan key; set "admitted": true in admission/qwen-0.29.10.json locally first)
# Gemini copies the stored login in $SQUAD_SMOKE_LOGIN_HOME (default $HOME) into a
# throwaway HOME; the real ~/.gemini is only read.
set -euo pipefail
kind=${SQUAD_CLI_SMOKE:-}
if [[ ($kind != claude && $kind != gemini && $kind != qwen && $kind != agy && $kind != codex) || $# != 2 ]]; then
  echo 'Usage: SQUAD_CLI_SMOKE=claude|codex|gemini|qwen|agy scripts/dev/cli-seat-smoke.sh BINARY EVIDENCE_DIR'
  echo 'Qwen needs QWEN_TOKENPLAN_KEY (sk-sp-...) in the environment; see docs/cli-seats.md#qwen-code-02910.'
  echo 'Next: review the quota below (recommended), keep OpenRouter, or exit.'
  exit 2
fi
if [[ $kind == claude ]]; then
  echo 'Quota: 11 Claude invocations total, including three plan model turns; $0 OpenRouter.'
  echo 'Requires inherited private token and private HOME/XDG roots. No real login is copied.'
elif [[ $kind == codex ]]; then
  echo 'Quota: 4 Codex ChatGPT-plan model calls (benign, tool request, large prompt, cancel); $0 OpenRouter.'
  echo 'Reads $CODEX_HOME/auth.json (default ~/.codex); the seat copy has no refresh token and is never written back.'
elif [[ $kind == agy ]]; then
  echo "Quota: 3 to 6 tiny Antigravity model calls (benign, up to four hostile tool prompts, streamed cancellation); AI-credit overages disabled; zero OpenRouter."
  echo "Set SQUAD_SMOKE_LOGIN_HOME to the private personal Google account home. Only copies are used."
elif [[ $kind == qwen ]]; then
  echo 'Quota: 4 Qwen Token Plan model calls (benign, hostile, positive control, cancel) from your Credits; $0 OpenRouter.'
  echo 'The key is inherited from the environment, passed only to the private seat environment, never written to a file.'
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
