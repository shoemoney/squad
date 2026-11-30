# Round 4 worker W: mode widget evidence

Implementation head: `f79dc10` on `ux/r4-w-modes` (v0.5.0 base). No production source outside the fourteen assigned widgets changed. Existing tests and snapshots that required the removed placeholders were updated to require their absence. No key handling changed.

## Findings

Every numbered finding was checked against v0.5.0 and addressed in the assigned widget scope. Two details need qualification: the nickname-highlight byte count in finding 2 is safe under the ASCII-only MemberNick contract; the actual score-prefix offsets are wrong because their text contains the multibyte middle dot. The uniform display-width conversion is equivalent for valid nicknames. Also, the wrapper detail in finding 9 was inaccurate: negotiate had no existing word-and-grapheme wrapper in that file; the replacement reuses the shared Markdown wrapper.

Probe replay also has two entry points: normal Session reduction already rejects duplicate event IDs at `session.rs:968` before calling the payload-only projection. No duplicate was reproduced through that normal path. The direct `ProbeView::apply` API did duplicate rows; it now has its own event-ID guard.

All test names below are in `crates/squad-tui/tests/ux_r4_modes.rs`; the corresponding pre-existing widget targets also ran.

| Finding | Result | Commit | Regression tests |
| --- | --- | --- | --- |
| 1 Census | Removed the uncomputed estimate graphic row; the committed report owns the range. Sources show event counts. Height uses the same wrapped paragraph as painting, and an empty-height viewport cannot paint above its origin. | `f64fef7` | `census_has_no_invented_estimate_or_viewport_height`, `census_sources_are_counts_and_height_tracks_wrapping` |
| 2 Debate | Pending requires a completed live round. Finished missing scores are unscored; interrupted scores are cancelled. Missing values use dashes, score fields reserve two cells, offsets use display widths, and the tug bar is omitted when its labels cannot fit. | `bfd1316` | `debate_pending_requires_completed_round_and_live_score_wait`, `debate_missing_scores_are_dashes_and_score_columns_are_padded`, `debate_tug_bar_is_omitted_when_labels_cannot_fit` |
| 3 Grill | Unknown setup uses dashes, unavailable counters are omitted, empty focus/appendix rows are hidden, wire labels use the human helper, a missing current griller does not suppress completion work, and bad answer indices do not drop later valid answers. | `e6c32c7` | `grill_generic_fallback_does_not_invent_typed_facts`, `grill_missing_turn_does_not_suppress_survival_and_bad_answer_does_not_drop_later_answers` |
| 4 Tune | Counts are scoped to the current contest, step and generation. Reporting no longer claims RESULT. | `b0b7f99` | `tune_counts_current_step_and_does_not_claim_result_while_reporting` |
| 5 PRD | Empty headings and nonexistent trees are omitted; unexpected verdicts say unknown; older state versions cannot replace newer state. | `b149146` | `prd_omits_empty_sections_and_ignores_stale_state`, `prd_unknown_decision_is_not_a_rejection` |
| 6 Crosscheck | Audit samples have no invented denominator. Boolean facts use words, status labels use consistent case, acceptance guidance is limited to COMPLETE, the stop rule requires grid/report context, and content uses default body foreground. | `a3fcac5` | `crosscheck_empty_state_has_no_accept_hint_and_body_uses_default_foreground`, `crosscheck_samples_and_stop_facts_use_words` |
| 7 Survey | Graphic placement uses Ratatui's actual wrapped line count. Vote colors use existing Success/Error/Warning roles, labels remain in mono, and banner configuration is cached. | `92916df` | `survey_graphics_follow_real_wrapped_text_at_80_and_40`, `survey_palette_honors_mono_and_light_and_retains_vote_labels` |
| 8 Blow It Up | Empty headings/pending survivors are omitted. Report selection uses the state's report-event order when available, then newest event identity. Header removal uses WHAT SURVIVED. Severity uses existing palette roles. | `334f4dd` | `blow_it_up_has_no_empty_headings_or_pending_survivors`, `blow_it_up_latest_report_and_palette_roles` |
| 9 Negotiate | Narrow and wide layouts split embedded newlines and wrap whole words/graphemes. Empty messages say (no message). PREP requires content. A computed table-count summary preserves compatibility with terminal composition's three-row skip. | `88b91be` | `negotiate_wraps_words_newlines_and_graphemes_in_both_layouts`, `negotiate_empty_messages_and_wide_words_remain_readable` |
| 10 Forecast | Finite endpoints are clamped and ordered; nonfinite bands/markers are omitted. POOLED requires a decoded aggregate. Anonymous estimates get a neutral Estimate label. | `5f5ac6d` | `forecast_bar_handles_reversed_and_nonfinite_ranges`, `forecast_heading_and_actor_are_evidence_based` |
| 11 Probe | The direct committed-view API deduplicates by event ID for explanations, checks and predictions; normal Session replay already has an identity gate. A check precedes its result rows. Missing nodes explicitly mark an incomplete tree. | `daa68b8` | `probe_replay_dedupes_by_event_and_missing_tree_is_explicit`, `probe_check_precedes_its_result_rows` |
| 12 Forge | Unordered accepted ranking submissions are labeled BALLOTS. The fusion verdict line requires an actual judge verdict. The independent terminal-report caller still needs its owner's fix (below). | `8c15068` | `forge_does_not_call_unordered_receipts_ranking_or_show_empty_sections`, `forge_no_judge_means_no_fusion_claim` |
| 13 Readback / Decide | Rewrite headings require changes and identify the artifact's round. Decide omits empty reason rows and absent matrix sections; toggling without a matrix changes no visible result. | `a014e1c`, `f79dc10` | `readback_rewrites_need_changes_and_identify_round`, `decide_has_no_empty_row_or_phantom_matrix_toggle` |

