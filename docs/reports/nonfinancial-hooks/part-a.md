# Part A: reservation-repair reconciliation

Merged `920c14846` (includes accepted words `b7a87a690`) into `fix/v1.0.0-tui-blind-c-r2`, preserving both histories. No admission API wiring or ceiling comparison changes. Part B remains paused pending the final billing protocol commit.

## Completed hooks

- Plain/shared recovery: the same stored recommendation index survives cursor movement. The new unprinted-key test also exposed ordinary-overlay rebuild drift: `ordinary::ensure` now records its recommendation after the existing `submit_enter_allowed` predicate, so repeated presentation cannot switch Leave back to unquoted Retry. This reuses existing policy; no new financial comparison.
- Participant Escape: retained `App::escape_action` Stop for awaited picks after upper overlays close; `awaited_pick_escape_stops_once_after_upper_help_closes` checks both sizes.
- Whole-chain changing: retained Esc/q cancellation and late-ack abandonment; `pending_chain_model_change_escape_and_q_cancel_even_after_late_ack` covers both sizes.
- Preflight focus: retained price review priority over transcript and completion activation; all 12 `paid_dispatch` tests draw complete quotes first and preserve plan identity and above-limit cancellation.
- Completion footer: retained crate-visible read-only `enter_accepts_completion`; six prefix/exact/Tab frames and acceptance checks at both sizes.
- Tab help: retained actual-folding predicate and active `chain_help_does_not_claim_expansion_without_new_visible_actions`, both sizes. No new Help exception.
- Quote acknowledgement: `App::acknowledge` calls added `Menu::recompute_recommendation` after computing its selected row. The method records the enabled computed default and removes legacy duplicate marks; navigation never calls it. `quote_acknowledgement_recomputes_one_stable_recommendation` failed before the fix (above-limit Back still recommended Run) and passes afterward, both sizes. The authoritative words base has no such method, so it is added here.
- Ordinary recovery: `recovery::key` consumes the unprinted transcript `t` instead of dismissing the overlay and falling through. `ordinary_overlay_ignores_unprinted_transcript_retry_key` failed with the overlay disappearing, then exposed the rebuild drift, and now preserves the entire decision and no pending request at both sizes.

## Safety and reconciliation

Spending still needs the fresh plain printed key, or plain Enter on the selected eligible row within the existing limit. Modified Enter consumption in `App::handle`, complete-price disclosure, queued-input barrier, and mandatory-review repair recommendation are retained. No conflicting safety rule was discarded. Real failure-loop tests retain Enter/Leave and Esc/keep-work checks and now exercise successful unquoted retry with the printed `r`; repaired 401 returns to the same work before that explicit retry. The new plain recovery recommendation must remain stable after reconstruction.

Merge-only test updates preserve controls and numeric checks while adopting the incoming human-money formatter (cents rather than six decimals), session-limit header, and printed Y/t/T keys. The quota modified-Enter fixture now uses a plausible one-hour reset rather than a year-2100 reset rejected by the incoming reset-horizon guard. The shared navigation test checks the actual forecast-bearing choice row, alongside the new pinned recommendation summary. No deadlines or financial assertions are removed. The Help footer guard expects the renderer's current `Enter Use selected` phrase, and the acknowledgement hint uses that same visible control; no guard exception.

App functions newly edited this round: `App::acknowledge` only. Previously owned hook functions retained through merge: `App::add_recovery_help`, `App::escape_action`, visibility of `App::enter_accepts_completion`, and dispatch priority in `App::handle`. No new edits to `App::interrupt`, Session::reduce, or budget view.

Other locally edited production functions: `Menu::recompute_recommendation` (new), `recovery::key`, `ordinary::ensure`. Merge retains durable Core limit approval and settled-ledger accounting, and removes an unused formatter import after resolving that seam. Generated inventories and conflicted snapshots are regenerated with project tools, not hand-merged.

## Checks

Red evidence: `/tmp/part-a-red.log`, `/tmp/part-a-quote-red.log`.
Focused green: `/tmp/part-a-hooks-green2.log`: help guards 21, nonfinancial hooks 3, ordinary failures 14, paid dispatch 12, paid key intent 28, recovery navigation 4, owned audit 6: 88 passed. Additional quote recommendation test passes in the full quoted-followup target; the paused ceiling regression remains red.

Full suite, static checks, final counts and snapshot review follow below.
