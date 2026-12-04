# Core baseline comparison

Each row ran individually at detached `2dd15b7d7` using the shared dev4 Cargo lock, 16 jobs, and `cargo test --offline -p <crate> --test <target> <name> -- --exact`. The original tests were preserved in that checkout.

| Test | Core alone | Owning lane |
| --- | --- | --- |
| `mode_recovery::blow_it_up_recovers_at_every_boundary` | Pass | PRD integration |
| `mode_recovery::prd_recovers_at_every_boundary` | Pass | PRD integration |
| `mode_recovery::prd_recovers_at_every_boundary_and_human_review` | Pass | PRD integration |
| `chain_d::completed_chain_steps_are_not_preselected_again_but_failed_attempts_are_retryable` | Pass | PRD integration |
| `chain_d::prd_failure_explains_consensus_and_offers_the_selected_retry` | Pass | PRD integration |
| `e2e_inventory::every_interactive_source_change_requires_an_inventory_review` | Fail | TUI release inventory |
| `guided_menus::snapshots_every_screen_size_and_theme` | Pass | PRD integration |
| `help_coverage::checked_in_audit_covers_the_runtime_help_inventory` | Fail | Help audit and quota recovery |
| `plan_chains::write_prd_is_present_for_every_mode_and_terminal_state` | Pass | PRD integration |
| `ux_c_layout::recovery_without_a_plan_only_offers_recovery_and_preserves_auth_repair` | Pass | PRD integration |
| `context_fit::every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` | Pass | PRD integration |

The help audit on core alone identified three quota release details and four recovery terminal entries. This branch adds `terminal-call/bass_ackwards_prd/chain_limit_reached` and `terminal-call/bass_ackwards_prd/retained_step_failed`. The help owner needs to classify both in the checked-in help audit and verify the existing recovery copy for each.

The maximum-replay test passed on core alone in 36.80 seconds. The original PRD branch stopped its chain after 100 authorizations. The recovery snapshots on that branch also saw the chain counter advance across a restart.