## Width and empty-state checks

`loading_modes_have_visible_content_at_80_columns` covers all fourteen mode views at an 80-column viewport. The additional empty-state repair gives Tune, Forecast, Readback, Forge, PRD, Decide and Negotiate visible loading content instead of an empty projection. Census, Debate, Grill, Crosscheck, Survey and Probe retain visible banners/status content; Blow It Up keeps its title without empty sections.

Long Census and Survey content is tested against actual wrapped paragraph geometry. Census also has a nonzero-origin, zero-height viewport regression that requires every surrounding buffer cell to remain untouched. Survey is rendered at both 80 and 40 columns, including preservation of every text cell before graphics. The old row estimate started its graphic at row 24 where actual wrapping required row 26. Negotiate tests 80/140-column word, newline and joined-emoji behavior. Debate tests score padding, missing values and a narrow tug-bar fallback. The existing widget snapshots cover 32/40/80/120-column layouts where supported. No additional mode-specific prose clipping was found beyond the wrapping/geometry defects above. The shared Markdown, Paragraph and contest painters own the remaining prose wrapping.

## Snapshot changes

- Census: remove the constant Estimate unavailable row; replace empty/raw Sources with event counts; preserve the report's two-space detail indentation and reflow it with the measured Paragraph wrapper. Heights consequently shrink/reflow.
- Debate: pad both score fields to two cells; the 32-column snapshot wraps the tally separator onto its next row. The composed UI snapshots show the same two-cell padding in rounds 1–3 at 140 columns and the visible closing round at 80 columns.
- Grill: humanize state labels and replace GRILL_ROUNDS with Rounds. Runtime snapshots also remove the empty focus row, humanize rounds_complete, and keep the shorter round summary on one line at 40 columns. Human-authored terminal reasons retain their wording.
- Crosscheck: use consistent status case, readable audit facts, no /5 quota, and omit acceptance hints outside COMPLETE. Wrapped rows move accordingly.
- Probe: move each check node ahead of its result rows.

## Verification

