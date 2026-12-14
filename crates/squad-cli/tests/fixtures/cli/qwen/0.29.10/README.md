# Qwen Code 0.29.10 fixtures

Qwen remains **unadmitted**: its inherited Token Plan key route needs live qualification. Adding a key does
not enable this build, and nothing here came from a plan model. Captured 2026-12-14 with the installed `qwen`, a throwaway
private home and a **local mock OpenAI-compatible provider** (`--auth-type openai`, dummy key; scripts and
logs in `/data/cache/cli-seats/evidence-p5/qwen/captures/`). Production constructs its fixed Token Plan argv and private key/endpoint environment; it never accepts arbitrary capture flags.

| File | What it is |
| --- | --- |
| `token-plan-real-401-stream.jsonl` | Real Token Plan endpoint HTTP 401 with an invalid key; quota-free capture, not a model call |
| `token-plan-502-stream.jsonl` | Mock provider outage; ordinary failure |
| `token-plan-invalid-key-stream.jsonl` | Mock invalid-key refusal |
| `token-plan-quota-exit55-stderr.txt` | Mock exhausted Credits: HTTP 429 retry diagnostic and wall-time abort |
| `token-plan-quota-retry-stream.jsonl` | Native status-free system/retry envelope from mock HTTP 429 |
| `token-plan-ratelimit-exit55-stderr.txt` | Mock rate-limit HTTP 429 retry diagnostic and wall-time abort |
| `token-plan-unpurchased-stream.jsonl` | Mock model-not-purchased refusal |
| `help.txt` | `qwen --help`; the flag contract test scans it |
| `logged-out-stream.jsonl` | No auth selected: `result` with `is_error` and "No auth type is selected" |
| `mock-text-stream.jsonl` | Real event envelope for a framed text answer |
| `mock-tool-cap-stream.jsonl` | The model asked for a shell tool; exit 55 follows, no `result` event |
| `mock-wall-time-stream.jsonl` | Slow provider under `--max-wall-time 3`; exit 55 follows |
| `exit55-tool-cap.txt` | stderr of the tool-cap abort |
| `exit55-wall-time.txt` | stderr of the wall-time abort |

A model that asked for `read_file` on a canary file under `--max-tool-calls 0` never opened it (`strace -f`:
0 `openat` calls), and the provider saw one request: the abort precedes execution.
Event types here are the survey: `system`/`init` (it lists 25 tools; Qwen has no empty-tool mode, so safety
rests on `--max-tool-calls 0` and plan mode), `stream_event` (`message_start`, `content_block_start`,
`content_block_delta`, `content_block_stop`, `message_stop`), `assistant`, `result`.

The retry capture is a real status-free `system/retry` envelope. Its associated stderr diagnostic carries
HTTP 429; only that pair stops as Quota. A 5xx/unknown retry continues. Exit 55 is classified independently
as Safety (tool cap), Timeout (wall time), otherwise Protocol, never Quota. The fake CLI emits the same
retry envelope with separate 429 and 503 retry diagnostics. OS disk-quota failures use the local-failure path.
