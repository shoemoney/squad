# Independent review: billing release candidate repairs

## (1) Weakened or suspicious test changes

**None found.** I inspected every changed assertion, error-code check, snapshot, timeout, and skip directive in the 23 changed test `.rs` files. No assertion was removed, loosened (exact → contains, specific error → any error, `==` → `>=`), hidden behind a new timeout/retry, or `#[ignore]`d. Snapshot updates corrected stale frames that previously showed `Enter/Y: Run (recommended)` for quotes above the user limit; the new frames show `Enter: Back (recommended)` and explicit paid-approval prompts, which matches the money rules rather than weakening them.

The most materially changed tests are the PTY recovery tests (`crates/squad-cli/tests/pty.rs:843` and `:1268`), but they were *strengthened*: they now require that interrupted requests with unknown outcomes become `failed`/`runnable=0`, are not dispatched to a fresh provider automatically, and need a fresh user-approved request. The mock provider in `canonical_pty_audit.rs` no longer fabricates a recovery answer for hangups, forcing the failure path to be exercised.

## (2) Production behaviour changes touching money / retry / consent

| File:line | What changed | Verdict |
|-----------|--------------|---------|
| `crates/squad-core/src/router/blow_it_up.rs:74` and `:188` | Added `RULE_VISIBLE` (4096) / `COMPACT_RULE_VISIBLE` (2048) constants and a fallback in `prepare()`: if `price_admission()` returns `CONTEXT_TOO_LARGE`, re-price with the compact rule visible tokens so the contest still fits. | **Legitimate capacity fix.** Preserves admission and worst-case pricing; lowers the ceiling only when the standard envelope cannot fit. |
| `crates/squad-core/src/router/executor.rs:625` | After a 429 from a native send, if the work is not `BlowItUpRule` and `generation_zero_exhausted()` is true, `try_next()` may fail over to another model instead of terminal failure. | **Bounded retry refinement.** Only runs after the dedicated physical 429 budget is exhausted with sealed zero-charge refusals; does not apply to ruling work. A 429 is a known refusal, not an unknown outcome, so this does not violate the “no automatic resend of unknown requests” rule. |
| `crates/squad-core/src/router/executor.rs:690` | For `BlowItUpRule` with `budget == 1`, repair is suppressed so an invalid ruling response completes the slot and the contest can publish `Unruled`. | **Tightens ruling budget.** Prevents extra repair attempts beyond the one-attempt ruling budget. |
| `crates/squad-core/src/router/failover.rs:38` | Generic fallback now refuses to create extra seats for `BlowItUpRule` when not quota-driven. | **Tightens contest ruling sequence.** Keeps the “one primary repair, then one participant ruling” contract. |
| `crates/squad-core/src/router/questions/prepared.rs:117` | `load()` now reads `expires_at` from the row and clamps `review.expires_at` to `min(review.expires_at, deadline)`. | **Tightens consent expiry.** Uses the earlier of the two deadlines, reducing the window for stale approvals. |
| `crates/squad-tui/src/session.rs:715` and `:848` | Tracks `pending_question_decision` and removes the corresponding `Question` preflight from the snapshot once its confirm/cancel is acknowledged. | **Improves consent state cleanup.** Prevents a reviewed exact-room quote from staying visible after it has been decided. |
| `crates/squad-cli/src/mcp/backend.rs:381` and `:489` | Question status handling now recognises `paused` (quota pause) alongside `running`/`pending_confirmation`. | **Flow fix, not money weakening.** Allows cancellation while a question is quota-paused; does not bypass approval. |
| `crates/squad-cli/src/sessions.rs:456` and `:485` | New `format_failure()` maps permission/data-directory errors more accurately. | **No money/retry/consent impact.** Diagnostic-only change. |

No production change removes the worst-case ceiling comparison, allows Enter to approve above the limit, auto-resends an unknown-outcome request, charges for refused/unsent requests, or removes a labelled exit from a decision point.

## (3) Test files reviewed

23 changed test `.rs` files reviewed; all judged honest.

verified

