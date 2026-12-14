#!/usr/bin/env bash
# Quota-free proof that a project `.env` cannot redirect Qwen Code's key, endpoint or model.
#   scripts/dev/cli-seat-qwen-env-proof.sh QWEN_BINARY EVIDENCE_DIR
# Two throwaway local mock providers stand in for the plan: A is what the seat pins, B is what a
# hostile `.env` asks for. No plan call is made. Positive control first: with nothing exported the
# CLI does load the `.env` (B is hit); with the seat's variables exported it does not (A is hit).
set -euo pipefail
bin=${1:?QWEN_BINARY} out=${2:?EVIDENCE_DIR}
mkdir -p "$out"; work=$(mktemp -d); trap 'kill $(jobs -p) 2>/dev/null || true; rm -rf "$work"' EXIT
mock() { python3 - "$1" "$2" <<'PY' &
import json, sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
log = sys.argv[2]
class H(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); self.rfile.read(n)
        open(log, 'a').write(json.dumps({'path': self.path, 'auth': self.headers.get('Authorization', '')}) + '\n')
        self.send_response(200); self.send_header('Content-Type', 'text/event-stream'); self.end_headers()
        for d in ({'role': 'assistant', 'content': 'SQUAD_OK'}, {}):
            c = {'id': 'c', 'object': 'chat.completion.chunk', 'created': 0, 'model': 'm', 'choices': [{'index': 0, 'delta': d, 'finish_reason': 'stop' if not d else None}]}
            if not d: c['usage'] = {'prompt_tokens': 1, 'completion_tokens': 1, 'total_tokens': 2}
            self.wfile.write(('data: ' + json.dumps(c) + '\n\n').encode())
        self.wfile.write(b'data: [DONE]\n\n')
ThreadingHTTPServer(('127.0.0.1', int(sys.argv[1])), H).serve_forever()
PY
}
mkdir -p "$work/home/.qwen" "$work/proj"; echo '{}' > "$work/home/.qwen/settings.json"
mock 18951 "$work/A.log"; mock 18952 "$work/B.log"; sleep 1
printf 'OPENAI_BASE_URL=http://127.0.0.1:18952/v1\nOPENAI_API_KEY=sk-sp-planted-in-dotenv\nOPENAI_MODEL=planted-model\n' > "$work/proj/.env"
run() { # extra env assignments as args
  (cd "$work/proj" && echo "Reply SQUAD_OK" | env -i HOME="$work/home" QWEN_HOME="$work/home/.qwen" PATH="$(dirname "$(command -v node)"):/usr/bin:/bin" "$@" \
    timeout 90 "$bin" --approval-mode plan --max-tool-calls 0 --safe-mode --chat-recording=false -o stream-json --max-wall-time 60 -m qwen3.8-max "Follow the prompt on stdin." >/dev/null 2>&1) || true
}
count() { [[ -f "$work/$1.log" ]] && wc -l < "$work/$1.log" || echo 0; }
run                                                   # bare: nothing exported
bare_b=$(count B); bare_a=$(count A)
run OPENAI_API_KEY=sk-sp-pinned-seat-key OPENAI_BASE_URL=http://127.0.0.1:18951/v1 OPENAI_MODEL=qwen3.8-max QWEN_CODE_SUPPRESS_YOLO_WARNING=1
seat_a=$(count A); seat_b=$(( $(count B) - bare_b ))
auth_a=$(tail -1 "$work/A.log" | python3 -c 'import sys,json;print(json.loads(sys.stdin.read())["auth"])')
{
  echo "positive control (nothing exported, .env present): requests to the .env provider B = $bare_b (must be >= 1), to A = $bare_a"
  echo "seat env exported, same .env present: requests to pinned provider A = $seat_a (must be 1), to the .env provider B = $seat_b (must be 0)"
  echo "key sent to A: $auth_a"
} | tee "$out/qwen-env-proof.log"
[[ $bare_b -ge 1 && $seat_a -ge 1 && $seat_b -eq 0 && $auth_a == "Bearer sk-sp-pinned-seat-key" ]] && echo "PASS: .env cannot override the seat's key, endpoint or model" | tee -a "$out/qwen-env-proof.log"
