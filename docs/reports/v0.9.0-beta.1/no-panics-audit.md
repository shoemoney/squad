# Non-screen panic hardening

Scope: squad-protocol, squad-store, squad-agents, squad-core, and non-screen squad-cli code. The audit started at `feac70b5`; integration `011a8eb0` and then `aa4b02e0` were merged before the workspace gates. Screen code and the wizard were left to their owners.

## Status

This is a hardening patch, **not a completed exhaustive no-panic certification**. The machine inventory contains 1,720 original library candidates: 511 cases with recorded invariants, 191 rewritten expressions, and 1,018 pending individual classifications. Rewritten expression counts are not independent vulnerability counts. Binary/example-only code, byte/string slicing and arithmetic require additional source-level classification beyond these four Clippy diagnostics. See [the inventory](no-panics-inventory.json) for original locations, expressions and the limits of the automated classification.

## Implemented

- Reject invalid or exhausted event/history positions before writes, cache the last admitted commit cursor, reject malformed stored work, state and setup contracts, and report inconsistent Tune candidate/score/rotation data.
- Replace poisoned-lock panics in room, router, worker, rate-limit, resolution and MCP state with lock recovery. A paused room runtime returns an unavailable error.
- Return router thread/runtime creation failures as typed store errors. Reject overflowing saved deadlines with an explicit recovery message, and turn unrepresentable provider Retry-After wakeups into typed deadline failures.
- Use checked daily ledger adjustments, including reservation releases, startup probe settlement and clearing. Reject negative stored usage costs; saturate aggregate counters and call-count bounds. Reject configuration money outside the micro-dollar representation.
- Validate Rank dimensions, endpoints and complete win totals before fitting; check report dimensions before rendering. Preserve existing `design`/`fit`/`aggregate` callers through compatibility helpers while runtime admission/tallying uses `try_design`/`try_fit`/`try_aggregate`.
- Reject malformed mutable JSON provenance containers, missing frozen prompts/models, and malformed Decide/Forge replay references. The known Tune failover jobs-array check was already present at the starting revision; the replacement metadata object now has a shape check too.
- Validate numbered human answers at UTF-8 boundaries, apply choice batches atomically, and check saved note counts.
- Fall back to withholding an entire passage when an oversized configured identity pattern exceeds regex limits. Preserve UTF-8 boundaries when restoring quotes. Handle non-Unicode OS arguments without calling the panicking `env::args` iterator.

## Remaining source audit

The pending work includes a complete arithmetic/cast and UTF-8 slicing inventory, remaining map/index/expect preconditions, and clock extremes. The deadline helper and executor wait-credit extension now check persisted timestamp/duration boundaries and return typed errors. Remaining timestamp paths still need individual review. Test success must not be interpreted as covering unreviewed extremes.

## Guards

Non-test crate roots deny `clippy::unwrap_used` and `clippy::panic` in the five owned crates and the CLI binary. Existing safe unwraps have function-scoped explanations. The wizard module and vendored font renderer are exempt because they are screen code outside this audit. No TUI lint policy was changed.

Accounting, history, round-score, human-answer and provider SSE modules additionally deny `clippy::expect_used` and `clippy::indexing_slicing`. These latter two lints are not denied throughout every owned crate; remaining exceptions need individual audit before broadening them.

## Validation

- 302 protocol integration tests passed, exercising 300 schema-bearing provider/contest structs with empty/truncated JSON, wrong types, invalid UTF-8 and oversized Unicode fields, plus JSON extraction properties and corrupted object containers.
- Targeted core replay tests passed for malformed Rank designs/tallies, missing Tune rotations/scores, oversized identity redaction and Unicode quote restoration.
- Targeted store tests passed for corrupted mode/Tune rows and invalid sequence/history positions.
- Additional unit tests cover ledger overflow/underflow, zero and adjacent micro-dollar admission boundaries, hostile configuration, SSE invalid UTF-8 at every chunk boundary, oversized events and call-count overflow.
- The workspace Clippy preparation check passed. The required full gate is recorded separately after completion; an initial attempt stopped on formatting in earlier lock changes, which was corrected.

## Findings for screen owners

The initial non-test library lint inventory observed 459 TUI candidates: 72 unwraps, 94 expects, 3 explicit panic diagnostics and 290 indexing diagnostics. These are candidates, not a claim that every site is reachable. Highest counts were `session.rs` (79), `widgets/preflight.rs` (30), `now_what.rs` (28), `widgets/transcript.rs` (25), `ui_fx.rs` (21), `help/bindings.rs` (20), `theme/data.rs` (18) and `app.rs` (13).

The wizard had `debate_judge(&picker).expect("valid picker")` around its original line 1075 and the scan-session expectation around line 1105. CLI screen lifecycle code also retains startup/session assumptions. These files and drawing paths were not edited. Integration's screen changes were brought in only through the required merge.
