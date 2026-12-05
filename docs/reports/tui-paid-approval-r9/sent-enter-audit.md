# Sent-Enter replacement audit — final correction review

Read-only audit of the complete `origin/release-1.0.0..HEAD` test diff and the pending corrections on head `5d2a454c4d7c4eebb8516b9cd7d6c7bd7fa31c40`. The final assessment below includes the current uncommitted `recovery.rs`, `guided_chain_forecast.rs`, `now_what_workflows.rs` and `review_chain_recovery.rs` changes. It is source review, not execution. No Cargo, provider calls or repository edits were performed.

The original committed comparison had seven existing sent-Enter replacement hunks, plus a structural rewrite of the old preflight loop. Three questioned paths have now been corrected. Six hunks retain a different explicit key in cases that actually need it; none requires an Enter workaround for navigation or ordinary permitted inside-limit approval.

| File and test/helper; original net hunk | Remaining sent-key difference and its required finding |
|---|---|
| `crates/squad-cli/tests/stage_admission.rs` — `every_stage_second_review_is_forward_only_with_correlated_prior_approval`, old 424/new 529 | Original Esc/Enter conditional expands to an undrawn `y` negative, actual quote draw, and Enter/Esc/explicit `y` cases. PF-03/S4: likely $4.68 exceeds the unchanged asserted $2 allowance, so Enter must cancel. R2 report §3 requires the quote to be drawn. Exact contest/plan checks remain; Enter and Esc cancellation coverage is retained, not replaced. **Justified.** |
| Same file — `guided_paid_tournament_review_already_approves_its_exact_plan_once`, old 510/new 634 | Old Enter expands to undrawn `t` rejection plus drawn Enter/Esc/`t` cases. Likely $4.68 exceeds asserted $2 allowance. S4 requires explicit 3/t for approval; Enter/Esc cancel the same exact plan. R2 §3 requires real drawing and once-only consumption. **Justified.** |
| `crates/squad-cli/tests/support/guided_pty.rs` — `resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop`, old 910/new 910 | Optional saved paid quote sends `y` instead of carriage-return. The test first requires drawn recommended Back and Enter Back for the unfunded quote, then asserts zero PRD work after the refusal. PF-03/funding rule requires explicit approval here; Enter cannot approve an unfunded reservation. Later Enter into model repair remains. **Justified.** The protected repair merge now carries the current `[Y] Run`/`Y Run` labels; no key workaround was made for navigation. |
| `crates/squad-tui/tests/context_recovery.rs` — `fitting_budget_alternative_never_claims_all_funds_are_exhausted`, old 909/new 915 | Enter becomes printed `'1'` for a direct `$blow_it_up` Submit. This option has no entry-token repair, no attached authority and no actually received matching quote; “maximum $2.67” in its label cannot authorize it. It does not navigate through the mandatory guided tournament-review path. Review7 row9 recovery requires a fresh printed key and safe Back for unknown/above-limit direct spending. **Justified.** |
| `crates/squad-tui/tests/guided_chain_forecast.rs` — `first_paid_tournament_confirmation_shows_current_numeric_likely_and_max_after_roster_repair`, old 209/new 227 | **Corrected:** now sends Enter for unrepaired likely $0.50 within the fixture's $3 allowance, and `t` only for repaired likely $5 above $3. Actual drawing and numeric assertions remain. S4 requires `t` only above allowance; ordinary inside-limit Enter coverage is restored. **Justified conditional explicit key; no workaround.** |
| `crates/squad-tui/tests/now_what_workflows.rs` — `accept_menu_request`, old 264/new 270 | **Corrected:** after actual draw, uses `PreflightView::enter_runs(app.confirmation_limit_usd)` on the actual returned plan: Enter when permitted; `y` otherwise. A changed-bound review does not itself imply above-limit. This now preserves ordinary inside-limit Enter and explicitly approves only when the existing policy requires it. Exact returned contest/plan identity checks remain. R2 §3 requires draw; PF-03 requires explicit key only outside allowance/funding. **Justified conditional explicit key; no workaround.** |

## Restored recovery navigation

`crates/squad-tui/tests/review_chain_recovery.rs::recover` originally changed Enter to `'1'` (old 103/new 103). **That unjustified workaround is removed:** it again presses fresh plain Enter. Both original consumers remain: `saved_recovery_uses_shared_readiness_and_tracks_patch_reply` and `cancelled_readiness_clears_durable_followup_and_restores_result_choices`.

