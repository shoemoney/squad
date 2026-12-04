# Journey A rerun with durable reply capture

Status: completed; final PRD saved and opened. 83 forwarded free completion POSTs, 81 durable app attempts, $0. Capture is stopped; app and all state remain on disk. Pinned binary source `31f42bc88dd7`, release SHA-256 in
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
process was reattached after Patch at request 32 to preserve numeric quota/reset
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
  every 45 seconds and at each completed stage. Named completed-stage checkpoints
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

## Result

The 80×24 Enter-only journey saved a final PRD. Ernie finalized on its first
attempt: `finish_reason=stop`, 20,515 input tokens, 2,795 output tokens including
1,997 reasoning tokens, four accepted additions, three rejected duplicates or
conflicts, four sparse addLine edits. The prior document's text and order remain
protected. `saved/design-a-local-first-1-prd.md` is the resulting specification.

The earlier c1 run failed all eight finalization attempts and saved only a
partial. This observed behavior is intermittent and dependent on model-generated
inputs/replies. The earlier rejected bodies remain unavailable, so the exact
original failing rule cannot be proved. The protocol validator and finalization
prompt are byte-identical across c1 and this pinned run (`unchanged-contract.json`).
No validator or prompt relaxation was made. The accepted reply is now a golden
offline fixture; its test also proves existing-text rewrites and missing decisions
are still rejected.

| Durable attempt interval | c1 failed run | This run |
| --- | ---: | ---: |
| Whole-chain app attempts | 95 | 81 |
| Nancy attempts / interval | 28 / 1,105.107s | 28 / 686.644s |
| PRD attempts / interval | 31 / 929.026s | 22 / 479.970s |
| Finalization attempts / interval | 8 / 328.968s | 1 / 49.535s |

This run forwarded 83 completion POSTs:81 durable app attempts plus 2 transparent
transport retries. Five POSTs returned 429 (three readiness checks, two transport
retries); no account-wide daily quota pause occurred. The earlier exact wire POST
count is unavailable, so 95 must not be compared directly to 83 as matching counts.
These are single observations with different generated plans, not a controlled
speedup measurement. See `comparison.json` for all stage counts and intervals.

All 83 upstream completion bodies reached EOF and remain saved, including rejected
replies. The database quick_check passes. Ledger spent/reserved/unknown all equal
zero. Final artifact credential-prefix scan is zero. No actual key was written;
the app .env contains the non-secret proxy placeholder. Capture stopped without
removing state, snapshots, exports, raw replies or the build. The app remains open
in its saved-PRD reader. Task allowance used 83/130; 47 remain unused.

The later bounded recovery implementation is validated offline separately in
`../bounded-recovery/`. It was not the binary used for this successful journey.
Account-wide quota pause/resume was not observed live; its behavior is covered
by the focused offline quota test, not claimed as a live result.

Original runtime home/work files and redundant periodic checkpoints are retained
locally and ignored by Git; completed-stage and final SQLite backups are explicitly
committed. Raw model request/response bodies, full screen/action logs, final
exports, comparison data and verification are committed. Nothing was removed at
completion. The app remains open; the credential-bearing capture process exited.
