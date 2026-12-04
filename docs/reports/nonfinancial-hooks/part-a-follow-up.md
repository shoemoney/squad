# Part A follow-up

The comparison uses the five CLI targets `lib`, `paid_scan_intent`, `pty`, `release` and `stage_admission` from the run against `920c14846` in `/tmp/blind-base-cli.log`. That run passed 151 lib, 13 paid-scan, 82 PTY, 21 release and 7 stage tests, with two PTY failures. One is outside the original 38: the enter-only paid small-context chain waited for summary PRD admission. The other is recorded below. `/tmp/blind-base-tui.log` contains the two base guided targets. `/tmp/blind-candidate-cli.log` and `/tmp/blind-candidate-tui.log` record comparison failures. The candidate release build failed, so the original release assertion in the Part A report is the pricing evidence for that row.

Merged the combined base through `cbecda7a7` in `7563ddcc0`. The combined base narrows Enter for repairs through its price-class and priced-admission policy. The ordinary provider recovery menu uses that policy to pick its stable recommendation. Part B, including the whole-chain recommendation and approval policy, stays paused. The Tournament cards are owned by the peers-default lane.

The defect column records behavior or numeric changes that need diagnosis. A passing old base and a failing candidate isolate the regression window. That comparison alone does not isolate individual merges inside the window. Owner notes distinguish Part A from the fresh-input and billing work in the combined branch.

