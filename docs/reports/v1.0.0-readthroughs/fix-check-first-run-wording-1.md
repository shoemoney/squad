Verdict: **CHANGES NEEDED**

| Item | Status | Fix location | Proof at 80×24 / 120×36 |
|---|---|---|---|
| 0 Nancy "/ 10 min" vs real 180 s deadline | closed fully | `crates/squad-agents/src/agents/mod.rs:277-284` (cutoff prefix); `crates/squad-tui/src/session.rs:3926-3944`, `3989-4003`, `4044-4055` (wait hint / Help / recorded limits) | `crates/squad-tui/tests/chain_b.rs:602` `nancy_cutoff_and_replacement_reason_are_visible_at_both_sizes` |
| 1 Free quote titled paid + y/Y mismatch | closed fully | `crates/squad-tui/src/paid_disclosure.rs:219-221`, `359-363`, `413-417`, `428-432`; `crates/squad-tui/src/help/bindings.rs:605`; `crates/squad-tui/src/help/content/guided.rs:141-153`; `crates/squad-tui/src/widgets/help.rs:346-363`, `418-431` | `crates/squad-tui/tests/quoted_followup_visibility.rs:481` `free_quote_and_help_name_the_free_run_at_both_sizes` |
| 2 Proven vs Ready | closed fully | `crates/squad-tui/src/wizard.rs:635-644` | `crates/squad-tui/tests/help_coverage.rs:3854` `first_run_picker_scan_and_participant_help_at_both_sizes` |
| 3 Key-save Help omits save route | closed fully | `crates/squad-tui/src/help/content/startup.rs:55-62` | `crates/squad-cli/tests/pty.rs:4697` `first_run_key_and_budget_help_at_both_sizes` |
| 4 Scan Help contradicts itself | closed fully | `crates/squad-tui/src/help/content/startup.rs:129-132`; `crates/squad-tui/src/startup.rs:116-119` | `crates/squad-tui/tests/help_coverage.rs:3854` `first_run_picker_scan_and_participant_help_at_both_sizes` |
| 5 Budget Help stale scope | closed fully | `crates/squad-cli/src/wizard/scan_plan.rs:116-125`; `crates/squad-tui/src/wizard.rs:349-354` | `crates/squad-cli/tests/pty.rs:4697` `first_run_key_and_budget_help_at_both_sizes` |
| 6 Participant preview promise | closed fully | `crates/squad-tui/src/help/content/guided.rs:81-84`; `crates/squad-tui/src/widgets/help.rs:229-232` | `crates/squad-tui/tests/help_coverage.rs:3854` `first_run_picker_scan_and_participant_help_at_both_sizes` |
| 7 Truncated background advice | closed fully | `crates/squad-tui/src/event_loop.rs:21` | `crates/squad-tui/tests/guided_menus.rs:1621` `resumed_compact_start_keeps_idle_exit_and_active_cancel_visible` |
| 8 Retry reason not visible | closed fully | `crates/squad-core/src/router/failover.rs:500-516`; `crates/squad-tui/src/ui.rs:203-206`, `260-266`; `crates/squad-tui/src/session.rs:3848-3859` | `crates/squad-tui/tests/chain_b.rs:602` `nancy_cutoff_and_replacement_reason_are_visible_at_both_sizes` |

**Defects**

- `crates/squad-agents/tests/agents_integration.rs:2600` — `nancy_revision_discloses_the_granted_cutoff_before_streaming` passes `ExecutionPolicy::OrdinaryReply` to `stream_attempt`, which requires `ExecutionPolicy::SingleAttempt`; it will panic at the `unreachable!("attempt policy")` guard before reaching the cutoff assertion. Proposed test: run `cargo test -p squad-agents nancy_revision_discloses_the_granted_cutoff_before_streaming`; it should pass after changing the policy to `ExecutionPolicy::SingleAttempt(DeadlineClass::TournamentEntry { visible_tokens: constants::TOURNAMENT_ENTRY_VISIBLE_TOKENS })` and importing `DeadlineClass`.

**Checks**
- Timer uses the real `grant.deadline`, not a hard-coded number (`agents/mod.rs:278-281`).
- Free/paid wording is driven by actual quote amounts: `free_followup` requires `estimated_usd == 0. && reserved_usd == 0.`, so a $0.01 quote remains paid (`paid_disclosure.rs:219-221`).
- Help now shows `Y` and the parser maps `Y` to the `y` binding, matching both key behaviours (`bindings.rs:605`).
- Monetary labels were not made vaguer; "Session limit: $150.00" and "Paid option only" remain explicit (`scan_plan.rs:116-125`).
- Every decision point retains one recommended option and a back route (Enter/Y within limit, q/Esc back).

unverified

