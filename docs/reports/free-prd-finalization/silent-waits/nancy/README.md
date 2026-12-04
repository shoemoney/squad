# Nancy reminders, repairs and effective deadlines

This addresses section 3, paths 5 and 6 of the source-derived free-chain budget
analysis. It does not change Nancy's default three rounds or recompute any work.
No live model request or key retrieval was made.

A native non-answer reminder now publishes the actor, the specific category of
failure and the request for concrete failure reasons before attempt 2 starts.
Router-owned schema repairs publish the rejecting check (for example, an unknown
repeated-reason reference). Revision retries retain the actual rejecting check
instead of losing it when the work timer resets. The widget returns the active
work ID and durable notice so the parent's common wait renderer can attach the
current attempt clock and limit. Fresh provider-limit notices do not erase the
prior reason; completion or stage exit hides it.

Nancy's lease has a 180-second member-turn generation cap. The old transport's
TournamentEntry class advertised 300/600 seconds from visible tokens while the
lease clipped it. The shared executor now clamps the initial Nancy authorization
to 180 seconds, advertises 3 minutes, and clamps timeout diagnostics to that same
cap. A completed-answer reminder also receives 180 seconds rather than expanding
to 300. Shorter existing authorized deadlines remain shorter.

The credit-capable transport policy is retained intentionally: actual model
cooldown can still add up to 180 seconds under the existing shared credit policy.
That is stated separately from the generation cap and displayed by the common
wait renderer. Changing to the plain DebateTurn transport class would silently
remove cooldown credit, so no transport-owner file was modified.

## Focused checks

Seven tests passed; the screen test contains six cases (three notice types at
80×24 and 120×36):

- `effective_nancy_limits_keep_member_cap_and_explicit_cooldown`
- `nancy_generation_copy_and_grants_share_the_180_second_cap`
- `nancy_schema_repairs_publish_the_rejecting_check_before_retry`
- `one_reminder_goes_through_real_router_and_retains_labelled_reply`
- `exhausted_revision_author_fails_over_and_preserves_completed_critiques`
- `rate_limit_wait_uses_tournament_deadline_credit_without_extra_attempts`
- `revision_failure_stays_visible_while_retry_timer_restarts`

The real-router checks prove one reminder only, the rejecting reason, unchanged
model-attempt counts, 180-second fresh/reminder grants, and existing cooldown
credit. The screen reducer sequence covers admitted native reminders, schema
repairs and revision retries after a provider-limit timer reset; reason, actor,
effective duration and cancellation remain visible, without a stale error state.
All Cargo commands use the shared dev4 lock, 16 jobs, nice priority 10 and the
isolated target. The parent owns combined formatting/clippy and shared-file
commits for `agents/mod.rs` and `router/executor.rs`.

## Scope boundaries

Nancy's default round count is unchanged (rank 2). Tournament retained judging
and replay policy are unchanged (rank 4). This Nancy work does not change
replacement policy for Patch, Tournament or Attack seats, nor add an in-flight
switch/skip action. The existing finalization recovery belongs to the parent's
prior/rank-1 work; the parent's report defines the rank-3 recovery scope. Cost
receipt and participant-barrier clocks are the parent's common-renderer work.