The pending source change distinguishes navigation by actual request/source semantics. A same-class saved recipe queues `FollowupStart`, not `FollowupApprove`, through normal readiness/admission. All participants/leader must resolve to current models; paid-room `prd_free_roster` switches are excluded, and PRD's current judge participates in class resolution. In an actual blocked saved repair (`blocked_action` present), navigation may also carry an attached option quote: Enter explicitly suppresses that authority, while the printed option key retains `FollowupApprove`. Shared dispatch carries this Enter distinction through its synthetic key. An authority-bearing direct quote outside blocked repair still requires exact received-authority matching and the unchanged within-limit/funding guard. Raw entry repair requires a successfully parsed tournament with explicit entry tokens; these force Core review in guided and expert modes. Human labels and forecast text never authorize either path.

Added `review_chain_recovery` cases exercise free/paid saved navigation for Patch/PRD at 80x24 and 120x36, first requiring recommended Submit, then rejecting modified/Repeat/Release Enter without state/frame changes. Fresh plain Enter reaches readiness with the exact `FollowupStart`; readiness continuation retains that exact source and never creates `FollowupApprove`. Separate paid-room/free-roster cases require recommended Back. Added attached-repair cases prove Enter remains unapproved navigation even when Core supplied option authority. Existing direct attached-authority unknown/above/missing/mismatched controls remain in `recovery_paid_intent`.

## Final production boundary review (not a test workaround)

Reviewed the blocked-repair Enter flag through shared and direct dispatch. Shared dispatch preserves actual Enter instead of converting it to a printed approval key; direct dispatch then suppresses attached authority for navigation. A printed key still creates the exact `FollowupApprove`; an actual navigation Enter creates the exact `FollowupStart`. No concrete paid approval bypass was found in that change.

The previously reported actual expert-mode raw-entry gap is corrected: entry-token tournament repairs are navigation regardless of guided mode, because Core requires a preflight for any explicit entry allowance. Paid-room free survivor subsets are excluded by the raw entrants/judge class comparison. The `context_recovery` direct `$blow_it_up` fixture is different: it has no entry tokens, no models proving class, no SavedFollowup source, and no matching frozen quote. Its printed `'1'` remains justified; no label or bare price makes its Enter safe.

A conservative raw-class edge was reported to main: a missing entrant/judge model is currently folded into `entrants_free=false`/`judge_free=false`, which can equal `app.free_room=false`. Saved navigation rejects missing participant models explicitly. Requiring actual raw participant/required-judge resolution too would avoid treating a roster/model feed gap as a proven paid class. This only queues an unapproved review and is not a financial authorization bypass.

No other nonentry raw Submit producer was found in Core: budget/context/PRD repair producers serialize `SavedFollowup`; ordinary Retry has no draft and separate dispatch. These source distinctions are not reasons to change navigation tests from Enter to letters.

## Structural rewrite rather than a key substitution

`crates/squad-tui/tests/preflight.rs` replaces `paid_confirmation_defaults_to_cancel_and_requires_literal_y` with `confirmation_policy_inside_above_and_without_limit_at_both_sizes` (old 297/new 302). PF-03 explicitly rejects the old universal Enter-cancels premise. Actual Enter/Esc/n/y dispatch is retained and expanded by `enter_confirmation_contract_inside_above_and_without_limit` in the same target, at both sizes with actual draw and exact plan identity. It is not an Enter-to-letter workaround.

## Completeness and result

Scanned every removed Enter/enter/carriage-return occurrence in the complete test diff and inspected every actual sent-key hunk. Other matches are footer/text assertions, snapshots, or the structural preflight rewrite. Newly added tests have no original Enter to replace. No sent-Enter replacement was found in Core tests or setup consent tests.

The three previously flagged paths are restored: review-chain navigation Enter, unrepaired guided inside-limit Enter, and generic workflow inside-limit Enter. Remaining explicit keys correspond to actual unknown direct Submit, above/no allowance, or unfunded financial decisions. No remaining unjustified sent-Enter workaround was found in the reviewed final test changes.

Verified by complete diff deletion scan and surrounding source/fixture inspection; execution remains root-owned.

## Final net-diff verification

At frozen test head `5ec90dad1df12d3b5190954f1473ba55f6861c3a`, base `origin/release-1.0.0` was `0dd4b95f5daa056b899ea27b00b6c35d39b1383c`. A second complete raw Git diff scan found seven deleted sent-Enter candidate lines: the six justified conditional/explicit hunks listed above and the structural preflight rewrite. `review_chain_recovery::recover` no longer deletes Enter in the net diff. Source inspection, not an extra runtime test.
## Review-ten follow-up

The one additional sent-key change is in `review_chain_recovery::recover`. Patch uses its printed `1` because Core's ordinary reply path has no priced preflight or confirmation limit (review ten, row 1). PRD still sends Enter. Both protected CLI acceptance journeys retain their Enter inputs.

verified
