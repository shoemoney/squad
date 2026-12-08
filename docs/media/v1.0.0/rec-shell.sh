#!/usr/bin/env bash
# Source from the repo root inside a recording shell (see the .tape files).
# REC_KEY     = env file holding OPENROUTER_API_KEY (default ~/.config/squad-media-rec.env; mode 600, kept OUTSIDE
#               the repo, never recorded). It is copied into the sandbox so no personal path shows on screen.
# REC_BIN     = release binary (default ./target/release/squad).
# REC_SANDBOX = throwaway HOME/data dir (default /tmp/sq-demo). REC_KEEP=1 keeps it between recordings.
# REC_MAX_USD = SQUAD_DAILY_MAX_USD safety net (default 0.50).
export REC_BIN=${REC_BIN:-$PWD/target/release/squad}
REC_KEY=${REC_KEY:-$HOME/.config/squad-media-rec.env}
export REC_SANDBOX=${REC_SANDBOX:-/tmp/sq-demo}
[ -n "${REC_KEEP:-}" ] || rm -rf "${REC_SANDBOX:?}"
export HOME=$REC_SANDBOX/home XDG_CONFIG_HOME=$REC_SANDBOX/home/.config XDG_DATA_HOME=$REC_SANDBOX/home/.local/share
mkdir -p "$HOME/.config/squad" "$REC_SANDBOX/work"
[ -n "${REC_NOKEY:-}${REC_KEEP:-}" ] || install -m 600 "$REC_KEY" "$HOME/.config/squad/.env"
unset OPENROUTER_API_KEY SQUAD_ENV_FILE NO_COLOR
while read -r n; do unset "$n"; done < <(compgen -v | grep '^SQUAD_MODEL_')
export SQUAD_DAILY_MAX_USD=${REC_MAX_USD:-0.50} SQUAD_DATA_DIR=$REC_SANDBOX/data SQUAD_FX=off TERM=xterm-256color COLORTERM=truecolor
export PS1='$ '
cd "$REC_SANDBOX/work"
squad() { "$REC_BIN" --env-file "$HOME/.config/squad/.env" --data-dir "$REC_SANDBOX/data" --theme dark "$@"; }
clear
