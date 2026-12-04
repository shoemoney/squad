# Retirement probes through the approved admission boundary

Integrated admission head `27d990270` into the catalog branch. This follows recipe 5 in `docs/reports/v1.0.0-one-admission.md`; no live model calls or spending.

## Public contracts

```rust
pub struct RetiredProofStart {
    pub run_id: String,
    pub caller_ceiling_usd: f64,
    pub approval: Option<squad_core::admission::ApprovalToken>,
}
pub async fn prove_retired(
    config: &SquadConfig,
    model: &str,
    start: RetiredProofStart,
) -> Result<String, RoomError>;
```

The caller creates one run identity for an explicit choice, retains it with the exact returned review, and reuses it with the same ceiling and opaque acceptance token. A new identity is a new explicit user action, never automatic reopen/retry. Caller ceilings use the shared downward conversion. No local threshold or daily comparison is added. Existing chooser callers cannot manufacture an approval and retain their conservative displayed ceilings; an admission review refuses before any POST until its exact stored review is explicitly accepted.

Catalog proof validation now returns the public `squad_cli::catalog::ProofError`, with `InvalidMaximum` distinct from `Other(String)`. Both `prove` and `prove_with_progress` return `Result<String, ProofError>`. The invalid-maximum cause's Display/message includes `finite nonnegative`; the typed cause is available to the CLI printer owner. `failure.rs` is untouched. `From<ProofError> for String` preserves compatibility with the older command boundary on this branch.

## Native lifecycle

`retirement_admission::ProbeJob` builds exact typed `ProbeRequest::contest`/`alias` witnesses and `NonstreamSpec` contracts. The whole four-call proof job is funded once with `decide_admission`, then each scope transfers its own invocation into `RunPermit::start_nonstreaming`. The legacy ProofLedger remains only for the exclusive lock/catalog metadata and binding capture; its old reservation/probe path is not called for Keep. Native starts are the proof receipt's recorded attempt identities.

The writable owner enforces the frozen provider ceiling at actual send and commits matching receipt identity and charge before returning. The adapter accepts only a durable settled, non-estimated matching provider receipt; missing evidence returns reconciliation/estimate/stop guidance. Drop explicitly abandons prepared starts and unused job funding; sending, unknown and settled starts cannot be abandoned. Exclusive proof/room reopen calls shared restore, which marks possibly sent starts unknown and never reconstructs send authority.

Automatic alias repair now uses the same native boundary with a durable alias/failed-model run identity, no approval token and a zero caller ceiling. An absent price, paid quote or unknown prior start cannot produce another automatic POST. It does not evict the cache before admission. Only a verified zero-priced target with a matching settled receipt can update that cache. No separately unquoted 2,048-token fallback is sent. Kept alias pins are still restored before creating recovery, so rejection cannot follow a moved alias.

The merge preserves transport retirement gates and the approved single-send gate. Raw public retired-body construction still refuses. Internal sizing uses the output-reservation helper and schema-aware estimator independently of wire authorization, preserving exact sizing without bypassing network gates. Legacy unlisted `-latest` probes retain their zero provider price filter in the typed request body.

## Tests and status

On the initial integration, the core and CLI test targets compiled. Formatting and workspace Clippy passed before the last fixture and upstream changes. The receipt suite passed 9 of 10, including the approval refusal, matching authority, and unknown-result replay tests. Both CLI proof tests passed. The alias fixtures needed a correction to remove duplicate inventory IDs. The final integration rerun is pending. Existing red regressions remain enabled: `automatic_alias_repair_without_a_price_bound_forms_no_request` (now with live priced alias metadata) and `unapproved_keep_above_confirmation_threshold_forms_no_request`. Paid positive proof fixtures explicitly accept the exact stored review and resume the same run. New tests: `unknown_keep_probe_is_not_replayed_on_same_durable_run`, `invalid_keep_ceiling_has_public_finite_nonnegative_cause_without_requests`, and `invalid_catalog_proof_maximum_retains_typed_public_cause_before_http`.

Offline catalog/audit suites pass (11 + 10); source inventories were regenerated. Rust execution waits for the saved-documents workspace run, with CI checked first, one build at a time and nice 15. Final commands, counts and remaining red names will be added after execution; no current green claim is made.


## Native-boundary adverse receipt handoff

`failed_strict_identity_billing_and_remaining_cap_checks_never_form_a_followup_request`
still fails in the `remaining` case: the person allows **6,144 micros**; a first
provider response reports **6,000 micros**, and the native invocation/start gate
permits a second POST, leaving **12,000 micros debited**. The original assertion
requires one POST and remains unchanged. Diagnostic output records the durable
`admission_runs` ceiling/debit pair `(6144,12000)`.

The adapter calls `decide_admission` separately for both invocations and consumes
both through `RunPermit::start_nonstreaming`; it does not bypass the final writer
gate. Shared `authority.rs:922` adds held authority to the run's saturating remaining
ceiling when constructing the policy input; the same covered-hold path is used at
provider start. This adverse actual-charge case needs the billing owner's shared
comparison corrected. No caller-side replacement threshold/limit comparison is
introduced here, per the coordinator's direction. The branch remains unverified
while this money regression is red.

## Merged validation

On `861dce4fe`, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed. `cargo test -p squad-core --lib resolution::tests` passed 20 of 20. `cargo test -p squad-core --test retirement_receipts` passed 9 of 10, with the remaining ceiling case above. The earlier CLI `retired_proof` target passed 2 of 2.

The seven-crate `cargo test` run with `--no-fail-fast` was still in progress at this checkpoint. Completed test summaries showed 891 passed, 25 failed, 1 ignored. The results are from before the legacy alias and inventory follow-up. Tests reported red so far:

- `cancelled_during_thinking_ack_never_polls_the_executor`
- `conformance_http_every_direct_tool_schema_validity_and_refusals`
- `conformance_stdio_every_direct_tool_schema_validity_and_refusals`
- `every_command_has_descriptions_and_examples`
- `every_help_output_is_snapshotted`
- `every_mcp_data_surface_has_a_feature_row`
- `every_parser_command_and_argument_has_an_inventory_row`
- `explicit_keep_is_verified_and_scoped_to_one_client`
- `generated_reference_is_current`
- `guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd`
- `help_coverage_stdio_discovers_tools_without_credentials_provider_io_or_banner`
- `judge_fallback_and_unruled_findings_both_leave_patch_material`
- `new_export_and_overwritten_export_are_private`
- `saved_retirement::tests::staged_decisions_preserve_or_replace_the_exact_saved_seat`
- `saved_retirement_startup_calls_the_production_chooser_before_any_model_request`
- `session_picker_rename_delete_at_both_terminal_sizes`
- `source_inventory_is_current`
- `startup_picker_back_returns_to_recovery_instead_of_exiting`
- `startup_reports_each_seat_before_the_last_probe_finishes`
- `streamable_http_requires_bearer_for_discovery_and_calls`
