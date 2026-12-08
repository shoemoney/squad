# v0.8.0 M4: contest review tools over MCP

Five direct tools expose Squad's existing contest engines, billing, reports,
progress and cancellation to coding agents. Implementation source under the final
gate: `837c99f72629617e8a3346317c4f916356706d66` on
`feat/v0.8.0-mcp-modes`. `origin/integration/v0.8.0` was fetched and merged before
the gate, including the new context recovery and plan-chain work. No main merge or tag is part of M4.

## Verified delivery gate

Source `837c99f72629617e8a3346317c4f916356706d66` passed on **dev3** with
`CARGO_BUILD_JOBS=8`, default test parallelism and timeout multiplier 1.

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace --no-fail-fast` | **2738 raw passes, 0 failures, 15 existing ignores**, 378 summaries |
| Complete gate wall time | **1040.65 s (17m20.65s)** |
| First full test build in the fresh dev3 target | **3m50s**, existing shared sccache enabled |
| First optimized release fixture on dev3 | **1m29s** |
| Final shared-server cache hit rate | **2.30% overall; 0.00% Rust** |

The Cargo totals include the nested WAL subprocess summary. No tests, assertions,
deadlines or ignore settings were weakened. The 25 MCP clients, all 41 on-ramp
cases and all 32 terminal cases passed together in this gate. No real provider or
paid model calls were made. The exact source, command and raw counts are saved in
[gate-summary.json](gate-summary.json); shared-server counters before and after
are [sccache-before.txt](sccache-before.txt) and [sccache-after.txt](sccache-after.txt).
The cache counters are cumulative, not an isolated benchmark for this task.

Dev2's shared-host runs exposed timing failures in unchanged five-second checks.
The same committed source was cloned through Git into a temporary dev3 checkout;
it was not pushed before verification. No cache configuration or native deadlines
were changed. The temporary validation checkout is removed at handoff.

## Tools and schemas

| Tool | Execution and bounds |
| --- | --- |
| `squad_negative_nancy` | At least 3 members; default 3 attack rounds per half, 1–5; one full revision between halves |
| `squad_blow_it_up` | At least 3 members; native attack/challenge/ruling/report steps |
| `squad_tournament` | At least 3 entrants or default roster; peer voting with native judge fallback; rounds follow entrant count |
| `squad_grill` | At least 2 members; first leads the supplied plan; native cross-examination/rebuild; default 3 rounds, 1–10 |
| `squad_forge` | At least 3 members; supplied plan becomes the design brief for native drafts, critique and fusion |

Shared fields are `subject?: string`, `path?: string`, `focus?: string`,
`members?: string[]`, `max_usd?: number >= 0`, `rounds?: integer`. Null is accepted
for optional fields; unknown fields are rejected. Exactly one nonempty subject/path
is required semantically. `entrants` aliases `members`. Nancy advertises a rounds
maximum of 5; Grill advertises 10 with its own schema. Other modes refuse a rounds
override. The complete JSON schema and model-facing descriptions are in
[the MCP manual](../../mcp.md) and `crates/squad-cli/src/mcp/types.rs`.

The common schema (Grill changes `rounds.maximum` to 10) is:

```json
{
  "type": "object", "additionalProperties": false,
  "properties": {
    "subject": {"type": ["string", "null"]},
    "path": {"type": ["string", "null"]},
    "focus": {"type": ["string", "null"]},
    "members": {"type": ["array", "null"], "items": {"type": "string"}},
    "max_usd": {"type": ["number", "null"], "minimum": 0},
    "rounds": {"type": ["integer", "null"], "minimum": 1, "maximum": 5}
  }
}
```

Literal material is installed after validating the control-only command: embedded
`--rounds`, mentions, assignments and `$tournament` cannot alter execution.
Canonical paths must stay under the server working directory or explicit repeated
`--allow-path` roots. Symlink escapes and environment files are refused. Inputs
are regular UTF-8 files no larger than 1 MiB; native context-fit limits still apply.

Every new front previews before dispatch, including free work. Missing `max_usd`
selects verified free members only, and requires a free judge where one can be
called. Paid/unknown-price selections require an explicit cap covering the complete
native all-attempt bound. Core daily admission, reservations and accounting remain
authoritative. Unresolved `~` selectors are refused before room opening because
identity discovery requires an unquoted generation probe. The error names every
affected model variable and supplies catalog/pinning/restart steps and next calls.
Explicit catalog model IDs are required, including when a cap is supplied. MCP protocol construction disables implicit startup pings, including
roster inspection; embedded backend health diagnostics retain their configured
policy. Legacy ask/start/confirm tools retain their existing threshold policy.

Results include full revised/champion answers, ranked findings with provenance and
status, placements, known cost/unresolved calls, plain warnings and `report_path`.
Adapter reports use the core exporter and save under `.squad/mcp-reports` in the
working directory. Pass `report_path` as the next call's `path`. The configured
provider key is redacted from structured results, text content and saved reports.

Refusals preserve numeric core diagnostics and contain labelled recovery calls and
an exit action. Conflicting subject/path inputs offer separate concrete calls;
context-fit refusals can offer a one-round retry without raising the caller's cap.
Grill takes the supplied plan directly through the native runner, avoiding an extra
initial draft call.

## Transports, progress and tasks

The **locked rmcp 3.11.0** source contains server `TaskManager`, `tasks/get`,
`tasks/update` and `tasks/cancel`. Squad advertises the
`io.modelcontextprotocol/tasks` extension. Clients declaring it receive a task and
poll `tasks/get`; other clients keep the call open with progress. Task handles and
results are in memory and do not survive restart. Native room execution/billing
remain durable. Task lifetime has its own cancellation token: the creating RPC's
token closes when its task handle returns.

Cancellation stops the native contest and releases unstarted plan reservations and
queued work. Started unresolved attempts may retain charge holds. A dropped request
keeps its cleanup worker alive until core stop/release. Progress uses durable event
cursors, so rapid fixture phases/member completions are not skipped; native provider
notices include rate-limit wait seconds. Supply `_meta.progressToken`.

Example progress stream (intervening phases omitted):

```json
{"method":"notifications/progress","params":{"progressToken":"review","progress":1,"message":"Round started: Round 0 / PREFLIGHT. Cancel with notifications/cancelled or tasks/cancel."}}
{"method":"notifications/progress","params":{"progressToken":"review","progress":4,"message":"Round started: Round 1 / ATTACKING. Cancel with notifications/cancelled or tasks/cancel."}}
{"method":"notifications/progress","params":{"progressToken":"review","progress":5,"message":"Member answered: member0"}}
{"method":"notifications/progress","params":{"progressToken":"review","progress":9,"message":"Round finished: Round 1 / ATTACKING"}}
```

stdio and authenticated Streamable HTTP are supported. `--mcp-http ADDR` selects the
existing HTTP service. Without supplied bearer/OAuth settings, HTTP creates a 0600
random bearer-token file, displays it once on stderr and reuses it on restart.
Non-loopback binds require `--allow-remote` and an HTTPS public URL. WebSocket is
omitted because it is not an official transport and its proposal is dormant.

## Focused verification before the final integration merge

The MCP client suite passed **25 tests, 0 failed**, including full Nancy over
stdio and HTTP, progress, result shape/saving/chaining, every other front, native
ten-round Grill, free defaults/default three rounds, paid/context refusals without
dispatch, in-flight cancellation, task completion/cancel, literal-input isolation,
read-only paid-roster inspection, generated HTTP token startup/reuse, and unpriced
alias refusal with and without a supplied budget, before any generation probe.

The final pre-merge focused checks passed 14 MCP-related unit tests (including nonblocking FIFO refusal) and 25 MCP client tests. The repair checks also passed: 13 MCP-related unit tests, 6 CLI error tests,
37 on-ramp tests (including paid-scan cancellation with its existing deadline),
the exact scenario-list test, the example's exact CLI-list test, and all 6 native
context-limit tests. No assertions, deadlines or ignores were weakened. Context
assertions now verify numeric capacity and refusal details while preserving the
zero-work/zero-provider-call invariants. No real provider or paid calls were made.

## Gate and build measurements

The required command uses `CARGO_BUILD_JOBS=8`, default test parallelism and the
existing sccache configuration on dev2:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The final merged-source gate and cumulative `sccache --show-stats` snapshots are recorded above. The fresh-target dev3 build is the final full-build measurement; the development history below is not a cold-cache benchmark. The first successful full gate on the preceding integration baseline took **1027.35 s**, with **3m56s** workspace test compilation and 2688 raw passes, zero failures and 15 existing ignores. A warm workspace test compile in the first completed
diagnostic run took **1.26 s**; its first optimized release-fixture build took
**2m29s**. Earlier compile passes were interrupted at 137.52 s, 313.01 s and 648.32 s
for numeric refusals, implicit-ping policy and the strengthened Trace assertion.
A later compile pass was interrupted at 509.29 s after the alias-discovery probe
path was identified. These warm compile figures are not a cold-build benchmark.

That diagnostic run took **1301.30 s** and reported 2679 raw Cargo passes,
5 failures and 15 ignores across 374 summaries. Its findings were an obsolete
no-auth HTTP failure case (automatic token generation now starts a server), two
stale expectations for the new fixture/diagnostic behavior, the embedded backend
health-check policy, and a five-second paid-scan fixture timeout. The queued fixes
were then checked in the focused runs above; no timeout assertion was changed.
Cargo summaries include a nested WAL subprocess result, so raw totals are labelled.

After merging newer integration, one link attempt stopped with bus errors while the filesystem had only 1.3 GB free. Removing 255 superseded executable artifacts (100.35 GiB) from this worktree restored space; source and sccache were retained. This was a build failure before tests ran, not a test failure. During the replacement gate, debug symbols were stripped from completed worktree executables to contain disk use; executable code, test assertions, overflow checks, compiler settings and default parallelism were unchanged. The gate’s own compiler/linker processes were briefly paused for cleanup, then resumed. That compile took 19m39s including disk recovery. Cleanup overlapped initial test execution and caused one `agents_debugging` executable launch to fail with `Text file busy`; cleanup and that invalid gate were stopped. The final complete gate was then restarted from the linked executables with **no artifact processing alongside it**. Its timings below are separate from the 19m39s recovery compile.

The first completed merged-source diagnostic gate took **1112.12 s** and reported **2728 raw passes, 11 raw failures, 15 existing ignores in 379 summaries**. There were ten distinct failing tests: the old canonical PTY recovery assumption (its child failure summary is duplicated), seven unchanged 15-second Tune workflow deadlines, and two incoming help-text registry checks. The PTY fixture was updated for the restored menu, and the help text now describes the dynamic PRD choice in prose with comma-separated finding statuses. No assertion, deadline or ignore was weakened. The focused canonical recovery case then passed in **3.67 s**; all **13 Tune workflow tests** passed with unchanged deadlines in **31.23 s**, and all **45 help-coverage tests** passed in **9.38 s**. Store-reader tests passed in 104.62 s versus 54.65 s in the earlier green gate; host timing changed, but that alone does not prove the Tune timeout cause.

A later complete merged-source diagnostic took **1765.54 s** (including **5m54s** warm test compilation). It had one failing target: the new short-PRD PTY fixture chose an action before asynchronous report saving completed. All 13 Tune tests passed in that full default-parallel run, with unchanged deadlines (48.40 s suite time). The fixture now additionally requires a persisted saved-result path pointing to a nonempty report before choosing PRD, in both guided and expert forms; its workflow, resume assertions and deadline remain intact. That focused case passed in 17.88 s.

## Delivery and limits

README includes stdio registration commands for Claude Code/Codex CLI, an HTTP
example, and a plan-file → apply fixes → report_path review loop. CHANGELOG records
M4 under 0.8.0 (unreleased). Integration commit `d30852e071130f5146ecf025bb01ac2faba5b292` was merged. The merge retains native per-model context recovery details in MCP, initializes the new tournament output-limit field, and collapses one new plan-chain conditional for warnings-denied Clippy. The canonical PTY recovery fixture now asserts the intentionally restored result menu and returns to the prompt before asserting the recovered reply; its prior assertions and deadlines remain intact. Release integration/tagging stay with the orchestrator.
Task-handle persistence across server restart, automatic identity discovery for
unpriced `~` aliases, custom WebSocket transport and
changes to legacy threshold-based ask/start authorization are outside these five
direct-review fronts. Cargo cleanup and the final pushed head are recorded at handoff.

Formatting, warnings-denied Clippy and the complete default-parallel workspace gate passed on the source above: verified