| Original CLI failure | Class | Evidence and owner |
| --- | --- | --- |
| `canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery` | Defect | CLI/TUI input route. Waits for submission acknowledged or export dialog opened. |
| `d_shaped_nancy_quote_continue_is_the_only_stage_approval` | Defect | Part B / billing. The native reserve is 634 cents against 619 expected. The assertion compares raw quote rounding before reaching approval behavior. |
| `every_stage_second_review_is_forward_only_with_correlated_prior_approval` | Defect | Part B / billing. Resumed=false Tune with prior approval produced an approving ContestConfirm. The original fixture actually set a $20 threshold, so that assertion alone did not establish an above-threshold approval. Retained the original assertion that only explicit Y approves here. This is a release blocker. |
| `failed_reply_401_changes_key_returns_to_same_work_and_retries_at_both_sizes` | Defect | CLI/TUI input route. Waits for replacement key screen. The activation guard has shown the fresh-key Help on this route. |
| `failed_reply_500_retry_model_picker_and_leave_are_real_host_choices_at_both_sizes` | Intended copy/default | `Retry (recommended)` → `q. Leave (recommended)` for this unquoted retry. The ready check can use both the `r. Retry` choice and the recommended Leave line. Press printed `r` for the explicit retry and keep the attempt-count checks. |
| `guided_pty::captured_a_failed_attack_and_shorter_retry_choose_distinct_fallback_then_save_prd_explicit_steps` | Defect | CLI/TUI input route. Waits for captured-demo question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::captured_b_markdown_evidence_completes_saved_prd_explicit_steps` | Defect | CLI/TUI input route. Waits for captured-demo question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::captured_partial_findings_continue_through_patch_to_saved_prd_explicit_steps` | Defect | CLI/TUI input route. Waits for captured-demo question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::exhausted_attack_two_fresh_models_returns_to_saved_fallback_and_finishes_prd_explicit_steps` | Defect | CLI/TUI input route. Waits for captured-demo question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::exhausted_attack_zero_fresh_models_returns_to_saved_fallback_and_finishes_prd_explicit_steps` | Defect | CLI/TUI input route. Waits for captured-demo question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::explicit_steps_8192_paid_roster_repairs_from_first_tournament_and_saves_prd` | Defect | CLI/TUI input route. Waits for brief. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::explicit_steps_chaos_chain_is_the_v090_release_bar` | Defect | CLI/TUI input route. Waits for question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::explicit_steps_guided_chain_saves_prd_reads_and_leaves` | Defect | CLI/TUI input route. Waits for question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::explicit_steps_paid_small_context_chaos_chain_saves_prd` | Defect | CLI/TUI input route. Waits for question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::five_member_patch_failover_exhausts_four_bindings_then_saves_prd_explicit_steps` | Defect | CLI/TUI input route. Waits for five-member question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::guided_and_expert_pty_chain_from_start_to_result_and_back` | Defect | CLI/TUI input route. Waits for saved tournament decision. |
| `guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume` | Defect | CLI/TUI input route. Waits for saved tournament has PRD option. |
| `guided_pty::guided_pty_each_door_starts_a_real_offline_contest` | Defect | CLI/TUI input route. Waits for contest admitted. |
| `guided_pty::native_paid_preflight_control_enter_never_starts_work` | Base | Both runs reached the discard-unsaved-draft confirmation and waited for the process to exit. The merged branch has the corrected teardown. |
| `guided_pty::patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd` | Defect | CLI/TUI input route. Waits for question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop` | Defect | CLI/TUI input route. Waits for question. The activation guard has shown the fresh-key Help on this route. |
| `guided_pty::resumed_paid_prd_budget_shift_y_approves_once_without_recovery_loop` | Defect | CLI/TUI input route. Waits for question. The activation guard has shown the fresh-key Help on this route. |
| `help_coverage_live_results_and_reader_roundtrip` | Defect | CLI/TUI input route. Waits for result or first whole-chain financial review. |
| `help_coverage_live_topics_and_origin_roundtrip` | Defect | CLI/TUI input route. Waits for mode material. The activation guard has shown the fresh-key Help on this route. |
| `human_preflight_is_printed_and_not_confirmed_when_noninteractive` | Defect | CLI/billing. The tested Census estimate/reserve moved from $0.85/$2.67 to $0.92/$2.83 in the original run. Preserve the numeric assertion while verifying the reservation inputs. |
| `native_modified_enter_preserves_quote_and_zero_attempts_120x36` | Defect | CLI/TUI teardown after the explicit approval. Waits for idle controls after stopped work. The screen shows the saved partial result and `Ctrl+C cancels work or plan; otherwise quits (draft: confirm)`; the waiter looks for `Ctrl+C quit`. The modified-key assertions precede the failing teardown. |
| `native_modified_enter_preserves_quote_and_zero_attempts_80x24` | Defect | CLI/TUI teardown after the explicit approval. Waits for idle controls after stopped work. The screen shows the saved partial result and `Ctrl+C cancels work or plan; otherwise quits (draft: confirm)`; the waiter looks for `Ctrl+C quit`. The modified-key assertions precede the failing teardown. |
| `raw_shorter_plan_enter_only_reviews_120x36` | Defect | CLI/TUI input route. Waits for guided question. The activation guard has shown the fresh-key Help on this route. |
| `raw_shorter_plan_enter_only_reviews_80x24` | Defect | CLI/TUI input route. Waits for guided question. The activation guard has shown the fresh-key Help on this route. |
| `saved_paid_scan_rejects_modified_and_repeat_enter_120x36` | Intended copy/default | `Include paid models for this saved room` → `This saved room uses paid models.` The test owner can match that saved-room sentence before the existing modifier and provider-attempt checks. |
| `saved_paid_scan_rejects_modified_and_repeat_enter_80x24` | Intended copy/default | `Include paid models for this saved room` → `This saved room uses paid models.` The test owner can match that saved-room sentence before the existing modifier and provider-attempt checks. |
| `session_picker_rename_delete_at_both_terminal_sizes` | Defect | CLI/TUI input route. Waits for saved rename. The activation guard has shown the fresh-key Help on this route. The regression fixture batches opening Rename, changing its text, and submitting. |
| `session_switch_then_models_keeps_destination_and_scan_ledger` | Defect | CLI/TUI input route. Waits for destination room with opened store. |
| `startup_picker_back_returns_to_recovery_instead_of_exiting` | Intended copy/default | `Esc Back to change key` → `Esc Back to key / saved session`. The test already checks that Esc actually returns to startup recovery. |
| `wizard::session_c_judge_tests::judge_paging_legend_describes_selected_action` | Intended copy/default | `Enter selected action (model: save; paging: page)` → `Enter use selected (model: save; paging: page)`. The page snapshots also show `FREE $0.00` in place of `FREE $0`. Pagination and Enter assertions passed on the merged branch. |
| `wizard::session_c_judge_tests::judge_recovery_vocabulary_120x36` | Defect | The picker had separate selection and recommendation defaults. Commit `c77aa7b79` selects and recommends a same-class judge, Rescan when there are no fresh candidates, and Back if the visible alternatives would switch class. The current CLI lib run is green. |
| `wizard::session_c_judge_tests::judge_recovery_vocabulary_80x24` | Defect | The picker had separate selection and recommendation defaults. Commit `c77aa7b79` selects and recommends a same-class judge, Rescan when there are no fresh candidates, and Back if the visible alternatives would switch class. The current CLI lib run is green. |
| `wizard_free_path_and_room_picker_work_at_both_sizes` | Defect | CLI/TUI input route. Waits for room model picker. The activation guard has shown the fresh-key Help on this route. |

CLI totals: 1 base, 5 intended copy/default, 32 defect. The product corrections here cover the two judge defaults and their paging copy; the table identifies the still-red input and billing cases.

| Original TUI failure | Class | Evidence and owner |
| --- | --- | --- |
| `guided_footer_80x24` | Intended copy/default | Base passes. Within the existing Enter allowance the old recommendation was `3/t/T Keep chosen models · Run stage by stage (recommended)`. Without an explicit price-class preset the candidate recommends `1/f Free models · $0.00; keep the brief (recommended)`. Selection and approval are independent. Release the snapshot update with the Part B recommendation decision. |
| `guided_safe_highlight_80x24` | Intended copy/default | The candidate highlights `> 4/q Cancel · keep the brief` and places the recommendation on `1/f Free models · $0.00; keep the brief (recommended)`. The base puts the mark on Cancel and also fails a later stale footer assertion, `1/2/3 Choose explicitly` → `1/2 Choose models · Enter Back · 3/t/T Run`. Preserve the prohibited-highlight and Enter checks. |
| `guided_footer_120x36` | Intended copy/default | Base passes. Within the existing Enter allowance the old recommendation was `3/t/T Keep chosen models · Run stage by stage (recommended)`. Without an explicit price-class preset the candidate recommends `1/f Free models · $0.00; keep the brief (recommended)`. Selection and approval are independent. Release the snapshot update with the Part B recommendation decision. |
| `guided_safe_highlight_120x36` | Intended copy/default | The candidate highlights `> 4/q Cancel · keep the brief` and places the recommendation on `1/f Free models · $0.00; keep the brief (recommended)`. The base puts the mark on Cancel and also fails a later stale footer assertion, `1/2/3 Choose explicitly` → `1/2 Choose models · Enter Back · 3/t/T Run`. Preserve the prohibited-highlight and Enter checks. |

TUI totals: 0 same-way baseline failures, 4 intended copy/default, 0 defects in these four first failing assertions. The two money-dependent regressions outside these four remain with Part B.

## Follow-up changes and checks

- `c77aa7b79` scopes the judge default to the judge picker and updates its two paging snapshots. The snapshot diff contains the free amount spelling, spacing and the Enter legend. The focused fixtures cover 80×24 and larger layouts, with one recommendation surviving navigation and Help.
- `f40575318` recognizes the guided input/participant editors and Rename as text focus, keeps a visible guided editor's identity through background acknowledgements, and explains rejected carry-over Enter in the current nonfinancial Help topic. The approval latch and queue checks stay in force. The packaged PTY still reproduces the batched Rename failure and multiple guided menu navigation failures. The new state tests cover editor focus and the exact blocked-choice topic at both sizes.
- `/tmp/blind-resume-cli.log` records the five-target run. CLI lib passed 160 with one ignored fixture. Paid scan passed 7/13, PTY passed 62/87, release passed 20/21, and stage admission passed 5/7. The originally reported native teardown case passed. The existing Tune assertion failed with a $20 threshold. The follow-up uses a genuine above-threshold fixture.
- `/tmp/blind-resume-tui.log` records all four guided copy/default failures and 12 passing recovery review navigation tests. Full-suite logs follow below.
- The inventory generator updated the source hashes for App, ordinary recovery and the merged recovery policy. TUI inventory remains 823 rows and 49 gaps, CLI inventory 844 features, and Help audit 779 source sites against 722 contracts.

## Final verification

- `squad-cli` full suite: 52 test targets, 798 passed, 34 failed and 2 ignored.
- `squad-tui` full suite: 203 test targets, 1,838 passed, 6 failed and 13 ignored.
- Format, workspace Clippy with warnings denied, both inventories and the Help audit passed.
- The full run failed eight targets. CLI: `paid_scan_intent`, `pty`, `release`, `stage_admission`. TUI: `guided_confirmation_limit`, `guided_footer`, `guided_safe_highlight`, `quoted_followup_visibility`. The two new TUI regressions, the judge picker, and all twelve recovery navigation cases passed.
- The approval blocker is in the shared `paid_disclosure::within_limit` seam. It compares the likely estimate to the confirmation threshold and the reserve to session funds. The original Tune fixture shows $4.68 likely and $10.38 at most, then emits a confirming request on plain Enter. It originally used a $20 threshold. The follow-up below reproduces the genuine threshold breach independently at $5. Acceptance of the merged Part B protocol must make the displayed ceiling and the Enter route agree. The original assertions remain in place.

Full command: `cargo test --offline -p squad-cli -p squad-tui --no-fail-fast`. Format and lint commands: `cargo fmt --all --check` and `cargo clippy --offline --workspace --all-targets -- -D warnings`. Logs: `/tmp/blind-resume-full.log` and `/tmp/blind-resume-clippy.log`.

## CLI defect routing

- `canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery` → CLI contract on reek.
- `d_shaped_nancy_quote_continue_is_the_only_stage_approval` → admission/core.
- `every_stage_second_review_is_forward_only_with_correlated_prior_approval` → admission/core (shared ceiling guard corrected in this lane).
- `failed_reply_401_changes_key_returns_to_same_work_and_retries_at_both_sizes` → error messages on mediabox (replacement-key handoff).
- `guided_pty::captured_a_failed_attack_and_shorter_retry_choose_distinct_fallback_then_save_prd_explicit_steps` → CLI contract on reek.
- `guided_pty::captured_b_markdown_evidence_completes_saved_prd_explicit_steps` → CLI contract on reek.
- `guided_pty::captured_partial_findings_continue_through_patch_to_saved_prd_explicit_steps` → CLI contract on reek.
- `guided_pty::exhausted_attack_two_fresh_models_returns_to_saved_fallback_and_finishes_prd_explicit_steps` → CLI contract on reek.
- `guided_pty::exhausted_attack_zero_fresh_models_returns_to_saved_fallback_and_finishes_prd_explicit_steps` → CLI contract on reek.
- `guided_pty::explicit_steps_8192_paid_roster_repairs_from_first_tournament_and_saves_prd` → CLI contract on reek.
- `guided_pty::explicit_steps_chaos_chain_is_the_v090_release_bar` → CLI contract on reek.
- `guided_pty::explicit_steps_guided_chain_saves_prd_reads_and_leaves` → CLI contract on reek.
- `guided_pty::explicit_steps_paid_small_context_chaos_chain_saves_prd` → CLI contract on reek.
- `guided_pty::five_member_patch_failover_exhausts_four_bindings_then_saves_prd_explicit_steps` → CLI contract on reek.
- `guided_pty::guided_and_expert_pty_chain_from_start_to_result_and_back` → CLI contract on reek.
- `guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume` → CLI contract on reek.
- `guided_pty::guided_pty_each_door_starts_a_real_offline_contest` → CLI contract on reek.
- `guided_pty::patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd` → CLI contract on reek.
- `guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop` → CLI contract on reek.
- `guided_pty::resumed_paid_prd_budget_shift_y_approves_once_without_recovery_loop` → CLI contract on reek.
- `help_coverage_live_results_and_reader_roundtrip` → CLI contract on reek.
- `help_coverage_live_topics_and_origin_roundtrip` → CLI contract on reek.
- `human_preflight_is_printed_and_not_confirmed_when_noninteractive` → admission/core.
- `native_modified_enter_preserves_quote_and_zero_attempts_120x36` → CLI contract on reek.
- `native_modified_enter_preserves_quote_and_zero_attempts_80x24` → CLI contract on reek.
- `raw_shorter_plan_enter_only_reviews_120x36` → CLI contract on reek.
- `raw_shorter_plan_enter_only_reviews_80x24` → CLI contract on reek.
- `session_picker_rename_delete_at_both_terminal_sizes` → CLI contract on reek.
- `session_switch_then_models_keeps_destination_and_scan_ledger` → CLI contract on reek.
- `wizard::session_c_judge_tests::judge_recovery_vocabulary_120x36` → CLI contract on reek (picker default corrected in c77aa7b79).
- `wizard::session_c_judge_tests::judge_recovery_vocabulary_80x24` → CLI contract on reek (picker default corrected in c77aa7b79).
- `wizard_free_path_and_room_picker_work_at_both_sizes` → CLI contract on reek.

## Shared ceiling correction

The policy file at trunk `c91f93f7d` matched the policy on this branch before the fix. Frozen preflights and saved quotes now use the shared quote-state branch of `repair_enter_policy`. A matched quote qualifies for Enter only when its reserved ceiling fits the confirmation threshold and available session funds. Existing checks for valid costs, a positive threshold, matched quote authority, known executors and unchanged price class still apply where required. A proven repair can navigate to a fresh review without approving the stale quote.

The correlated CLI fixture now uses $5 wherever prior approval is present, so its negative Enter assertion exercises the ceiling. The two new Tune tests failed at 80×24 and 120×36 on the $4.68 likely / $10.38 ceiling quote with a $5 threshold. They now check Back, labelled Y approval of the same frozen plan, and Enter approval when the ceiling exactly equals the threshold. The existing saved-result regression failed at both sizes on $0.69 likely / $6.19 ceiling at a $2 threshold, then passed. The correlated CLI stage fixture compares its $10.38 ceiling with a $5 threshold and preserves the original Enter/Esc refusal and explicit-Y assertions. It passes both sizes. Existing within-allowance fixtures now use a threshold that covers the same unchanged quote ceiling. No deadline or financial assertion was dropped.

Red logs: `/tmp/blind-tune-red.log` and `/tmp/blind-ceiling-red.log`. Focused logs: `/tmp/blind-ceiling-green.log`, `/tmp/blind-ceiling-focused.log`, `/tmp/blind-ceiling-layouts.log` and `/tmp/blind-stage-green.log`. The TUI inventory retained 823 rows and 49 gaps. Regeneration updated seven App line references and five source hashes. The Help audit retained 779 source sites and 722 contracts.

The full CLI run passed 799 tests, failed 33, and ignored two. The full TUI run passed 1,838 tests, failed eight, and ignored 13. Three of the TUI failures were fixtures still using a $3 threshold as an inside-ceiling case for a $3.5246 quote. After correcting those fixtures, `stage_bound_meaning` passed 2/2 and `way_out_owned` passed 6/6 in a focused rerun. Five pre-existing TUI failures remain in the three deferred guided targets. Both release-blocker tests passed in the full run, plus the correlated CLI stage test. Format and workspace Clippy passed after the final fixture correction. Logs remain at `/tmp/blind-ceiling-full.log`, `/tmp/blind-ceiling-fixtures.log`, and `/tmp/blind-ceiling-final-clippy.log`.
