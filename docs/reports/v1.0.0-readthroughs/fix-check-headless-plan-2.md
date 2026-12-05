verdict ACCEPT

(A) Earlier review items:
1. `crates/squad-cli/src/plan.rs:207` — closed. Threshold comparison is now pure integer: `maximum > self.threshold_micros`. `cap_micros` keeps cap arithmetic in microdollars and the new unit test `noninteractive_confirmation_checks_integer_threshold_boundaries` verifies exact boundaries (`expected` accepted, `expected + 1` rejected).
2. `crates/squad-cli/src/plan.rs:420` and call sites `:604,648,668,683,684,704` — closed. `latest()` now takes a `stage` argument and wraps missing-artifact `NOT_READY` in `stage_failure()`, so output names the stage. Covered by `missing_prd_artifact_names_stage_and_code_in_stderr` and the integration assertion in `plan_confirmation.rs`.
3. `crates/squad-cli/src/plan.rs:315` — closed. `stage_failure()` now emits `Planning stopped during {stage} [{:?}]` with the `ErrorCode`. `crates/squad-cli/src/presentation.rs:60` preserves bracketed codes instead of lower-casing them. Verified by the unit test and by the `actual_terminal_enter_declines_without_provider_post` integration assertion.

(B) MONEY-CRITICAL commit `0381b6a74` — all five conditions hold:
- (1) Free-only: `crates/squad-core/src/admission/contract.rs:194,255` captures `catalog_prized_free` from `squad_protocol::pricing_is_free` (prompt + completion exactly 0 and all pricing values zero) and requires `quote.price_class() == Free`. `crates/squad-core/src/admission/dispatch_owner.rs:602` computes `free_native = native && contract.catalog_prized_free()`.
- (2) Paid/ambiguous unchanged: `crates/squad-core/src/admission/lifecycle.rs:825` passes `allow_plain_raw = rate_rejection && free_native`; when false, opaque raw prose still counts as evidence, so paid 429s and ambiguous failures still resolve to `unknown`. `native_sends_tests.rs:431,438,440` assert `paid-opaque-429` and `free-generation-429` stay `unknown`.
- (3) Suffix/missing price cannot qualify: `pricing_is_free` checks numeric pricing values, not the model id suffix, and returns false for missing/non-zero prices.
- (4) No new auto-resend: the change only changes classification; retries still use the existing `native_zero_429` / `MAX_RATE_LIMIT_SENDS` path and replacement/failover with its own admission.
- (5) New test reproduces the full chain: `crates/squad-core/tests/support/prd_ernie_finalize.rs:117` `captured_ernie_finalize_dependency_repair_429_fails_over_and_saves_prd` exercises validation reject → repair → four free 429s → replacement free judge → PRD saved, and asserts `unknown=0` and four sealed zero-cost refusals.

defects: none

verified