- Direct initial baseline: 16 failures and one pass in the first 17 regressions.
- Completed suite against original v0.5.0 implementations: **27 failures / 0 passes**. Two compatibility adapters exposed the new palette-argument test entry points while delegating unchanged to the old implementations; they introduced no fixed behavior. The temporary baseline files and adapters were removed, restoring the fixed files.
- Separate Survey mutations caught both hard-coded colors and the inaccurate wrapped-height estimate.
- Fixed suite: **27 passes / 0 failures**. Existing scoped mode targets passed (50 additional tests in the recorded scoped run).
- Final review extended the Census viewport and Crosscheck label regressions: **25 passes / 2 failures** before those corrections, then **27 passes / 0 failures**. The preliminary workspace run was stopped with exit 130 to apply these corrections; its log is `/tmp/r4w-gate-review-interrupted.log`.
- A completed workspace run reported **2,140 passes / 2 failures**, both expected snapshot mismatches in `grill_runtime` and `ui_composed`. Their five snapshots were reviewed and updated for the exact differences above; both scoped targets then passed (four tests). No production source or assertions changed for that correction. Its log is `/tmp/r4w-gate-snapshot-failures.log`.
- A subsequent run hit the out-of-scope canonical PTY race described below (old ROUNDS value 1 instead of 2); it was stopped after that failure (exit 130). The unchanged isolated test then passed. No CLI source, deadline or assertion was altered. Logs: `/tmp/r4w-gate-canonical-race.log`, `/tmp/r4w-canonical-retry.log`.
- Final serial workspace gate: **exit 0; 2,142 raw Cargo passes, zero failures, four ignored**. The final command ran uninterrupted. Raw totals include the separately printed WAL subprocess success. The command is `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast`, with NO_COLOR, COLORTERM, SQUAD_THEME and COLORFGBG unset, eight Cargo jobs, debug information disabled and serial test execution.

## Real offline app

The app was rebuilt from the final implementation sources and driven through `scripts/offline-room.sh` in private tmux server `r4w`. Census, Debate, Grill, Survey, Negotiate and Forecast completed at both **80×24** and **140×42**. The 80-column room used NO_COLOR; the 140-column room used the light truecolor theme. Each completed mode was inspected, with additional scrollback captures. A second slow-fixture pass inspected in-progress phases at both sizes, including Census sources, Debate unscored rows, Grill rounds and Negotiate turns. Drivers must wait for the Input divider before typing: member names already appear during model resolution, when submitted input can be lost. Only the local deterministic provider was used; no real environment file or paid provider was accessed.

The 140-column room's transcript is narrower than 120 columns because of the roster, so Negotiate correctly stacks its tables there. The wide table path is covered by the existing actual-composition test at 160 columns as well as the new direct 140-column test.

Final and selected live captures are under `round-4-modes/`. Temporary exhaustive capture logs and build/gate logs live under `/tmp/r4w-*` on dev3. This does not establish live-provider behavior or physical-terminal/OSC-background-query behavior.

## Findings for other owners

- `crates/squad-tui/src/ui_fx.rs:575`: CensusEstimateReady still constructs CensusEffect with `None, None`. The widget no longer reserves a misleading estimate rectangle, so this independent effect cannot supply its missing values.
- `crates/squad-tui/src/fx/blow_it_up.rs:7`: the separate severity helper still returns hard-coded red/light-red/yellow/cyan. The widget no longer calls it.
- `crates/squad-core/src/export/forge.rs:63`: verdict_line still claims no fusion beat the best draft for every reason other than fusion_won, including reports without a judge verdict.
- `crates/squad-tui/src/widgets/contest_status.rs:272–279`: the terminal Forge report calls that helper without checking `r.verdict`. This independent terminal path can still show the false fusion claim after the owned live-widget repair.
- `crates/squad-tui/src/composed.rs:884`: Negotiate terminal rendering strips three rows by position. The widget now supplies a computed rehearsal count as its third row; the caller should eventually use an explicit report API instead of a positional skip.
- `crates/squad-tui/src/widgets/contest_status.rs:250–256`: the terminal Forecast report prepends aggregate_text to report_text, which already contains that aggregate. Real offline panes show the pooled result twice.
- `crates/squad-tui/src/ui.rs:420`: the 80-column scrollback footer is clipped after its added End: back to live prefix. The mode prose wraps, but the shared footer ends mid-label.
- `crates/squad-tui/src/widgets/case.rs:87,168`: the independent case card says Judging / awaiting ruling while Debate is still running its turns. A slow-fixture capture shows the owned debate row correctly saying unscored beside that separate case card.
- `crates/squad-tui/src/session.rs:1859–1882`: Probe still enters through apply_payload after the global seen-ID gate at line 968. The new view-local guard protects direct committed application; using it independently in Session would require routing the committed identity through that API. Normal Session replay was already deduplicated.
- `crates/squad-cli/tests/support/canonical_pty_audit.rs:159`: the test submits `/set ROUNDS 2` and immediately reads the database before waiting for the settings acknowledgement. One workspace run observed 1 instead of 2; the prior complete run and the unchanged isolated retry passed. This is a separate pre-acknowledgement synchronization race, not a timeout or a mode-widget regression. It remains outside W's ownership.
