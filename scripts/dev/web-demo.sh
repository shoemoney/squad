#!/usr/bin/env bash
# Run Squad's browser interface against a fake OpenRouter, so nothing is spent and no key is needed.
#
#   scripts/dev/web-demo.sh [path/to/squad]      # default: target/release/squad
#
# It starts scripts/dev/mock-openrouter.py, writes a throwaway config, makes a small git repository to
# review, and runs `squad -w local --no-open`. Open the link Squad prints (it ends in #token=...).
# Everything lives in $DEMO_DIR (default: a new /var/tmp/squad-web-demo.XXXX) and is yours to delete.
# Variables: MOCK_PORT (8765), WEB_PORT (8790), MOCK_DELAY (seconds per streamed chunk, default 0.03),
# MOCK_FAIL (model fragments whose first call fails once), DEMO_DIR.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
bin="${1:-$here/../../target/release/squad}"
mock_port="${MOCK_PORT:-8765}"
web_port="${WEB_PORT:-8790}"
demo="${DEMO_DIR:-$(mktemp -d /var/tmp/squad-web-demo.XXXX)}"
mkdir -p "$demo/data" "$demo/home" "$demo/work"

if [ ! -d "$demo/work/.git" ]; then
  (cd "$demo/work" && git init -q . \
    && printf '# Demo\nA tiny repository for the demo.\n' > README.md \
    && mkdir -p src tests \
    && printf 'pub fn greet(name: &str) -> String { format!("Hello, {name}") }\n' > src/lib.rs \
    && printf '#[test]\nfn greets() { assert_eq!(demo::greet("a"), "Hello, a"); }\n' > tests/greet.rs \
    && printf '[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n' > Cargo.toml \
    && for f in a b c d e f; do printf 'text %s\n' "$f" > "notes-$f.txt"; done \
    && git add -A && git -c user.name=demo -c user.email=demo@example.com commit -qm demo)
fi

cat > "$demo/squad.env" <<ENV
OPENROUTER_API_KEY=sk-or-demo-not-a-real-key-123456
OPENROUTER_BASE_URL=http://127.0.0.1:${mock_port}/api/v1/
SQUAD_MODEL_GEMINI=~google/gemini-neon-latest
SQUAD_MODEL_OPUS=~anthropic/claude-opus-latest
SQUAD_MODEL_GPT=~openai/gpt-sol-latest
SQUAD_MODEL_GROK=~x-ai/grok-latest
SQUAD_MODEL_DEEPSEEK=~deepseek/deepseek-flash-latest
SQUAD_MODEL_KIMI=~moonshotai/kimi-pro-latest
SQUAD_JUDGE_MODEL=~anthropic/claude-fable-latest
SQUAD_FORMAT_MODEL=~deepseek/deepseek-flash-latest
SQUAD_FALLBACK_MODELS=
SQUAD_DAILY_MAX_USD=5
SQUAD_DATA_DIR=$demo/data
ENV

python3 "$here/mock-openrouter.py" --port "$mock_port" &
mock=$!
trap 'kill "$mock" 2>/dev/null || true' EXIT
sleep 0.5
cd "$demo/work"
echo "demo folder: $demo (run folders appear under $demo/work/squad-prds)"
HOME="$demo/home" "$bin" --env-file "$demo/squad.env" -w local --port "$web_port" --no-open
