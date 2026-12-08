# MCP conformance evidence

The matrix was driven offline on 2026-12-02 against the built server, using
Inspector 2.17.0, Python mcp 2.3.0 and TypeScript SDK 1.32.2. Node was 26.14.0,
Python 3.15.2, Ajv 8.20.0 and jsonschema 4.26.0. Provider answers and accounting
are synthetic loopback fixtures. There were no real provider requests. The
server exposes 13 tools: five direct contests and eight supporting room/run tools.

## Matrix

The machine-readable final rows are in `matrix.json`. “Input/output schemas”
means every advertised schema was compiled; successful direct results were also
validated against their output schema by the SDK and independent validators.
Legacy tools advertise an extensible object envelope because their fields vary
by phase. Inspector `tools/list --strict` reports zero errors; nullable union
fields still produce portability warnings for non-JSON-Schema dialects.

| Client | Transport | Init/list + 13 schemas | 5 direct valid/invalid | 8 supporting valid/invalid | Progress | Cancel | Disconnect | Concurrent | Daily cap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| python | stdio | pass | pass | pass | pass | pass | pass | pass | pass |
| python | http | pass | pass | pass | pass | pass | pass | pass | pass |
| typescript | stdio | pass | pass | pass | pass | pass | pass | pass | pass |
| typescript | http | pass | pass | pass | pass | pass | pass | pass | pass |
| inspector | stdio | pass | pass | pass | pass | unverified | pass | pass | pass |
| inspector | http | pass | pass | pass | pass | unverified | pass | pass | pass |

The SDK cancel/disconnect cells and Inspector disconnect cells cover each of the five direct engines. Supporting run tools use their explicit durable cancel operation; instantaneous read tools have no mid-run cancellation case.

Each direct tool receives valid material, missing material, a wrong type,
material over 1 MiB, `../outside.md`, and an absolute outside path. Refusals must
not start work. Inspector uses an oversized **file**, since macOS cannot carry a
megabyte in an argv element; the SDKs also send oversized inline text. HTTP
inline bodies over the 1 MiB request cap receive 413, including JSON overhead.
Every supporting tool is called, then receives missing/wrong required fields or
unexpected arguments for the no-argument tools.

A final harness review caught that Inspector's original oversized-file case was
refused by the fixture HOME policy before reaching the size check. The harness
now explicitly allows its temporary project root and checks the exact error code.
All five tools were rechecked in every client on both transports: **30/30** calls
returned `MESSAGE_TOO_LARGE` for a regular 1,048,577-byte file.
[oversize-files.json](oversize-files.json) is the corrective receipt and supersedes
the original file-size cell. The needed binaries were rebuilt without debug
symbols for this final recheck, then the dedicated target was removed again.

Every direct engine is separately started with a delayed provider attempt before
SDK cancellation or abrupt client loss. The harness verifies no active contest,
queued/running contest work or unstarted reservation remains. It then waits
1.7 seconds (longer than the 1.5 second fixture delay) and checks that neither
work rows nor provider-attempt rows increase. Already started attempts may retain
charges or unresolved reservations; disconnect is not a refund. Inspector
progress is observed through transparent stdio recording and a loopback HTTP
relay. Its disconnect test cuts the transport; the HTTP CLI reconnect loop is
terminated only after the server's cleanup has been independently verified.
Inspector concurrency uses two roster calls in one session. SDK concurrency uses
one running contest plus a roster read in the same session.

## Defects fixed

- Successful direct reviews lacked a short human summary. Each mode now supplies
  a useful summary alongside the saved file, structured evidence and ledger cost.
- Direct reviews returned the core's private cached report path and internal
  contest, question-event and tie-break identifiers. The exported report is now
  the locator. Evidence UUIDs are mapped to report-local source labels, preserving
  source links and member attribution without exposing internal identifiers.
- No tool advertised an output schema. Direct schemas now describe the success
  envelope and structured error envelope. Including errors is necessary because
  TypeScript SDK 1.32.2 validates structured errors too; otherwise its schema
  exception hides the `DAILY_MAX_REACHED` refusal.
- Material selection was enforced only at runtime. Discovery now advertises
  exactly one subject/path and the actual rounds policy; numeric Rust-only
  formats are removed. Roster/history reject unexpected arguments consistently.
- An oversized refusal echoed rejected material into recovery suggestions and
  produced a very large line. Recovery payloads are bounded; error responses do
  not repeat the rejected megabyte. The Rust matrix checks their size.
- Merely advertising task support during initialize made ordinary calls return
  unsolicited task handles. Inspector then failed with “declares an output
  schema but returned no structured content.” Task opt-in now comes from the
  individual call's client-capabilities metadata. Task completion, cancellation
  and session-isolation tests retain all their assertions and explicitly opt in.
  A new regression verifies blocking calls from a task-capable client.
- Stdio EOF could shut down the room before a detached contest worker finished
  cleanup, leaving an active contest on disk. Shutdown now drains those workers.
  Blocking HTTP calls also stop when their POST response is dropped, including
  abrupt socket loss without cancellation or DELETE. Explicit tasks and durable
  run tools keep their own lifetimes.
