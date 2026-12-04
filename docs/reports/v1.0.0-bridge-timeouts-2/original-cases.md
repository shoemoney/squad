### Timed-out tests

- `actual_inflight_stream_finishes_after_other_call_reaches_daily_max` · 10s · `tests/agents_integration.rs`
- `credentials_and_reasoning_are_absent_from_feed_database_and_enabled_logs` · 10s · `tests/agents_integration.rs`
- `six_and_twelve_members_stream_independently_without_foreign_history` · 10s · `tests/agents_integration.rs`
- `full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work` · 10s · `tests/agents_worker.rs`
- `one_shot_is_explicit_and_ignores_dormant_fifo` · 10s · `tests/agents_worker.rs`
- `recovered_work_keeps_its_concrete_binding_after_alias_resolution_changes` · 10s · `tests/agents_worker.rs`
- `restart_consumes_interrupted_attempt_rejects_stale_grant_and_never_duplicates_replies` · 10s · `tests/agents_worker.rs`
- `duplicate_model_members_keep_separate_scores_across_receipt_replay_and_restart` · 15s · `tests/m5b_debate_audit.rs`
- `final_verdict_waits_for_pending_scoring_and_completes_with_an_unscored_round` · 15s · `tests/m5b_debate_audit.rs`
- `question_first_pick_confirms_frozen_sources_without_calling_provider` · 15s · `tests/m5b_debate_audit.rs`
- `stop_all_fences_pending_scores_and_manual_judge_uses_only_committed_scores` · 15s · `tests/m5b_debate_audit.rs`
- `recovered_admitted_debate_accounts_scores_once_with_low_reasoning_ceiling` · 15s · `tests/m6_debate_recovery.rs`
- `standalone_case_no_wait_recovers_exactly_once_without_reopening_other_work` · 15s · `tests/m6_debate_recovery.rs`
- `unjudged_debate_has_no_score_work_reservation_or_retroactive_scoring` · 15s · `tests/m6_debate_recovery.rs`
- `real_room_daily_max_exact_message_restart_and_raised_max` · 15s · `tests/m6_operational.rs`
- `late_round_scores_keep_recipients_round_identity_payload_and_sequence_order` · 15s · `tests/room_feed.rs`
- `explicit_judge_of_an_unjudged_debate_reuses_turns_and_missing_debates_are_rejected` · 15s · `tests/room_judge.rs`
- `ruling_followups_reuse_the_sealed_case_and_unknown_cases_are_not_found` · 15s · `tests/room_judge.rs`
- `standalone_judge_requires_a_quote_and_opens_one_fresh_case_per_question` · 15s · `tests/room_judge.rs`
- `unscored_rounds_never_increment_wins_or_losses_only_the_verdict_does` · 15s · `tests/room_state.rs`
- `tournament_stop_fences_judge_releases_holds_and_clear_removes_trophies` · 15s · `tests/tournament_workflows.rs`
- `captured_turns_hide_scores_until_both_debaters_receive_the_verdict` · 15s · `tests/m5_debate_audit.rs`

### Other failures
