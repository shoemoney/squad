# Rank 3: retained PRD seat recovery

The analyst's rule now extends beyond Finalizing to the PRD seats that actually
replace models: Done, Freeze, Tree, Merge, Revision and human-note Application.
After the original binding and one alternate have failed, automatic replacement
stops. This conservative two-binding cap does not require identical error text;
invalid output still permits at most one diagnostic repair per binding. Quota
waits retain binding history and do not authorize paid work.

The checkpoint keeps each failed seat's rendered system/user prompt, data, word
and visible-token allowance, failed models, and accepted sibling body/author and
artifact identity. A checked continuation resumes the failed phase, injects
accepted siblings at its barrier, and dispatches only failed seats. A new model's
context/pricing metadata changes; the retained instructions and inputs do not.
Earlier stages are copied from durable records instead of calling models again.
The authoritative quote covers the retained failed seats plus downstream work;
paid selection still requires an exact quote and explicit approval.

The menu has three labelled paths: retry the retained step with another free
model; explicitly select and review a paid step quote; keep saved work and stop.
One is recommended. Current-seat recovery metadata determines whether a free
model remains; failures in a different earlier phase cannot falsely exhaust it. Enter remains free in a free configuration and recommends
stopping after a paid picker change; it never starts paid work by itself. Escape
keeps the checkpoint. Before document assembly, the stop option plainly says no
PRD document exists and preserves inputs/replies. After assembly, the partial PRD
states which phase remains unfinished. Successful retained retries retire the
older recovery menu. Existing public finalization method names are retained for
compatibility with the allowed quote/picker flow; no forbidden-owner hook is needed.

Review and must-have fanouts retain optional-member skip behavior; those seats
never used automatic binding replacement. Nancy revision replacement and other
stages are outside this PRD orchestration change.

## Checks

All 40 PRD workflow integration tests passed. The final-source retained filter
passed six tests after the request-size and picked-price-class review fixes.
The offered-roster 4→3 subcase also passed while retaining the original four
participants and all three accepted siblings. The typed metadata validator test
and seven-phase quota-history regression also
passed. Four-crate all-target clippy with warnings denied and formatting check
also passed. The shared isolated-seat/failure-class regression passed in 92.08 s.
Logs alongside this report retain exact names and results.

- `every_retained_prd_stage_retries_failed_seats_with_exact_inputs_and_keeps_siblings`
  exercises stage failures and exact one-seat continuation through the real router.
- `retained_prd_step_menu_keeps_pre_document_inputs_and_free_quote_default`
  checks pre-document and partial-document menus at 80×24 and 120×36, free quotes
  and Escape without losing retained work.
- `retained_prd_step_paid_choice_is_explicit_and_recovered_menu_retires`
  checks that opening the paid picker sends no request, a changed paid judge
  changes Enter's default to stop, explicit paid selection requests a quote, and
  a successful recovery retires the old menu.
- `retained_prd_free_choices_use_current_seat_history_instead_of_other_phases`
  checks multiple failed seats with different eligible models and actual exhaustion.
- `unusable_retained_grouping_keeps_both_checkpoints_and_current_recovery_visible`
  prevents schema-valid but unusable grouping from retiring a recoverable checkpoint.
- `optional_prd_review_and_must_have_failures_keep_existing_skip_policy` keeps
  optional fanout behavior separate from the automatic replacement circuit breaker.
- `recovery_artifact_requires_current_seat_history_without_relaxing_model_outputs`
  validates router metadata without changing model-output acceptance rules.
- `prd_seat_quota_wait_preserves_consumed_binding_budget_after_reset` covers all
  seven automatically replaceable PRD phases.
- `every_isolated_single_seat_preserves_material_and_replaces_each_failure_class`
  checks shared replacement isolation and PRD price-class behavior.
- Four stopped-finalization menu regressions retain free defaults, explicit paid
  quoting, exhausted-free stopping and checkpoint retirement.

Implementation: `772e38570`; final test checkpoints: `9d8bb24d2`, `e627f6586`.
No forbidden-owner hook was needed.

No external model request or key retrieval was used for this extension. The
retained live Journey A remains 83 free wire completion requests, $0; it exercised
the earlier diagnostics head, not this extension. The original c1 rejection cause
remains unproven because those bodies were deleted. See the main report for the
successful retained reply and unchanged validator/prompt comparison.
