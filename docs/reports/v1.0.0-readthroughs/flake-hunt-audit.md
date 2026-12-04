# Independent v1.0 flake-hunt audit

Read-only static audit, 2026-12-04. No builds, Cargo commands, test execution, provider/model calls, repository source edits or pushes were performed. Only the authorized scratch clone and these scratch artifacts were written.

## Scope and outcome

Pinned branch head: `37994691a6c68073fa8f57fe5a79a37549284bbc`. `origin/main`: `8db7fb8bb0ab9893f0c53d8f3e39776157a474d3`. Requested triple-dot diff uses merge base **`c1d41a628747342522c37f8ba848c43489e10df2`** (release trunk c1d41), not main's newer tip. This matters: many historical fixes have already entered that base. Code/config diff: **38 files, 535 additions, 546 deletions**; generated receipts and report documents are additional files. The provided “about 39 files / 600 added / 550 removed” describes code scale, not total artifact diff size.

**418 touched test identities classified: CAUSE 2; WEAKENED 281; PRODUCT BUG HIDDEN 0; UNCLEAR 135.** Counts include tests affected through changed shared fixture constructors, wait helpers, macros and PTY supervisors, rather than only test functions with changed body lines. A test appears once; WEAKENED takes precedence if a useful observer improvement coexists with removed contention. Included workflow files in isolation/recovery use a remapped test attribute and do not register duplicate workflow tests.

The principal weakening is a change to test conditions, not to expected outputs: selecting tmpfs bypasses physical filesystem latency, and fixture/nextest admission removes competing workloads. The requested rubric explicitly includes “the load removed that made it fail”; these therefore cannot be counted as cause fixes merely because final assertions and numeric caps remain. Separate, unique TempDirs already isolated logical state before this patch. These changes isolate resource contention rather than fixing cross-test shared-state corruption. The report openly describes this limitation; this audit disagrees with treating isolation as a repaired flake under the requested rubric, rather than alleging concealed evidence.

No new ignore/skip, deleted test, expected-from-actual oracle, contains-instead-of-equality change, assertion retry wrapper, or longer numeric completion deadline was found. One immediate FAILED-state assertion is removed in context_fit (quoted below), but COMPLETE remains required within a stricter total wait. No new product ordering race is tolerated by an assertion, so PRODUCT BUG HIDDEN is zero. Slow physical-storage performance is not itself evidence of a product correctness race or a promised user-visible latency contract.

## Cause findings and material qualifications

- **Session-index contention is actually fixed in product code.** Concurrent valid CLI launches used to exhaust a five-second polling lock while prior owners performed durable writes. Blocking OS queueing removes that arbitrary rejection. The eight-launch test and uniqueness/index checks stay intact. A user launching several sessions under slow sync can hit the original failure; this change repairs it. Waiting for an alive lock owner is now unbounded in product code, a behavior tradeoff rather than a test deadline extension.
- **Safe-delete notice matching fixes a screen representation assumption.** Normalizing border and row whitespace retains the complete phrase and all other action checks; it does not turn equality into contains (both versions use contains).
- **Follow-up observer improvement is real test overhead work.** It uses the live incremental reducer instead of repeatedly replaying full history, and retains the final authoritative full snapshot and all readiness checks inside 45 seconds. The two largest cases also acquire all nextest slots, and all 14 fixtures move storage, so final classifications are WEAKENED. A probe in `hard-limits/observer-probe/comparison.json` records all-menu 203.837s failure -> 24.716s pass and large tournament 176.546s failure -> 32.058s pass, but combines resource controls and observer changes; it does not independently establish each component's effect.
- **Unicode regression coverage is stronger; the claimed product fix is already in the diff base.** Base menu painting already prewraps with `wrap_chrome_lines`; the new helper extracts that same expression for measurement and painting. The fixed input and persisted seed are kept. Old/fixed historical evidence can establish an earlier fix, but not a new behavior change in this triple-dot diff. These tests are UNCLEAR as flake fixes, with the evidence needed stated in their rows.
- **Removing committed-progress and checkpoint plumbing mostly removes redundancy.** The base helper already has a fixed outer timeout, and the Python supervisor already checks an absolute deadline. No caps are extended by these rewrites; most cannot be credited as newly fixed causes without exact-base A/B evidence. The table deliberately uses UNCLEAR rather than inventing a root cause. The new context_fit total wait is stricter than its previous per-feed-event guard.