- Cancellation during admission incorrectly used the daily-limit error code.
  It now reports `NOT_READY` with the existing cancellation diagnostic before
  dispatch, separately from a `DAILY_MAX_REACHED` refusal.

## Automation and evidence

`crates/squad-cli/tests/mcp.rs` contains the offline Rust protocol matrix. Added
regressions cover all direct tools' schemas/results/refusals on both transports,
strict-client error payloads, bounded refusals, daily-limit rejection, concurrent
HTTP calls, request cancellation, abrupt HTTP loss, stdio EOF cleanup, and explicit
task opt-in. Existing tests cover progress, task cancellation/session isolation,
free-only policy, source-file confinement, startup pings, confirmation, durable
runs and reserved-cost accounting. The MCP integration binary has 36 tests.

The [opt-in client scripts](../../../scripts/mcp-conformance/README.md) need no
network installation in CI. They use official client packages; the normal Cargo
suite does not invoke npm or pip. Scripts launch only isolated fixture processes
and clean them up. No shared service is stopped.

The full client run started before the integration merge. All six combinations
were rechecked on the merged implementation and again on final MCP code commit
`1deb329f54450b464bc9ee9cbc6432bde241930f`: all 13 schemas, all five valid direct calls,
progress per tool, and empty-argument tool validation. This contains integration
commit `da4339c2`. [postmerge.json](postmerge.json) records the final recheck.

## Workspace gate and focused corrections

The requested full command ran once, after merging integration, at source commit
`326046acf3de07662eae67ef0f126f2fc085714e`:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

`CARGO_TARGET_DIR="$HOME/squad-targets/mcp"` and `CARGO_BUILD_JOBS=8` were used.
Formatting and Clippy passed. All 36 MCP integration tests passed. The overall
workspace command exited **101**, with ten failed tests in four targets:

| Target | Full-gate observation | Subsequent check |
| --- | --- | --- |
| `squad-cli/onramp` | `review_cancelled_paid_scan_releases_inflight_holds`: five-second wait for the first fixture provider request timed out, before cancellation assertions | Same compiled test passed individually in 0.290 s |
| `squad-core/tournament_workflows` | `peer_below_quorum_is_labelled_as_judge_fallback`: 15-second wait expired; diagnostic work rows included repeated `JUDGE_INVALID_VERDICT` failures | Same compiled test passed individually in 2.224 s |
| `squad-core/tune_workflows` | Seven cases timed out at their existing 15-second waits with execution/scoring work still in progress | All seven same compiled tests passed individually; exact names/times are in the isolated receipt |
| `squad-tui/help_coverage` | New MCP diagnostic literals were absent from the checked-in help audit | Fixed within MCP code/docs; all 83 help-coverage tests now pass |

The nine scan/tournament/Tune cases were rerun separately with **unchanged compiled
binaries, assertions and timeout settings**. Their isolated passes do not turn the
failed full run into a pass, and their original root cause is not established.
No engine fail-over, budget, wizard or TUI implementation was changed.

The audit correction uses standard typed empty arguments for roster/history and
existing cause-specific MCP diagnostic wording. Only MCP entries were refreshed
in the reviewed contract data and inventory; discovery and repair assertions stay
fully enabled. The audit now checks 739 source sites / 688 contracts. The final
focused checks passed: formatting, workspace Clippy with `-D warnings`, all 36 MCP
integration tests and all 83 help-coverage tests. A second full workspace run was
not performed; a single green full gate on the final source remains unverified.
The dedicated `$HOME/squad-targets/mcp` build target was removed after testing;
shared services were left running.

Evidence: [verification receipt](verification.json),
[original full log](gate-initial.log.gz),
[unchanged isolated reruns](isolated-initial.json),
[final formatting/Clippy log](focused-final.log.gz), and
[final help suite](help-final.log.gz).

The [worked examples](../../mcp-fixture-examples.md) and [JSON excerpts](examples.json)
contain real captured fixture results. Only temporary report roots are normalized
to `/workspace`; outputs are excerpts, with no invented findings or cost figures.
The [client configuration page](../../mcp-clients.md) cites primary documentation
and includes troubleshooting drawn from observed failures.

## Unverified

- The original full workspace gate failed as detailed above. Its nine timing
  failures passed unchanged individually and the MCP audit failure is corrected;
  there is no single green final-source full workspace run.

- Inspector CLI 2.17.0 exposes no one-shot cancellation action. A configured
  `requestTimeout: 500` did not interrupt an in-flight fixture call. Its protocol
  cancellation cell is **unverified**, not a pass. Python and TypeScript SDK
  cancellation, plus Rust wire cancellation, are verified independently.
- Claude Code, Codex CLI and Cursor configuration formats were checked against
  their own documentation, including current Cursor compatibility paths. Their
  interactive applications were not launched or configured on this shared host.
- Real-provider billing, a remote TLS proxy and a live OAuth identity provider
  were outside this offline fixture run. Existing Rust auth tests remain in the
  workspace gate; this report does not claim a live deployment audit.
