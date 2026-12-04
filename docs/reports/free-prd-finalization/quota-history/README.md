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

## Shared-helper integration

The requested reset-independent helper, `free_quota::is_allowance_refusal`, was
not present on the fetched core-owner tip when implementation began. The
explicitly permitted fallback uses the existing classifier; it requires reset
metadata, so no-reset refusal eligibility remains pending the shared helper.
No second allowance-classification rule was written.

Once `origin/fix/v1.0.0-quota-resume-core` carries that helper, replace the current
`if ... and_then(free_quota::reset).is_none()` condition with this one logical line:

```rust
if !record.error.as_ref().is_some_and(squad_protocol::free_quota::is_allowance_refusal) {
```

The fetched core-owner revision `ac420c17456088b825415357c992caac86cde6b4` now has the matching exclusion.
Both current definitions agree: decode the saved typed error, exclude the current
binding when `free_quota::reset` recognizes allowance exhaustion, and preserve
prior genuine failure history. Their shared no-reset limitation is explicit;
this is not a claim of reset-independent behavior.

| Definition | File | Classifier line |
| --- | --- | --- |
| This branch `failed_seats` | `crates/squad-core/src/router/prd_seat_recovery.rs` | 103 |
| Core-owner `retained_merge_failed_models`, `ac420c174560` | `crates/squad-core/src/router/bass_ackwards_prd.rs` | 2022 |
| Existing live pause branch | `crates/squad-core/src/router/executor.rs` | 301 |

`upstream-comparison.json` retains the immutable fetched SHA and definition lines.
The core-owner implementation remains owned by that branch; this branch does not
overwrite it.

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
