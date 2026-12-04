#!/usr/bin/env bash
# Source from repo root. Release build and loopback fixture only; no real credentials.
REC_REPO=$PWD
if [[ -n ${REC_GRID_REPORT:-} ]]; then
    /usr/bin/python3 -c 'import json,os; s=os.get_terminal_size(); json.dump({"columns":s.columns,"rows":s.lines},open(os.environ["REC_GRID_REPORT"],"w"))'
fi
REC_TARGET=${CARGO_TARGET_DIR:-/home/shoemoney/squad-targets/recordings}
REC_ROOT=$(mktemp -d)
export HOME=$REC_ROOT/home XDG_CONFIG_HOME=$REC_ROOT/home/.config XDG_DATA_HOME=$REC_ROOT/home/.local/share
mkdir -p "$HOME" "$REC_ROOT/work" "$REC_ROOT/bin"
unset OPENROUTER_API_KEY OPENROUTER_BASE_URL SQUAD_ENV_FILE NO_COLOR
while read -r name; do unset "$name"; done < <(compgen -v | rg '^SQUAD_MODEL_')
"${REC_FIXTURE:-/data/cache/targets/rc09/debug/examples/mock_openrouter}" --scenario "${1:-happy}" --members 3 --delay-ms "${REC_DELAY_MS:-180}" > "$REC_ROOT/environment" &
REC_PID=$!
disown "$REC_PID"
for ((i=0;i<200;i++)); do
    [[ $(tail -n 1 "$REC_ROOT/environment") == 'export SQUAD_DEBATE_CONFIRM_USD=100' ]] && break
    sleep .05
done
source "$REC_ROOT/environment"
export SQUAD_DAILY_MAX_USD=5
/usr/bin/python3 "$REC_REPO/docs/media/v1.0.0/pace-fixture.py" "${OPENROUTER_BASE_URL%api/v1/}" > "$REC_ROOT/proxy-url" &
REC_PROXY_PID=$!
disown "$REC_PROXY_PID"
for ((i=0;i<100;i++)); do [[ -s "$REC_ROOT/proxy-url" ]] && break; sleep .05; done
export OPENROUTER_BASE_URL=$(cat "$REC_ROOT/proxy-url")
unset SQUAD_MODEL_MEMBER0 SQUAD_MODEL_MEMBER1 SQUAD_MODEL_MEMBER2
export SQUAD_MODEL_CLAUDE=fixture/member0 SQUAD_MODEL_OPENAI=fixture/member1 SQUAD_MODEL_GEMINI=fixture/member2
export SQUAD_DATA_DIR=$REC_ROOT/data SQUAD_THEME=catppuccin-mocha SQUAD_FX=off TERM=xterm-256color COLORTERM=truecolor
# Exclude the unrelated default Perplexity seat: these stories use three entrants.
unset SQUAD_MODEL_PERPLEXITY
ln -s "${REC_BINARY:-$REC_TARGET/release/squad}" "$REC_ROOT/bin/squad"
export PATH=$REC_ROOT/bin:$PATH PS1='$ '
export REC_REPO REC_ROOT
trap 'kill "$REC_PID" "$REC_PROXY_PID" 2>/dev/null; rm -rf "$REC_ROOT"' EXIT
cd "$REC_ROOT/work"
REC_ENV_FILE=/dev/null
squad() { "${REC_BINARY:-$REC_TARGET/release/squad}" --env-file "$REC_ENV_FILE" --data-dir "$REC_ROOT/data" "$@"; }
if [[ ${2:-} == wizard ]]; then
    REC_ENV_FILE=$HOME/.config/squad/.env
    mkdir -p "$(dirname "$REC_ENV_FILE")"
    touch "$REC_ENV_FILE"
    unset OPENROUTER_API_KEY SQUAD_JUDGE_MODEL
    while read -r name; do unset "$name"; done < <(compgen -v | rg '^SQUAD_MODEL_')
fi
clear
