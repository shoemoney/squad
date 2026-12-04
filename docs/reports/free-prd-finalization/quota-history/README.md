# PRD allowance refusals preserve model eligibility

`failed_seats` previously inserted the current physical binding into its failed
model set for every terminal seat, including a provider's account-wide daily
free allowance refusal. The collector now reads the saved `ErrorPayload` and
uses the existing shared classifier, retaining earlier genuine failures without
adding the allowance-refused current binding. Ordinary 429s and invalid outputs
still count. A quota-only seat can therefore have an empty `failedModels` list;
the router-authored recovery-metadata validator accepts that list while still
rejecting duplicate IDs, empty seat sets and metadata posing as model output.

The guard is in `crates/squad-core/src/router/prd_seat_recovery.rs:100–106`.
The fallback is the same `squad_protocol::free_quota::reset` used by the pause
branch in `crates/squad-core/src/router/executor.rs:301`.

## Shared helper adopted

The earlier permitted reset-dependent fallback is now superseded. Both PRD
collectors call the public `free_quota::is_allowance_refusal`, including raw
refusals that contain no reset. [No-reset tests, dependency order and current
source comparison](no-reset/README.md) document the completed integration.

The helper's commit did not cherry-pick cleanly, so the authorized full merge
carries quota-core and its spend-admission base. Integrate **spend-admission →
quota-core → PRD recovery**. The old `upstream-comparison.json` is retained as
historical evidence for the earlier fallback; the current comparison is in
`no-reset/upstream-comparison.json`.

## Offline proof

- `historical_prd_checkpoint_does_not_blacklist_quota_only_bindings`: real Done
  allocation and two accepted loopback answers, followed by four explicit legacy
  terminal rows: quota-only, quota with prior genuine history, invalid output and
  ordinary 429. The actual checkpoint/barrier preserves accepted body/author
  identity and exposes the correct current-seat metadata.
- The test fails with the old unconditional insertion: expected `[]`, actual
  `["fixture/member0"]`. Restoring the shared-classifier guard passes. Both logs
  are retained alongside this report.
- `mixed_prd_quota_resumes_same_seat_while_real_failure_alone_replaces_and_bills_once`
  checks the active pause/resume path, one genuine replacement, exact sibling
  identity and idempotent accounting. Its one priced sibling is a synthetic
  loopback control; no paid provider request is made.
- `recovery_artifact_requires_current_seat_history_without_relaxing_model_outputs`
  passes with quota-only empty history and all existing metadata/output guards.

All five focused checks passed: the historical regression, active mixed stage,
protocol metadata test, existing 28-call PRD harness smoke, and six-phase retained
stage table. Core/protocol formatting and all-target clippy with warnings denied
passed. The active case produced exactly seven loopback POSTs and seven attempt
records: quota seat resumed on its original model; only the genuinely failing
seat changed to another free model; two completed siblings remained unchanged.
Replaying the synthetic 45-microdollar positive receipt twice left spend at 45,
reserved 0 and unknown 0. These synthetic values are not real account spending.

All provider traffic is loopback fake traffic. No key was retrieved and no
external request was made: 0 additional, retained live total 83/130 free requests,
$0 real spend. Full test results, formatting/clippy and the credential-prefix scan
are recorded in `summary.json` after final checks.
