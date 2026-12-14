# Qwen Code 0.29.10 fixtures

Qwen has **no stored plan login on this machine** and cannot be given one without an interactive browser
sign-in, so nothing here came from a plan model. Captured 2026-12-14 with the installed `qwen`, a throwaway
private home and a **local mock OpenAI-compatible provider** (`--auth-type openai`, dummy key; scripts and
logs in `/data/cache/cli-seats/evidence-p5/qwen/captures/`). Those flags are never used by Squad.

| File | What it is |
| --- | --- |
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