## Report claims checked against code and receipts

| Claim | Audit result |
| --- | --- |
| Standard gate 4,795 passed / 0 failed / 17 ignored; 444 blocks | Independently parsed the retained `hard-limits/trunk-gate/command.log`, taking the last result per Running/Doc-tests block: **4,795 / 0 / 17 over 444 blocks**, matching counts.json. Meta records exit 0, 2716.694s and code source 6692eabc. Static tree comparison finds no code/config difference between 6692eabc and audited HEAD. This verifies receipt consistency, not independent execution. |
| Three consecutive complete loaded runs qualify current source | **Not complete.** Current `hard-limits/trunk-confirmations/summary.json` has `runs: []`; all three narrative rows say pending. The report's opening status accurately says loaded confirmations/cleanup pending. A passed standard gate is not loaded qualification. |
| Eight original discovery suites, 3,722 enabled tests each | summary.json has eight original complete observations (diagnostic-16 plus discovery-01/02/03/04/06/07/08), each with ok+failed=3,722. Discovery-05 is excluded. Ignored counts vary, and historical sources/conditions differ, so those are not current-head clean runs. |
| Number of flakes | Historical summary.json lists **85** identities; current flake-classification.json lists **89**, with additional all-menu, text-surfaces, safe-delete-picker and six-entrant Tournament identities. The mapping includes six-entrant as a capacity control with 0/43 historical failures in the narrative. These are different evolving historical inventories, not 89 independently established new fixes in this diff, and not the count of all touched tests. |
| Product ping race / Patch feed race / saved-path precedence fixed | Those fixes and their regression assertions are retained in the merge base; no corresponding ping, Patch interpretation or save-path product change appears in this requested diff. Do not credit this patch with introducing them. Their historical receipts may still be valid evidence for the earlier changes. |
| Product wide-menu overflow fixed | Current diff is helper extraction around the same base prewrap operation; new seed/input is meaningful added coverage. Need a reproducer on this exact merge base to attribute a new product fix here. |
| Original hard completion guards retained | Numeric total budgets remain; no deadline enlargement requiring a measured justification found. committed_progress base already wrapped its loop in a total timeout. context_fit changes from per-event waits to a total wait. Redundant inactivity assertions are removed, and tmpfs/admission changes narrow tested load. |
| Nothing removed/newly ignored | No test deletion or newly ignored/skip attribute in code diff; existing nested PTY entry-point ignores remain. Does not imply conditions were not weakened. |
| Six named serial reservations; native Tournament one and Tune two | Matches nextest filter and `workflow_capacity::acquire(1/2)`. This removes inter-test contention. Holding a permit through teardown preserves per-room worker concurrency, but cannot test the original multi-fixture loaded case. |
| Physical storage and Mac exclusions | Report explicitly retains unresolved forced physical-root timing failures and makes no merged-head Mac/physical-root qualification claim. Moving selected fixtures to `/dev/shm` makes the 2ms slow-sync matrix substantially less demanding for those fixtures. External yes/dd stress remaining does not reinstate their original disk sync queue or test concurrency. |
| Every touched test named in report | **No: 344 identities in this table are absent by name from both the narrative and named classification map.** Shared-helper discussion explains groups, but the report's flake map is not an exhaustive touched-test inventory. Full omission list follows the table. Raw suite logs naturally list other tests; they are not explanations of changes. |

## Full per-test table

## WEAKENED and PRODUCT BUG HIDDEN handoff list

Every WEAKENED item, one line per file and test; no PRODUCT BUG HIDDEN items found.

