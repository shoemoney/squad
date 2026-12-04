# Five terminal admission rows, before the core interface

Read rows 1, 2, 3, 5, 6 and the comparison-copy section of `paid-start-inventory.md` at `6fa11b5e4`. No sixth threshold comparison is added. The existing local helper is left in place pending the promised core admission signature on `fix/v1.0.0-one-admission`; all five rows must ultimately consume that shared Run / NeedsApproval(quote) / Refuse result.

| Inventory row | Nonzero, drawn above-threshold proof | Current result |
| --- | --- | --- |
| 1 | `guided_repaired_three_dollar_plan_never_enters_above_two_dollar_threshold`: $3 expected, $4 reserve, $150 remaining, threshold $2; matching real guided acknowledgement, exact plan identity, Enter versus explicit Y | Already green after the words merge |
| 2 | `admission_row2_changed_saved_stage_above_threshold_requires_labelled_approval`: changed saved PRD stage $4.68/$10.38/$150, threshold $2 | Green; exact plan cancels |
| 3 | `admission_row3_native_review_above_threshold_owns_both_focus_positions`: $3/$4/$150, threshold $2, composer and transcript focus | Green; exact plan cancels |
| 5 | `admission_row5_selected_keep_models_above_threshold_cannot_approve_on_enter`: paid tournament $4.68/$10.38/$150, threshold $2, move from Back onto Keep chosen models | Already green; Enter still cancels |
| 6 | `admission_row6_recovery_submit_quote_above_threshold_does_not_approve_on_enter`: selected recovery Submit with stageQuoteApprovals, displayed $0.50 quote/$1 upper bound/$150 remaining, threshold $0.01 | RED at both 80x24 and 120x36: Enter emits FollowupApprove |

All five cases draw before their approval key, at 80x24 and 120x36. The four already-repaired cases are not falsely described as red on this merged tree. Row 6 accumulates failures after exercising both dimensions; it is not ignored or relaxed. Its red evidence is `/tmp/admission-policy-pending.log`. It remains intentionally red until the core interface can be wired, so this branch is not yet verified for admission.

## Independent draw barrier

`recovery_quote_first_enter_cannot_cross_an_undrawn_receipt` was red: the first Enter after a quoted recovery arrived could submit without drawing that receipt. It now passes at both dimensions. Quoted recovery is classified as an approval surface, and its drawn identity includes the quote authority and the selected choice. The common draw-stamped gate is applied without reading any price. Ordinary nonquoted recovery retains its previous surface identity.

`numbered_recovery_approval_shortcuts_require_the_receipt_draw` was red for numbered keys and is now green. The shared gate covers plain approval shortcuts, including numbered recovery rows, rather than assuming every Submit row is labelled y. Escape and function-key help remain usable. No comparison or receipt-price parsing is introduced by either barrier fix. The previously added native/follow-up/whole-chain/quota barriers remain in place.

## Core wiring requirement

Current `stageQuoteApprovals` values contain only `quoteRequestId`, `fingerprint` and optional human-readable `disclosure`. There is no authoritative typed expected/reserved/remaining estimate there. The core interface must return or resolve the typed quote using that receipt identity; the frontend must not infer a dollar value from labels/disclosure, treat missing amounts as zero, or implement a sixth comparison. Exact wiring will follow the coordinator-supplied signature. No speculative core API or numeric policy shim is committed.

Current checks: five-site matrix is four green / one red; separate recovery/numbered draw barriers are green. Focused green targets: guided_confirmation_limit 10, guided_menus 41, help_truth_guard 20, input 19, paid_dispatch 12, protected quota_completed_preflight 2, plus the recovery draw-barrier case. The previous disk-limited copy-check targets now pass: dead_end 28, picker_current_status 8, polish_d 8, quota_readthrough 12. All 20 guards remain with no new exceptions. Stage-row meaning and 80-column wrapping assigned to the words owner are untouched.

Awaiting the core signature and the next coordinator-pinned words head. No claim that b7e2988c4 is ready for main is made; it remains a merged ancestor as directed. No providers or credentials/.env files used.

unverified


## Admission API hold and recovery frame completion

Merged `fix/v1.0.0-one-admission` at `7f43930d4` (merge `058bc28`), including the expected spend branch. Read the module documentation and all 12 unit tests; the 12 passed before provisional wiring. The coordinator then explicitly withdrew that signature pending unforgeable approvals/permits, a typed contract and a debited caller handle. All provisional calls and transport changes were removed before committing or pushing them. There is no `decide_admission` call in `squad-tui`, no new comparison, and no inference of a recorded paid choice from a positive current quote. The existing words comparison is unchanged pending the revised API.

