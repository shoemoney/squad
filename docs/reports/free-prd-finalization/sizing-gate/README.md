# PRD sizing integration

Tested source `5e8230e1426c` incorporates core sizing head `2dd15b7d7`. The request envelope implementation and followup property file match the core owner's versions. The original sizing property passed alone and all 11 followup recovery properties passed in the suite.

All commands used `flock "$HOME/.cache/squad-dev4-cargo.lock" env CARGO_BUILD_JOBS=16 nice -n 10`. The offline full run used four test threads and cleared terminal color overrides.

```sh
cargo test -p squad-core --test followup_recovery_property small_judge_uses_bounded_prd_stages_even_with_larger_members
cargo test --offline -p squad-core -p squad-agents -p squad-tui --no-fail-fast
cargo fmt --check -p squad-core -p squad-agents -p squad-tui
cargo clippy --offline -p squad-core -p squad-agents -p squad-tui --all-targets -- -D warnings
```

Formatting and clippy completed. Across 352 completed test targets, 3,161 passed, 16 failed and 14 were ignored. One additional target was terminated after its final running test stalled. The counts exclude that target.

## Expected billing failures

- `m6_operational::provider_retries_replace_partial_output_and_reconcile_each_paid_attempt`
- `m6_operational::two_rate_limit_rejections_recover_without_manual_retry`
- `negative_nancy_workflows::rate_limit_wait_uses_tournament_deadline_credit_without_extra_attempts`
- `room_actions::regeneration_supersedes_the_reply_and_refuses_ineligible_targets`
- `router_debates::regeneration_supersedes_atomically_and_retry_has_a_fresh_identity`
- `tournament_workflows::legacy_v050_judge_tournament_reopens_with_identical_events_and_export`

## Additional failures

- `mode_recovery::blow_it_up_recovers_at_every_boundary`
- `mode_recovery::prd_recovers_at_every_boundary`
- `mode_recovery::prd_recovers_at_every_boundary_and_human_review`
- `chain_d::completed_chain_steps_are_not_preselected_again_but_failed_attempts_are_retryable`
- `chain_d::prd_failure_explains_consensus_and_offers_the_selected_retry`
- `e2e_inventory::every_interactive_source_change_requires_an_inventory_review`
- `guided_menus::snapshots_every_screen_size_and_theme`
- `help_coverage::checked_in_audit_covers_the_runtime_help_inventory`
- `plan_chains::write_prd_is_present_for_every_mode_and_terminal_state`
- `ux_c_layout::recovery_without_a_plan_only_offers_recovery_and_preserves_auth_repair`

`context_fit::every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` stalled after the persisted chain stopped at 100 of 100 authorized requests. Its loop waits for COMPLETE and checks FAILED. I terminated only that test binary so Cargo could run the remaining targets. The database snapshot and test logs are retained locally.

The three crash recovery assertions observed a changed `chain.limits` counter. Two `chain_d` assertions expected Retry as the selected action and observed Keep. The UI inventory and help audit need review, and the guided menu snapshot differs where it now shows the chain ceiling.

Zero new live requests. The historical total is 83 of 130 free requests and $0. Four verification logs had zero credential prefix matches.
