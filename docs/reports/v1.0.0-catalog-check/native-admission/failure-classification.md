# Admission integration failure classification

The full run used merge `861dce4fe` before the bounded legacy alias and generated-inventory follow-up. The follow-up ran at `92ba22ccb`. Exit status 0 means the check passed. Counts sum completed test-target summaries, with failure names deduplicated across parent and child output.

The seven-crate run reported **5169 passed, 59 failed, 15 ignored**, exit 101.

| Follow-up check | Exit status |
|---|---:|
| post-merge-fmt | 0 |
| post-merge-clippy | 0 |
| post-merge-transport | 0 |
| post-merge-roster | 0 |
| post-merge-inventory | 101 |

A means catalog integration ownership. B routes the failure to the imported admission/core stack or its CLI integration. C requires evidence on release trunk. B (provisional) indicates a failing assertion outside the two probe migrations with no matched baseline result. The earlier branch logs do not by themselves prove trunk reproduction.

| Test | Owner | Evidence |
|---|---|---|
| `account_quota_mid_mode_keeps_completed_output_and_exits_seven_once` | B | Previously green in the catalog baseline. The fake room remained Running beyond four minutes. Only the send test executable was terminated so the remaining targets could run. |
| `assembly_exhaustion_preserves_the_locked_ledger_and_export` | B (provisional) | thread 'assembly_exhaustion_preserves_the_locked_ledger_and_export' (12457445) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `calls_that_never_received_a_generation_id_release_their_share_at_once` | B (provisional) | thread 'calls_that_never_received_a_generation_id_release_their_share_at_once' (12438013) panicked at crates/squad-core/tests/dispatch_reservations.rs:384:9: |
| `cancelled_during_thinking_ack_never_polls_the_executor` | B | The existing no-usage assertion disagrees with known-zero accounting. The core-upgrade lane adjusts that expectation in b978ffb85. |
| `conformance_http_every_direct_tool_schema_validity_and_refusals` | B | The imported billing notice producer adds an MCP result field absent from the checked-in inventory (1769960ab). |
| `conformance_stdio_every_direct_tool_schema_validity_and_refusals` | B | The imported billing notice producer adds an MCP result field absent from the checked-in inventory (1769960ab). |
| `contest_activity_counts_durable_starts_and_ledger_settlements_after_reopen` | B (provisional) | thread 'contest_activity_counts_durable_starts_and_ledger_settlements_after_reopen' (12454335) panicked at crates/squad-core/tests/room_state.rs:94:5: assertion 'left == right' failed |
| `crosscheck_judge_repairs_once_and_exhaustion_fails` | B (provisional) | thread 'crosscheck_judge_repairs_once_and_exhaustion_fails' (12437247) panicked at crates/squad-core/tests/crosscheck_room.rs:487:9: assertion 'left == right' failed |
| `data_path_error_precedes_session_storage_error` | B | Session storage emits UNAVAILABLE for a root-file fixture where CLI expects DATA_DIR_NOT_WRITABLE. |
| `dormant_ordinary_work_does_not_block_trace_admission` | B (provisional) | thread 'dormant_ordinary_work_does_not_block_trace_admission' (12457446) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `every_command_has_descriptions_and_examples` | B | Imported session recovery help lacks the expected example (6b7b68291). |
| `every_help_output_is_snapshotted` | C (source evidence) | The sessions help snapshot differs. The same mismatch appears in the earlier f6-r4 test log. Release trunk 0dd4b95f5 has identical parser, test, sessions snapshot and Bash reference files. |
| `every_mcp_data_surface_has_a_feature_row` | B | The imported billing notice producer adds an MCP result field absent from the checked-in inventory (1769960ab). |
| `every_parser_command_and_argument_has_an_inventory_row` | A | The generated parser fixture scripts/e2e/cli-surface.json still differs after regenerating the Markdown inventory. The targeted rerun remains red. |
| `explicit_keep_is_verified_and_scoped_to_one_client` | A | The merged probe transport enforces a price ceiling. The follow-up fixture supplies the verified zero ceiling and passed. |
| `fabricated_quotes_have_no_repair_and_never_reach_later_prompts` | B (provisional) | thread 'fabricated_quotes_have_no_repair_and_never_reach_later_prompts' (12457447) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `fail_once_429_failed_reply_has_one_successful_replacement` | B | Fixture expects four wire 429 attempts. The merged single-send transport records one. |
| `failed_strict_identity_billing_and_remaining_cap_checks_never_form_a_followup_request` | B | Admission owner has the second-POST defect. The 6,144-microdollar run recorded 12,000 after two POSTs. The test remains unchanged. |
| `failures_repairs_skips_and_quorums_remain_exportable` | B (provisional) | thread 'failures_repairs_skips_and_quorums_remain_exportable' (12437899) panicked at crates/squad-core/tests/decide_workflows.rs:527:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `final_debate_verdict_survives_two_rate_limits` | B | Core judge rate-limit fixture expects a completed verdict after two rejected calls. The bridge owner reports this case green in the focused acceptance at f8b1c8b73. |
| `full_room_runtime_completes_trace_after_outer_dispatch_integration` | B (provisional) | thread 'full_room_runtime_completes_trace_after_outer_dispatch_integration' (12457448) panicked at crates/squad-core/tests/trace_workflows.rs:276:10: called 'Result::unwrap()' on an 'Err' value: RoomError { code: MODEL_UNAVAILABLE, message: "{\"models\":[{\"re |
| `generated_reference_is_current` | C (source evidence) | The generated Bash reference is stale. The same failure appears in the earlier f6-r4 test log. Release trunk 0dd4b95f5 has identical parser, test, sessions snapshot and Bash reference files. |
| `guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd` | B (provisional) | thread 'guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd' (12379711) panicked at crates/squad-cli/tests/pty.rs:268:17: timed out waiting for pty.rs completion after 30s (SQUAD_TEST_TIMEOUT_MULTIPLIER=1); state: completion still pending; quoted n |
| `help_coverage_stdio_discovers_tools_without_credentials_provider_io_or_banner` | B | The imported billing notice producer adds an MCP result field absent from the checked-in inventory (1769960ab). |
| `human_preflight_is_printed_and_not_confirmed_when_noninteractive` | B (provisional) | thread 'human_preflight_is_printed_and_not_confirmed_when_noninteractive' (12408835) panicked at crates/squad-cli/tests/release.rs:872:5: |
| `invalid_pass_is_retried_and_skipped_without_survival` | B (provisional) | thread 'invalid_pass_is_retried_and_skipped_without_survival' (12441284) panicked at crates/squad-core/tests/grill_workflows.rs:400:5: assertion 'left == right' failed |
| `judge_exhaustion_and_daily_refusal` | B (provisional) | thread 'judge_exhaustion_and_daily_refusal' (12433399) panicked at crates/squad-core/tests/census_workflows.rs:445:5: assertion 'left == right' failed |
| `judge_fallback_and_unruled_findings_both_leave_patch_material` | B | The core flow reports six items where the fallback fixture expects three. |
| `judges_retry_rate_limits_and_cancel_queued_and_active_calls` | B | Core judge fixture expects retries in the earlier transport sequence. The bridge owner reports this case green in the focused acceptance at f8b1c8b73. |
| `leader_exhaustion_preserves_last_plan` | B (provisional) | thread 'leader_exhaustion_preserves_last_plan' (12441289) panicked at crates/squad-core/tests/grill_workflows.rs:418:5: assertion 'left == right' failed |
| `legacy_v050_judge_tournament_reopens_with_identical_events_and_export` | B | The ledger assertion omits native physical holds. The bridge owner reports the unchanged reopen and export checks green at f8b1c8b73 after fixing the shared ledger assertion. |
| `new_export_and_overwritten_export_are_private` | B | Imported export behavior keeps both noninteractive copies instead of overwriting the original (5a082d181). |
| `other_members_are_untouched_by_the_failure_and_its_retry` | B | Retried ordinary reply fixture depends on the previous rate-limit attempt sequence. |
| `owned_callbacks_complete_both_scripts_with_exact_calls_and_export` | B (provisional) | thread 'owned_callbacks_complete_both_scripts_with_exact_calls_and_export' (12437916) panicked at crates/squad-core/tests/decide_workflows.rs:527:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `owned_real_executors_complete_fourteen_calls_and_export` | B (provisional) | thread 'owned_real_executors_complete_fourteen_calls_and_export' (12457520) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `permission_failures_name_data_path_and_setting` | B | An inaccessible session emits UNAVAILABLE instead of DATA_DIR_NOT_WRITABLE. |
| `provider_retries_replace_partial_output_and_reconcile_each_paid_attempt` | B (provisional) | thread 'provider_retries_replace_partial_output_and_reconcile_each_paid_attempt' (12443469) panicked at crates/squad-core/tests/support/m6_room.rs:102:10: M6 condition timed out: timed out waiting for m6_room.rs::wait committed progress after 15s (SQUAD_TEST_T The bridge owner reports this case green in the focused acceptance at f8b1c8b73. |
| `rapid_double_retry_sends_one_request` | B | The replacement remains failed in the merged rate-limit path and the completion wait times out. |
| `rate_limit_wait_uses_tournament_deadline_credit_without_extra_attempts` | B (provisional) | thread 'rate_limit_wait_uses_tournament_deadline_credit_without_extra_attempts' (12446353) panicked at crates/squad-core/tests/negative_nancy_workflows.rs:687:5: assertion 'left == right' failed The bridge owner reports this case green in the focused acceptance at f8b1c8b73. |
| `recovered_exhausted_verifiers_settle_without_replaying_provider_calls` | B (provisional) | thread 'recovered_exhausted_verifiers_settle_without_replaying_provider_calls' (12457522) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `resume_keeps_a_failed_reply_retryable_and_a_retried_one_retired` | B | The resumed reply fails the expected retry and retirement sequence after the transport merge. |
| `saved_retirement::tests::staged_decisions_preserve_or_replace_the_exact_saved_seat` | A | Legacy discovery refused an unlisted alias before opening the chooser. The follow-up restores its zero ceiling and passed. |
| `saved_retirement_startup_calls_the_production_chooser_before_any_model_request` | A | The saved roster reached model-check recovery instead of the chooser. The full run predates the legacy alias fix. |
| `session_picker_rename_delete_at_both_terminal_sizes` | B | The imported deletion flow remains at safe-delete confirmation until the PTY deadline. |
| `skips_quorum_empty_judge_failure_and_member_repairs` | B (provisional) | thread 'skips_quorum_empty_judge_failure_and_member_repairs' (12457523) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `small_judge_uses_bounded_prd_stages_even_with_larger_members` | B (provisional) | thread 'small_judge_uses_bounded_prd_stages_even_with_larger_members' (12438721) panicked at crates/squad-core/tests/followup_recovery_property.rs:322:5: assertion 'left == right' failed: RecoveryDecision { options: [RecoveryOption { entry_tokens: None, key: " |
| `source_inventory_is_current` | A | Generated feature inventory was stale after the merge. Regenerated and passed in the targeted follow-up. |
| `startup_picker_back_returns_to_recovery_instead_of_exiting` | B | Startup remains on the model-check recovery screen until the PTY deadline. |
| `startup_reports_each_seat_before_the_last_probe_finishes` | B | Core startup did not publish the expected partial seat progress before the PTY deadline. |
| `stop_and_startup_recovery_preserve_frozen_evidence` | B (provisional) | thread 'stop_and_startup_recovery_preserve_frozen_evidence' (12437920) panicked at crates/squad-core/tests/decide_workflows.rs:527:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `stop_and_startup_recovery_preserve_private_assignments` | B (provisional) | thread 'stop_and_startup_recovery_preserve_private_assignments' (12457524) panicked at crates/squad-core/tests/trace_workflows.rs:415:14: called 'Result::unwrap()' on an 'Err' value: Reader(StaleWork) |
| `streamable_http_requires_bearer_for_discovery_and_calls` | B | The imported billing notice producer adds an MCP result field absent from the checked-in inventory (1769960ab). |
| `terminal_failure_releases_unused_reserve_and_publishes_balance` | B (provisional) | thread 'terminal_failure_releases_unused_reserve_and_publishes_balance' (12438120) panicked at crates/squad-core/tests/dispatch_reservations.rs:463:9: assertion 'left == right' failed: durable terminal reserve: unknown=false |
| `two_rate_limit_rejections_recover_without_manual_retry` | B (provisional) | thread 'two_rate_limit_rejections_recover_without_manual_retry' (12443498) panicked at crates/squad-core/tests/support/m6_room.rs:102:10: M6 condition timed out: timed out waiting for m6_room.rs::wait committed progress after 15s (SQUAD_TEST_TIMEOUT_MULTIPLIER The bridge owner reports this case green in the focused acceptance at f8b1c8b73. |
| `work_receipt_sweeper_preserves_startup_probe_ownership` | B (provisional) | thread 'work_receipt_sweeper_preserves_startup_probe_ownership' (12443539) panicked at crates/squad-core/tests/m6_operational.rs:503:5: assertion 'left == right' failed |

Bridge source head `090a1a547` merges `1f2e7a9dc`. The receipt test file is unchanged. The results on the later bridge merge are below.

## Shared ceiling correction

Source head `6e2bbf343f3a646a90ab82f2527f157e193647d1` merges core bridge `fe192b5a2`. The retirement receipt test source is byte-identical to `92ba22ccb`.

- `ceiling-regression-189ef64bc` exited 0. test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.75s
- `receipts-189ef64bc` exited 0. test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.26s
- `ceiling-fmt` exited 0.
- `ceiling-clippy` exited 101.
- `bridge-judges` exited 101. test result: FAILED. 7 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.42s

Receipt suite by test:

- `invalid_keep_ceiling_has_public_finite_nonnegative_cause_without_requests` — ok
- `a_committed_keep_pins_the_chosen_concrete_model_when_its_alias_moves` — ok
- `pending_forged_and_wrong_scope_receipts_never_authorize_but_committed_proof_passes_both_gates` — ok
- `inventory_membership_cannot_authorize_either_retirement_gate` — ok
- `reopen_and_refusal_loops_never_start_keep_proofs_without_choice` — ok
- `unapproved_keep_above_confirmation_threshold_forms_no_request` — ok
- `unknown_keep_probe_is_not_replayed_on_same_durable_run` — ok
- `zero_cost_proof_obeys_the_existing_free_admission_rule_after_paid_budget_is_exhausted` — ok
- `proof_limits_and_unpriced_paid_models_form_no_request` — ok
- `failed_strict_identity_billing_and_remaining_cap_checks_never_form_a_followup_request` — ok

The dedicated build target was removed after the checks.

The earlier judge-rate-limit failures `final_debate_verdict_survives_two_rate_limits` and `judges_retry_rate_limits_and_cancel_queued_and_active_calls` passed on this head. Remaining bridge failures route to admission/core:

- `final_and_round_deadlines_are_terminal_without_hidden_retries` returned COST_UNKNOWN instead of PROVIDER_TIMEOUT.
- `round_exhaustion_is_unscored_and_daily_limit_can_refuse_only_the_repair_call` observed one call instead of two.
- Workspace Clippy rejects a collapsible conditional in the imported core admission code.
