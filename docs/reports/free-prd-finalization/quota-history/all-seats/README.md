# All-seat allowance refusal without a reset

Audited starting head: `e4c3aa4bf248` (2026-12-04). No external requests or credentials used.

The actual PRD router/agent/loopback-provider harness now exercises four concurrent daily-allowance refusals whose provider body has no reset header or metadata. A second case completes one sibling before the other three refusals. These are daily-limit messages, not ordinary RPM errors.

Both focused tests passed:

- `prd_all_quota::all_prd_seats_no_reset_quota_pause_and_resume_same_bindings_once`
- `prd_all_quota::no_reset_quota_preserves_completed_prd_sibling_bytes_and_billing`

Assertions cover the account-wide pause, zero eligible free work during it, no failed checkpoint, every physical binding's empty failed-model history, no extra requests, the same saved continuation IDs and bindings after the anchored fallback expires, and exactly one resumed call per refused seat. The completed sibling's ID, attempt and body bytes remain unchanged. The loopback provider returns synthetic seven-microdollar receipts for its four successful answers (28 total); actual durable usage receipts are replayed twice through public accounting. Spent, reserved and unknown totals stay identical, and no request is sent by receipt replay. These synthetic costs are local test controls, with no external requests or spend. Schema 28 intentionally retains each unreceipted refusal as unknown instead of manufacturing a zero-cost provider receipt.

The test advances only the two normalized fallback clock fields in each original refusal; it does not change bindings, templates, work outcomes or attempt timestamps. The fallback interval is asserted to be one hour.

## Source audit

- `router/executor.rs::failed` normalizes canonical allowance facts before retry/failover handling.
- `router/failover.rs::try_next` normalizes again at its boundary, bypasses model-exhaustion caps for account quota, retains the same binding and carries genuine prior `failedModels` unchanged.
- `router/prd_seat_recovery.rs::failed_seats` excludes canonical allowance refusals from model failure history independently of reset metadata.
- `router/bass_ackwards_prd.rs::retained_merge_failed_models` applies that same classifier to failed Merge/Finalize work. Admission and checkpoint scheduling copy these already-classified sets.
- One defensive gap was reported to the parent before edits: `router/executor.rs::terminal` PRD recovery metadata inserts the binding into `failedJudgeModels` whenever a provider status is present, without its own canonical allowance exclusion. Normal paused operation bypasses that path; a direct/fallback terminal allowance could still label the model failed. That shared executor route belongs to the executor owner and was not edited here.

The active all-seat test is not claimed as proof of the separate historical checkpoint classifier: that has dedicated historical tests in the workflow suite and retained-merge support module.

## Red control

Under the shared build lock, the canonical normalization entry point was temporarily disabled (`if true || !is_allowance_refusal(...)` returns the original body). The all-seat test failed with exit 101 at `NO-reset refusal must pause the entire account`, proving it detects the missing-reset pause regression. See `red-normalization-disabled.log`. The exact original source bytes were restored in a `finally` block before the lock was released, then both tests were rerun. No production mutation is committed.

Final checks: `cargo test -p squad-core --test bass_ackwards_prd_workflows no_reset_quota -- --nocapture` passed 2/2 after restoration and after adding the nonzero receipt control. `rustfmt --edition 2024 --check crates/squad-core/tests/support/prd_all_quota.rs` passed. `cargo clippy -p squad-core --test bass_ackwards_prd_workflows -- -D warnings` passed after the rejection-evidence owner's independent lint fix. Every cargo run used the shared box lock, 16 jobs and the existing isolated target. Evidence credential-prefix scan count: 0. External/free requests used by this step: 0.