- WEAKENED `crates/squad-cli/tests/mcp.rs` — `automatic_mcp_resume_preserves_saved_member_and_judge_bindings`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `conformance_disconnect_stdio_stops_contest_before_room_shutdown`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `conformance_http_cancellation_and_abrupt_post_disconnect_stop_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `conformance_http_every_direct_tool_schema_validity_and_refusals`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `conformance_stdio_every_direct_tool_schema_validity_and_refusals`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `conformance_task_capable_client_can_request_a_blocking_result`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `dead_end_direct_mcp_tools_offer_recovery_without_provider_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `help_coverage_stdio_discovers_tools_without_credentials_provider_io_or_banner`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_cancelled_request_releases_unstarted_reservations`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_context_fit_refusal_keeps_exact_counts_and_options`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_failed_contest_labels_result_and_report_with_terminal_reason`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_file_text_redacts_provider_credential_before_prompting`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_free_default_needs_no_paid_authorization`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_grill_preserves_native_ten_round_limit`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_http_generates_private_token_once_and_reuses_it`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_http_nancy_progress_and_chain`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_http_tasks_are_bound_to_the_creating_session`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_material_cannot_change_members_rounds_or_commands`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_max_usd_covers_all_rounds_and_repairs_before_dispatch`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_no_key_refusal_has_next_calls_without_provider_io`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_other_fronts_use_existing_engines`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_read_only_roster_does_not_spend_on_configured_startup_pings`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_reasoning_output_refusal_names_the_limit_without_provider_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_stdio_nancy_progress_report_chain_and_refusals`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_tasks_extension_completes_and_cancels`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `modes_unpriced_aliases_are_refused_before_any_resolution_probe`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `offline_empty_directory_tournament_estimates_and_resumed_details`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_cancels_pending_tournament_without_provider_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_ordinary_question_confirmation_policy_and_scoped_cancellation`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_ordinary_question_confirms_reopens_and_returns_each_reply`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_ordinary_question_expiry_is_durable_and_validates_recipients`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_peer_jury_argument_estimate_and_vote_export`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_preconfirmation_still_obeys_the_daily_cap`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_read_tools_preserve_expired_preflight_until_next_start`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_requires_server_opt_in_for_self_confirmation`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `stdio_tournament_confirms_runs_and_retries_once_per_request`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/mcp.rs` — `streamable_http_requires_bearer_for_discovery_and_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `a_silent_terminal_neither_hangs_startup_nor_leaks_probe_bytes_into_the_composer`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `a_terminal_reporting_a_white_background_gets_the_light_theme_unless_overridden`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `an_explicit_theme_or_no_color_never_asks_the_terminal_anything`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `at_all_hello_streams_replies_and_ctrl_c_restores_the_terminal`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `c_locale_tui_draws_only_ascii_glyphs`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `default_roster_upgrade_notice_stays_visible_before_any_provider_call`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `dumb_terminal_refuses_fullscreen_before_configuration`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `foreground_browser_opener_does_not_block_wizard_quit`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `hangup_mid_stream_exits_leaves_the_store_sound_and_the_next_start_recovers`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `help_coverage_live_results_and_reader_roundtrip`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `help_coverage_live_setup_topics_and_origin_roundtrip`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `help_coverage_live_topics_and_origin_roundtrip`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `help_setup_key_and_picker_restore_exact_input_and_selection`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `key_validation_finishes_inside_help_without_dismissing_the_answer`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `keyboard_contract_interrupt_retains_completed_sibling_output`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `keyboard_contract_setup_root_routes_and_terminal_restoration`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `malformed_writer_marker_does_not_leave_an_empty_startup_session`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `master_close_during_startup_exits`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `master_close_idle_and_overlay_exit_without_a_signal`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `missing_key_starts_masked_wizard_and_quit_restores_terminal_without_saving`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `no_color_renders_without_colour_and_colour_is_the_default`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `session_switch_then_models_keeps_destination_and_scan_ledger`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `setup_command_with_a_valid_key_opens_the_picker_then_the_room`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `sigint_exits_130_after_restoring_the_terminal`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `signal_mid_stream_restart_accounts_each_provider_call_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `signals_during_stream_leave_work_resumable`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `startup_draws_before_catalog_and_ctrl_c_cancels_and_restores`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `startup_picker_back_returns_to_recovery_instead_of_exiting`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `startup_ping_recovery_cases_at_both_sizes`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `startup_reports_each_seat_before_the_last_probe_finishes`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `startup_signals_discard_empty_new_sessions`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `stdin_eof_from_start_exits`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `terminating_signals_after_master_close_are_bounded`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `too_small_terminal_shows_the_resize_message_and_recovers_on_resize`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `wizard_all_failed_picker_has_retry_back_and_quit`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `wizard_free_path_and_room_picker_work_at_both_sizes`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `wizard_paid_scan_needs_consent_and_explicit_free_fallback`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/pty.rs` — `wizard_rejected_key_retries_and_quit_leaves_no_config`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/canonical_pty_audit.rs` — `canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `enter_only_8192_paid_roster_repairs_from_first_tournament_and_saves_prd`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `enter_only_chaos_chain_is_the_v090_release_bar`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `enter_only_guided_chain_saves_prd_reads_and_leaves`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `enter_only_paid_small_context_chaos_chain_saves_prd`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `five_member_patch_failover_exhausts_four_bindings_then_saves_prd_enter_only`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `guided_and_expert_pty_chain_from_start_to_result_and_back`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `guided_and_expert_pty_short_prd_path_survives_quit_and_resume`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `guided_pty_back_escape_expert_and_saved_offer`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `guided_pty_each_door_starts_a_real_offline_contest`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `keyboard_contract_root_exits_restore_terminal`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-cli/tests/support/guided_pty.rs` — `resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `atomic_pending_to_actual_and_corrections_are_idempotent_after_cancel_and_clear`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `cancelled_receipt_reconciles_after_clear_without_restarting_provider_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `canonical_plan_reservation_splits_per_attempt_and_unknown_calls_survive_plan_release`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `capped_dispatch_returns_a_funded_visible_ceiling_including_reasoning_and_fixed_fees`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `capped_fixed_round_judge_refuses_without_breaking_its_sql_ceiling`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `local_day_rollover_shared_totals_and_raised_limit_use_the_configured_message`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `missing_plan_reservation_rejects_dispatch_without_leaving_running_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_accounting.rs` — `wrong_epoch_invalid_cost_and_missing_start_cannot_mutate_ledger`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_integration.rs` — `actual_inflight_stream_finishes_after_other_call_reaches_daily_max`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_integration.rs` — `credentials_and_reasoning_are_absent_from_feed_database_and_enabled_logs`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_integration.rs` — `final_verdict_uses_frozen_case_bundle_and_its_own_provider_charge`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_integration.rs` — `six_and_twelve_members_stream_independently_without_foreign_history`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `final_and_round_deadlines_are_terminal_without_hidden_retries`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `final_debate_verdict_survives_two_rate_limits`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `fresh_cases_have_two_messages_no_personas_or_foreign_material_and_high_effort`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `invalid_round_repair_is_private_and_next_attempt_is_a_distinct_charge`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `judges_retry_rate_limits_and_cancel_queued_and_active_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `repairs_survive_recovery_and_round_boundaries_remain_frozen`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `round_exhaustion_is_unscored_and_daily_limit_can_refuse_only_the_repair_call`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_judge.rs` — `stale_round_results_are_rejected_and_late_accounting_remains_payable`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `cancellation_and_acceptance_are_serialized_and_old_attempts_rejected`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `daily_limit_refuses_queued_calls_and_dispatched_calls_finish`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `dispatch_rechecks_outstanding_reservations_against_current_limit`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `one_shot_is_explicit_and_ignores_dormant_fifo`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `ordinary_retry_uses_a_new_started_attempt_and_discards_partial_text`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `recovered_work_keeps_its_concrete_binding_after_alias_resolution_changes`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/agents_worker.rs` — `restart_consumes_interrupted_attempt_rejects_stale_grant_and_never_duplicates_replies`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `additions_never_inflate_initial_finders_and_covered_majority_keeps_citations`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `complete_pass_wait_continue_restart_and_clear`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `explicitly_free_census_completes_at_zero_and_exhausted_paid_caps`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `failed_rater_beside_a_slow_rater_does_not_fail_the_census`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `judge_exhaustion_and_daily_refusal`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `latest_member_and_quoted_plans_use_all_room_members`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `prose_budget_failures_use_member_plain_retry_and_one_private_judge_repair`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `replies_wrapped_in_one_markdown_fence_complete_a_census`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `restart_and_stop_each_later_step_preserve_committed_inputs_and_fences`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `restart_mid_hunt_reuses_accepted_outputs_and_stop_fences_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `revised_plan_preflight_idempotency_and_persisted_variable_precedence`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `skipped_member_and_judge_repair_preserve_missing_evidence`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/census_workflows.rs` — `stop_during_hunt_cancels_all_outstanding_slots`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/contest_engine.rs` — `barriers_commit_atomically_deliver_exactly_and_replay_without_duplicates`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/contest_engine.rs` — `one_active_contest_blocks_every_other_mode_in_every_state`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/contest_engine.rs` — `only_generation_moves_reach_the_provider_and_accounting_matches_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `busy_entrant_completes_its_reply_without_enlarging_frozen_contest_history`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `completed_tournament_history_does_not_inflate_a_new_contest_bound`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `every_round_replay_with_maximum_entries_stays_within_bounds_and_shares`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `five_paid_models_get_computed_choices_and_each_run_choice_reprices_and_starts`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `incident_roster_with_roomy_contexts_admits_without_a_recovery_decision`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `largest_accepted_entries_cover_actual_later_round_requests_and_money_shares`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/context_fit.rs` — `tiny_context_offers_no_impossible_run_and_room_stays_unstarted`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `a_larger_prompt_reserves_more_and_is_capped_by_the_context_budget`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `calls_that_never_received_a_generation_id_release_their_share_at_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `calls_with_a_generation_id_stay_reserved_until_the_cost_is_known`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `cap_refuses_all_permitted_attempts_atomically_before_provider_start`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `competing_dispatches_cannot_spend_the_same_daily_capacity`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `failure_stop_and_restart_release_only_unused_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `fixed_fees_reserve_each_attempt_and_missing_search_price_refuses_start`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `ordinary_text_dispatch_ignores_optional_search_prices_and_reserves_request_fee`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `reservation_is_sized_from_the_assembled_prompt_not_the_context_window`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `rollover_moves_only_unused_capacity_and_preserves_unknown_started_share`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `success_settles_once_and_releases_unused_retry`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `terminal_failure_releases_unused_reserve_and_publishes_balance`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `unavailable_prices_refuse_dispatch_and_known_free_prices_are_allowed`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `unexpected_search_charge_is_published_and_blocks_the_next_call_at_cap`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/dispatch_reservations.rs` — `unfinished_calls_are_not_released_by_a_pending_snapshot`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `default_launcher_completes_forecast_and_repairs_invalid_member_output`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `global_stop_fences_inflight_work_and_restart_keeps_the_frame`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `insufficient_quorum_and_failed_crux_keep_only_accepted_evidence`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `member_endpoint_repairs_once_and_missing_revision_is_not_unchanged`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `restart_reuses_frozen_frame_labels_and_delivered_bundles`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `six_members_fourteen_calls_reserves_thirty_and_exports_blind_bundles`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `supplied_binary_rule_and_deadline_are_fixed_before_forecasting_and_disclosed`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forecast_workflows.rs` — `unforecastable_stops_before_members_and_releases_reservations`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `full_room_completes_with_fifteen_blind_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `fusion_overrun_is_repaired_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `interrupted_last_attempt_settles_without_an_immortal_queue`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `no_fusions_skips_judge`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `original_winner_is_byte_identical`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `owned_recovery_preserves_labels_tally_and_accepted_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `owned_stop_fences_late_results_at_each_provider_phase`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `quorum_and_judge_exhaustion_are_explicit`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `restart_and_stop_fence_each_provider_state`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `second_fusion_overrun_leaves_one_candidate`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/forge_workflows.rs` — `six_members_fifteen_calls_thirty_one_attempts_blind_and_exact_winner`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/guided_chain_forecast.rs` — `paid_tournament_preflight_forecasts_attack_patch_nancy_and_prd_before_dispatch`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/guided_chain_forecast.rs` — `small_context_paid_chain_projects_checked_summary_prd_instead_of_false_dead_end`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `blow_it_up_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `debug_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `decide_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `forecast_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `forge_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `negotiate_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `negotiate_table_projection_is_field_restricted_and_redacted`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `prd_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `rank_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `readback_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `trace_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `tune_blind_projection_redacts_the_hostile_roster`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/isolation.rs` — `tune_executor_requests_are_exempt_and_byte_exact_while_blind_requests_are_scrubbed`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/judge_case_projection.rs` — `fresh_explicit_judge_cases_are_isolated_from_the_accumulating_debate_case`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/judge_case_projection.rs` — `round_case_persists_projection_and_pending_round_score_allocation_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/lease_renewal.rs` — `long_running_attempt_renews_its_lease_without_losing_the_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/m5_judge_fixtures_audit.rs` — `adversarial_concession_surrender_and_forfeit_fixtures_are_case_data_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/mode_recovery.rs` — `forecast_recovers_at_every_boundary`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/mode_recovery.rs` — `forge_recovers_at_every_boundary`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/mode_recovery.rs` — `tune_recovers_at_every_boundary_without_repeating_an_execution`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/pre_provider_release.rs` — `executor_error_before_the_provider_releases_the_hold_and_fails_the_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/pre_provider_release.rs` — `store_outage_inside_an_executor_still_stops_the_worker`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/provider_rejections.rs` — `hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/provider_rejections.rs` — `provider_specific_context_and_completion_caps_reach_admission`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/provider_rejections.rs` — `rejected_http_requests_are_not_requeued_unchanged_and_keep_provider_reason`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/provider_rejections.rs` — `size_recovery_changes_only_feedback_once_and_keeps_the_ledger_exact`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `daily_max_refuses_survey_before_any_provider_call`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `empty_claims_skip_ballots_and_release_unused_reservations`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `expired_preflight_releases_the_active_claim_on_restart_without_dispatch`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `failed_member_remains_missing_and_never_becomes_unsure_or_a_switch`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `judge_repair_succeeds_and_exhaustion_fails_without_ballot_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `parser_authorized_single_member_survey_uses_adjusted_counts`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `question_first_survey_runs_real_engine_and_private_fanouts`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `real_step_readers_reject_guessed_foreign_and_prior_context_access`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `recovery_at_artifact_barrier_assignment_and_report_commit_boundaries`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `recovery_mid_ballot_keeps_accepted_ballots_and_selected_sources`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `restart_after_assignment_reuses_sources_and_completes_each_call_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `reuse_freezes_only_latest_question_without_replacement_answers_and_exports`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `revote_wire_shapes_preserve_valid_whitespace_and_flag_invalid_cycles`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `stop_fences_all_survey_work_and_clear_removes_mode_records`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `stop_fences_each_typed_survey_kind_and_clear_is_foreign_key_safe`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/survey_workflows.rs` — `survey_preflight_survives_restart_and_confirmation_dispatches_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `cooldown_credit_is_durable_idempotent_bounded_and_fenced`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `early_provider_timeout_is_not_relabelled_as_the_ten_minute_budget`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `exhausted_entrant_is_published_before_siblings_finish_and_only_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `rejected_entrant_is_published_immediately_with_provider_reason_and_no_retry`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `router_deadlines_scale_and_timeout_forfeits_explain_the_budget`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `spending_stop_does_not_claim_the_tournament_continues`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_deadlines.rs` — `worker_renews_the_same_tournament_lease_beyond_five_minutes`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `ballots_receive_complete_long_entries_and_end_with_strict_json_instructions`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `cancelled_initial_debate_keeps_private_editor_input_without_publishing_it`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `duplicate_accepted_ranking_returns_receipt_without_second_trophy`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `entry_admission_bound_covers_the_question_in_history_and_current_task`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `judge_http_failure_carries_sanitized_provider_status_and_message`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `legacy_v050_judge_tournament_reopens_with_identical_events_and_export`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `peer_below_quorum_is_labelled_as_judge_fallback`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `peer_invalid_and_failed_ballots_are_recorded_and_quorum_survives`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `peer_jury_keeps_eliminated_voters_and_delivers_private_critiques`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `peer_restart_retains_completed_ballots_without_rebilling_and_stop_releases`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `peer_stop_releases_unstarted_votes`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `peer_tied_judge_unavailable_uses_roster_and_records_rule`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `real_router_keeps_the_first_answer_when_reminder_admission_is_refused`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `real_router_keeps_the_first_answer_when_reminder_provider_fails`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `real_router_refreshes_the_deadline_after_a_slow_first_answer`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `real_router_reminds_non_answers_without_lease_stall_and_counts_both_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `six_entrant_tournament_has_k_minus_one_rounds_and_only_one_preceding_result`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_confirm_cancel_and_busy_entrant_queue_are_durable`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_daily_cap_interruption_fails_and_releases_unused_plan_reservation`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_daily_max_refuses_without_dispatch`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_drains_earlier_work_holds_later_input_and_excludes_nonentrants`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_fable_competes_without_judge_substitution_and_oneshot_drives_successors`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_happy_path_is_blind_private_and_exactly_once`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_judge_exhaustion_replays_once_and_preserves_failed_evidence`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_repairs_twice_then_accepts_without_replay`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_restart_during_answering_keeps_completed_slots`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_restart_during_replay_keeps_execution_identity_and_frozen_prompts`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_restart_mid_judging_retains_entries_and_only_one_champion`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_single_forfeit_is_last_with_nullable_score_and_critique`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tournament_workflows.rs` — `tournament_stop_fences_judge_releases_holds_and_clear_removes_trophies`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `complete_blind_tune_reuses_outputs_and_balances_ledger`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `early_ends_and_failures_are_explicit`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `invalid_notes_repair_once_and_skipped_member_keeps_quorum`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `missing_case_is_dropped_consistently_without_discarding_the_pass`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `named_executor_completes_without_proposing_or_mutating`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `named_executor_is_removed_and_stop_fences_work`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `one_shot_default_launcher_drives_tune_to_report`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `preflight_restart_preserves_setup_and_can_confirm_or_stop_without_calls`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `report_commit_is_atomic_and_terminal_restart_makes_no_provider_call`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `restart_keeps_seed_suite_and_accepted_execution_pairs`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `stalled_contest_deadline_diagnostic`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `stop_at_each_paid_phase_fences_results_and_releases_unstarted_reservations`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-core/tests/tune_workflows.rs` — `waiting_for_prior_member_work_survives_restart_and_can_stop`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `cancelled_rematch_keeps_original_final_entries_for_forge`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `dead_end_event_loop_automatically_opens_the_saved_contest_menu`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `every_patch_member_rate_limited_returns_to_failure_menu`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `failed_nancy_retry_recovers_the_committed_admission_without_pending_ui_state`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `failed_offline_contest_has_recovery_menu_and_no_impossible_save_option`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `full_and_short_plan_chains_write_prd_from_saved_context_after_resume`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `offline_debate_rematch_collects_fresh_answers_from_the_same_models`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `offline_each_menu_option_chains_saves_and_uses_fresh_provider_context`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `rate_limited_champion_fails_over_and_guided_chain_saves_prd`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `saved_budget_refusal_offers_a_computed_roster_raise_and_back`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `standalone_native_prd_can_be_revised_and_admitted_intent_survives_resume`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `standalone_scripted_results_can_rematch_and_write_prd_from_canonical_setup`: removed physical sync/concurrent fixture load.
- WEAKENED `crates/squad-tui/tests/now_what_workflows.rs` — `unavailable_free_tournament_judge_is_replaced_in_the_same_round_slot`: removed physical sync/concurrent fixture load.

## Verification boundary

Static source/diff, macro/include consumers, named report mapping, exact gate-log count parsing and empty current-confirmation summary inspected. Clone worktree remains clean. No runtime result was independently reproduced; UNCLEAR attribution evidence remains outstanding as stated. No repository/wiki updates were made, honoring the explicit no-edits/no-push audit scope.
