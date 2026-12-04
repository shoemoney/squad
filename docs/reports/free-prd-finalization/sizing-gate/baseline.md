# Core baseline comparison

Each row ran individually at detached `2dd15b7d7` using the shared dev4 Cargo lock, 16 jobs, and `cargo test --offline -p <crate> --test <target> <name> -- --exact`. The original tests were preserved in that checkout.

| Test | Core alone | PRD branch after fixes | Owning lane |
| --- | --- | --- | --- |
| `mode_recovery::blow_it_up_recovers_at_every_boundary` | Pass | Pass | PRD integration |
| `mode_recovery::prd_recovers_at_every_boundary` | Pass | Pass | PRD integration |
| `mode_recovery::prd_recovers_at_every_boundary_and_human_review` | Pass | Pass | PRD integration |
| `chain_d::completed_chain_steps_are_not_preselected_again_but_failed_attempts_are_retryable` | Pass | Pass | PRD integration |
| `chain_d::prd_failure_explains_consensus_and_offers_the_selected_retry` | Pass | Pass | PRD integration |
| `e2e_inventory::every_interactive_source_change_requires_an_inventory_review` | Fail | Pass | TUI release inventory |
| `guided_menus::snapshots_every_screen_size_and_theme` | Pass | Pass | PRD integration |
| `help_coverage::checked_in_audit_covers_the_runtime_help_inventory` | Fail | Fail | Help audit and quota recovery |
| `plan_chains::write_prd_is_present_for_every_mode_and_terminal_state` | Pass | Pass | PRD integration |
| `ux_c_layout::recovery_without_a_plan_only_offers_recovery_and_preserves_auth_repair` | Pass | Pass | PRD integration |
| `context_fit::every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` | Pass | Pass | PRD integration |

The help audit on core alone identified three quota release details and four recovery terminal entries. This branch adds `terminal-call/bass_ackwards_prd/chain_limit_reached` and `terminal-call/bass_ackwards_prd/retained_step_failed`. The help owner needs to classify both in the checked-in help audit and verify the existing recovery copy for each.

The maximum-replay test passed on core alone in 36.80 seconds. The original PRD branch stopped its chain after 100 authorizations. The recovery snapshots on that branch also saw the chain counter advance across a restart.

The replay fixture now fails immediately on STOPPED and uses two request
blocks in its isolated database to retain all four replay and context-bound
assertions. The product still starts with one block. Crash-recovery tests
compare the request count separately for monotonicity and continue checking
the other saved fields for immutability.

The TUI ran 164 passing tests across chain_d, e2e_inventory, guided_menus,
now_what, plan_chains, and ux_c_layout. Formatting and all-target clippy
passed for core and TUI. Zero live requests were used in this round.