Recovery draw-boundary coverage now includes three independent App-loop proofs at 80x24 and 120x36: first Enter before any receipt draw; numbered/lettered repair shortcuts before the receipt draw (1, 2, y); and a changed exact authority after an earlier receipt was drawn (Enter and y). The shortcut and changed-authority tests were run against the pre-fix dispatch and failed for every key at both dimensions, then rerun with the shared barrier. The shared helper test independently rejects numbered approvals before drawing. Escape still leaves without queuing work. Evidence: `/tmp/recovery-shortcuts-draw-red.log`, `/tmp/changed-recovery-draw-red.log`, `/tmp/numbered-receipt-draw-red.log`; final check results follow.

The four already-green admission sites retain nonzero costs, both dimensions, a complete draw before Enter and exact plan identity. Recovery Submit row 6 remains intentionally red and unignored while the revised API is awaited. Its old authority carrier has no typed bound; display prose must not be parsed as financial authority.

The spend merge makes a year-2100 reset implausible relative to a current receipt. Three old UI fixture calls (help-truth guard, quota readthrough, quote visibility) still used that date as an ordinary active quota. Replaced only their active-reset argument with now plus one hour, within the shared 25-hour bound. Assertions, deadlines and all 20 help guards are intact, with no new exceptions; the separate year-2100 refusal assertion in `free_quota.rs` remains unchanged. The protected `quota_completed_preflight.rs` remains unedited.

Project generators: `python3 scripts/e2e/tui_inventory.py --write`, `python3 scripts/e2e/inventory.py`, and `python3 docs/help/audit.py`. They regenerate source fingerprints and source line references after the spend merge and dispatch changes. No new palette entries: 182 remains words' 179 + ChainRecovery, DebateMembers and ReplyKey. No golden snapshot is accepted for this change; visible product text is unchanged.

The exploratory core library run exposed the imported accounting fixture `prd_stage_cost_includes_conservative_settlements`: its synthetic attempts table lacks `estimated_cost_usd`. The run was 183 passed / 1 failed and included an experimental transport test since removed under the API hold; it is not presented as final candidate validation. No core production or test changes remain beyond the merged upstream branch.


C5 merge seam: extended both existing `c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes_*` tests to exercise normalized receipts and legacy saved receipts lacking `quota_received_ms`. Both were red for legacy receipts: p queued paid continuation for a finished contest. `free_quota::resumable` now calls the same shared `reset_at(error, event.commit.accepted_at)` parser as the visible pause. No interrupt or paid renderer/confirmation dispatch body changes. The original C5 assertions and both dimensions remain. Red evidence: `/tmp/quota-legacy-terminal-red.log`; green evidence: `/tmp/quota-legacy-terminal-green.log` (quota_readthrough 12, protected quota_completed_preflight 2, help_truth_guard 20).


## Final held-interface validation

Implementation groups pushed: `35f0b8d21` (recovery receipt draw barrier and five-site tests) and `a7ad9c877` (legacy C5 receipt-time reconciliation). All 20 help-truth guards, all 12 paid_dispatch cases, all 19 input cases, 41 guided-menu cases, 10 whole-chain confirmation cases, 14 quota visibility cases and both unchanged protected quota regressions pass. Context recovery is 31 pass / 1 deliberately red; that red test is `admission_row6_recovery_submit_quote_above_threshold_does_not_approve_on_enter` at both required sizes, not skipped or ignored in the full run. The separate barrier-focused context run passed all 31 other cases.

Full `cargo test -p squad-tui --no-fail-fast` completed 188 targets: 1,612 passed / 2 failed / 13 ignored. Neither documented workflow timeout occurred. Besides the intentionally red admission row, `selected_retry_still_requires_provider_start_admission` failed because the spend merge now correctly refuses the fixture's free-to-paid class change before its spending guard. Changed only that fixture's initial catalog price from free to the same paid price used at provider start. The work is now paid throughout; all original DAILY_MAX_REACHED and zero-provider-attempt assertions remain. The complete `ordinary_failure_choices` target then passed all 13 tests, including both required sizes and the real 401/key/500/retry/Esc app-loop journeys. There is now only the intentional row-6 policy failure outstanding in terminal tests; the full-run and rerun results are stated separately rather than presented as a wholly green run.

Final `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass. Generator checks pass: TUI 823 rows / 49 pre-existing gaps, help audit 780 sites / 722 approved contracts. No added help exceptions, changed deadlines, accepted golden snapshots or palette entries. Protected `quota_completed_preflight.rs` remains byte-identical to words. The old unforgeable-interface transport experiment is absent; no `decide_admission` calls or new local comparison exist in TUI production code.

Await the revised admission signature before wiring the five policy rows. No real provider, key/.env, server or setting changes. The task's internal build folder is removed after the completed checks.

unverified
