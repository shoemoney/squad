# Bounded PRD finalization recovery

The new policy treats finalization as an addition pass over an already validated
PRD. It permits one diagnostic repair on the original judge and one alternate
physical binding with its own diagnostic repair, then saves the incomplete PRD
and stops automatic replacement. Free finalization stays in the free price class.
Account-wide daily-quota pauses retain the same queued binding and prior failed
binding history, so resetting the quota does not permit a third automatic judge.

An explicit retry finds only an uncleared, current-epoch failed Finalizing
checkpoint with the exact same authorized source. It retains the document,
definition of done, additions, original word allowance, permanent keys, versions,
provenance, review decisions and logs. Admission and the read-only stage quote
include Finalize only (plus a future human Apply allowance if that mode is
configured). No completed member, merge, review or must-have request repeats.
An explicitly selected paid judge is priced by the existing quote authority;
no invented price or new approval mechanism is used. Successful finalization
retires its prior failed checkpoints and emits a recovery notice so old result
menus do not claim those checkpoints still require finalization.

The terminal result menu gives three labelled choices:

1. Retry finalization with a stronger free model — $0. It chooses an untried free
   binding with the largest advertised context. This is the recommendation while
   the selected judge is free and a fresh free binding remains.
2. Review a paid finalization quote. First choose the paid judge explicitly;
   returning to this row then obtains the exact retained-stage quote. The
   selection itself sends no finalization request.
3. Keep the saved partial PRD and stop. q/Esc is the way out. This becomes the
   recommendation if no untried free binding remains or a paid judge is selected.

All choices and the recommendation are visible at 80×24 and 120×36. If the free
bindings are exhausted, free retry is disabled with a reason and directs the user
to return to the room and choose a different free model. Enter cannot turn the
free default into paid work. The existing paid quote confirmation still offers
Back; quotes above the selected approval threshold do not start on Enter.

## Existing paid readiness consent

The paid row reuses the judge picker. The unchanged CLI owner code in
`crates/squad-cli/src/wizard.rs` constructs `paid_plan.consent(...)` and displays
its scan estimate before scanning (the consent loop near lines 994–1084).
A free room starts with `include_paid=false`; Enter keeps the scan free, and the
explicit paid-approval key selects the priced paid scan. Model checks start only
after the chosen scan plan is fixed near line 1095. This existing consent covers
billable readiness checks independently from the subsequent exact finalization
quote. This task did not modify CLI, app.rs, help, session, preflight or transport
files, and no forbidden owner hook is needed for this recovery flow.

## Verification

The logs next to this report contain the focused offline checks. The main router
regression proves the four-request bound, exclusion of a paid replacement from a
free stage, a read-only paid one-stage quote, a zero-cost free one-stage quote,
exact retained document/additions, a single finalization request on retry, no
upstream work, reconciled accounting and retirement after success. The separate
quota regression proves paused work stays blocked until reset and cannot acquire
a third judge afterward.

No live model request was made by this implementation/test work. The parent
rehearsal is a separately pinned binary and keeps its own request accounting.

All 11 distinct focused tests passed:

| Log | Passed checks |
| --- | --- |
| `core-retained.log` | `finalization_stops_after_two_free_bindings_and_retries_only_retained_checkpoint`, existing retained free-judge guard, real retained-input validator check (3) |
| `tui-final.log` | `stopped_finalization_menu_defaults_to_free_quote_and_keeps_a_saved_way_out`, `stopped_finalization_paid_choice_requires_model_selection_then_exact_quote`, `stopped_finalization_exhausted_free_bindings_recommends_saved_partial_not_paid`, `stopped_finalization_recovered_checkpoint_is_not_offered_again` (4) |
| `quota.log` | `prd_finalization_quota_wait_preserves_consumed_binding_budget_after_reset` (1) |
| `human-stage.log` | `completed_finalization_is_not_reoffered_when_later_human_note_application_fails` (1) |
| `shared-failover.log` | Existing every-isolated-kind/failure-class replacement coverage (1 parameterized test) |
| `shared-quota.log` | Existing every-isolated-kind quota pause/resume coverage (1 parameterized test) |

Formatting and core/TUI all-target clippy with warnings denied passed under the
shared one-build lock, 16 jobs and nice priority 10, using the isolated target.
Artifact credential-prefix scan: zero matches. `summary.json` records the counts.
