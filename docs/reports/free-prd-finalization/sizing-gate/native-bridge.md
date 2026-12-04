# Native bridge merge verification

The tested merge `2899f99b3` includes core head `1f2e7a9dc`. The PRD fixture now uses core's shared atomic ledger assertion. The merged bridge uses the persisted grant deadline without a Nancy-specific adjustment.

The focused core command ran 10 targets with 182 passes and 14 failures. All six previous billing failures passed, including the legacy reopen and export check. All 11 followup recovery properties, all nine context-fit tests, both native ledger controls, and the PRD human-review crash recovery passed.

| Remaining failure | Evidence | Owning lane |
| --- | --- | --- |
| `bass_ackwards_prd_workflows::mixed_prd_quota_resumes_same_seat_while_real_failure_alone_replaces_and_bills_once` | Daily spent was 22,125 micros and reported attempt cost was 45 micros. Both sides reported zero reserved and unknown. The discrepancy is spent, with 22,080 micros unattributed by this comparison. | Native billing/core with PRD fixture reproduction |
| Ten crash recovery tests below | The paid unknown-hold assertion only reads `reservations`. These failures match the prior core bridge report. | Core native recovery and fixture accounting |
| `mode_recovery::tune_recovers_at_every_boundary_without_repeating_an_execution` | The control timed out after 90 seconds with zero calls and no terminal state, matching the core bridge report. | Core Tune workflow |
| `tournament_workflows::peer_restart_retains_completed_ballots_without_rebilling_and_stop_releases` | The possible-charge assertion only reads `reservations` for each unfinished ballot. | Core tournament recovery and fixture accounting |
| `tournament_workflows::tournament_confirm_cancel_and_busy_entrant_queue_are_durable` | The fixture timed out after 15 seconds with entry replies marked `COST_UNKNOWN`. Core reported the same test timeout. | Core tournament and native bridge |
| `help_coverage::checked_in_audit_covers_the_runtime_help_inventory` | Same seven baseline entries and two PRD terminal reasons as the previous comparison. | Help audit and quota recovery |
| `help_coverage::every_starter_runs_to_completion_against_the_offline_fixture` | The `@all $debate tabs or spaces` starter reached the 90-second fixture timeout. The cause beyond that timeout is unconfirmed. | Debate workflow and help fixture |

The hold checks above identify what the fixtures inspect. A zero legacy-reservation sum by itself does not establish whether a durable native hold was lost.

- `mode_recovery::blow_it_up_recovers_at_every_boundary`
- `mode_recovery::decide_recovers_at_every_boundary`
- `mode_recovery::forecast_recovers_at_every_boundary`
- `mode_recovery::debug_recovers_at_every_boundary_and_human_step`
- `mode_recovery::forge_recovers_at_every_boundary`
- `mode_recovery::rank_recovers_at_every_boundary`
- `mode_recovery::negotiate_recovers_at_every_boundary`
- `mode_recovery::readback_recovers_at_every_boundary_and_human_step`
- `mode_recovery::prd_recovers_at_every_boundary`
- `mode_recovery::trace_recovers_at_every_boundary`

The focused TUI comparison passed 254 tests across seven targets after rerunning the inventory. Two help failures remain. The inventory refresh corrected two generated file references and both inventory tests passed. Zero live requests.

```sh
cargo test --offline -p squad-core --no-fail-fast --test bass_ackwards_prd_workflows --test followup_recovery_property --test native_ledger_support --test context_fit --test mode_recovery --test m6_operational --test negative_nancy_workflows --test room_actions --test router_debates --test tournament_workflows
cargo test --offline -p squad-tui --no-fail-fast --test chain_d --test plan_chains --test now_what --test ux_c_layout --test guided_menus --test e2e_inventory --test help_coverage
cargo test --offline -p squad-tui --test e2e_inventory
cargo test --offline -p squad-agents --lib
cargo fmt --check -p squad-core -p squad-agents -p squad-tui
cargo clippy --offline -p squad-core -p squad-agents -p squad-tui --all-targets -- -D warnings
```

All commands used the shared dev4 Cargo lock, 16 jobs and nice priority 10. Agents library passed all 78 tests. Formatting passed after ordering the merged imports. Strict clippy flagged an unnecessary unwrap in core-owned `crates/squad-core/tests/native_send_member.rs:271`, which matches `1f2e7a9dc`. The credential-prefix scan found zero matches in the verification logs.
