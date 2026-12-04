# Journey A rerun with durable reply capture

Status: in progress. Pinned binary source `31f42bc88dd7`, release SHA-256 in
`binary.json`; release build completed once in 2m47s under the shared dev4 lock,
16 jobs, nice priority 10. Later branch source changes do not alter this binary.

Same original tracker brief and default roster: Super, Ultra, Nano; Ernie judge.
Every journey selection is Enter after typing the original brief. Terminal 80×24.

The app connects to a loopback capture proxy through `OPENROUTER_BASE_URL`.
The proxy forwards unmodified completion request bodies to real OpenRouter,
substitutes upstream authorization in memory, refuses non-concrete-free model
IDs, and hard-stops forwarding after 130 completion POSTs. Readiness checks,
retries and failed POSTs count conservatively. Metadata GETs do not count as
model requests. `request-count.json` is fsynced before each forwarded completion.

The actual key exists only in the capture command's environment; the app receives
a non-secret loopback placeholder. Its saved .env therefore contains no actual
credential. Request/authorization headers are never saved. One non-model
account-key response contained a partial credential-label prefix; that label
prefix was redacted, with a sidecar note. No model response was altered. Python
bytecode containing the scan pattern is retained compressed. Scan task outputs
for the credential prefix before committing each checkpoint.

Instrumentation differences from the original rehearsal: loopback provider URL,
HTTP/1.1 upstream capture, and the app's custom-provider catalog path. The setup
scan used the real catalog and selected the identical concrete free IDs. Do not
attribute observed timing differences solely to product code. The capture
process was reattached after Patch at request32 to preserve numeric quota/reset
headers; the app was not restarted and its journey state was not changed.

## Evidence and controls

- `wire/NNN.request.json`: exact request body, no headers.
- `wire/NNN.response.bin`: exact upstream response body/SSE bytes received,
  fsynced while streaming, including reasoning and rejected replies.
- `wire/NNN.reply.txt`, `.reasoning.txt`, `.parsed.json`: derived text, finish
  reasons and usage; raw response remains the authority.
- `requests.jsonl`: every forwarded completion, model and time.
- `frames.jsonl`, `actions.jsonl`: real screen observations and exact inputs.
- `state/home`, `state/work`: original app state and saved outputs; retained.
- `checkpoints/`: SQLite backups plus all event/attempt rows on state changes,
  every45seconds and at each completed stage. Named completed-stage checkpoints
  and completed wire captures are committed and pushed before continuing.
- `audit.py`: offline join by provider request ID, plus exact repair records.
  `latest_work_error` remains work-level; earlier causes come from mode_repairs.
- `control.py status`, `control.py send ENTER`, `control.py checkpoint LABEL`:
  local Unix socket controls. The socket is in the task's cache directory to
  avoid Unix path-length limits. `finish` stops capture without deleting state.
- `commit_checkpoint.py LABEL`: backup, scan, stage completed evidence only,
  conventional commit and push to the task branch.

A first harness launch failed on Unix socket path length before any model call.
Its launch record remains. The proxy self-test uses a fake in-memory upstream;
its 130-cap assertions do not consume any real requests and are under `self-test`.
It checks reply/finish capture, authorization substitution, paid refusal, quota
header forwarding and refusal after the cap. All data stays on disk.
