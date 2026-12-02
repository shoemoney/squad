# Mode B review

## Shared-code handoffs — UI acceptance FAIL

These causes belong to shared code and were left unchanged. A functional journey PASS below does **not** mean these UI defects pass. Frame names identify the exact screen inside the corresponding compressed journey transcript; the linked copies are uncompressed.

| ID | Screen and capture | Cause | Suggested fix |
|---|---|---|---|
| H1 | [Rank result menu](modes-b-evidence/H1-rank-default.txt); also Survey and standalone chain breadcrumbs | `crates/squad-tui/src/now_what.rs` applies the Tournament plan-chain breadcrumb and Blow it up default to Rank/Survey, and prints zero-finding counts for results that did not assess risks. Nancy standalone selects Write the PRD while warning that a failure reason remains. | Use mode/entry-path defaults. Rank and Survey should initially Read; avoid inventing a preceding Tournament. Consider Read before PRD for standalone Nancy with open reasons. Census Read and Blow it up Patch are sensible defaults. Grill also selects Blow it up in both healthy entry paths; initially reading its revised plan would be clearer. |
| H2 | [Read the result, provenance page](modes-b-evidence/H2-reader-provenance.txt); Census also shows historical “waiting for participants” and estimator codes | `now_what.rs` reader feeds the whole saved Markdown, including `<details>` provenance, to the shared Markdown renderer. The appendix is not collapsed. | Keep the ordinary reader before `APPENDIX_HEADING`, with an explicit evidence action. Preserve the full export; label historical states as history rather than live status. |
| H3 | [Rank settled transcript](modes-b-evidence/H3-rank-reason.txt): `ranked` and `Result: ranked`; Blow it up's shared terminal card similarly says `reported` | `widgets/contest_status.rs::terminal_lines` passes through simple terminal tokens; `terminal_report_details` reconstructs Rank's header from `report.reason`, bypassing its readable exporter. | Use the human result description and mode-specific terminal explanation instead of reconstructing raw reasons. The mode-local Rank writer and Blow it up export are fixed in this branch. |
| H4 | [Blow it up room title](modes-b-evidence/H4-room-title.txt): literal triple backticks | `guided.rs` wraps pasted Blow it up material in fences; `crates/squad-protocol/src/followup.rs::room_title` removes @/$ selectors but retains fence markers. | Derive a plain title from material while preserving the exact submitted target. |
| H5 | [Grill standalone picker](modes-b-evidence/H5-grill-pick.txt) | `guided.rs` sends pasted material through shared `QuestionFirst` admission. It becomes a brief for new answers, rather than the plan being reviewed. `widgets/pick.rs` shows eligible names and a placeholder, but has no highlighted/default pick; shared submission requires typed names. | Offer an explicit pasted-plan path and label the question-first path. Give the eligible picker a preselected, labelled option and Enter behavior, while retaining typed-name entry and Esc. The existing path was finished by typing the first eligible name. |
| H6 | [Survey cancelled-result warning](modes-b-evidence/H6-clipped-warning.txt): “Retry failed jobs and r…” | `now_what.rs` applies `widgets/menu.rs::compact_text(first, 120)` to the error before wrapping. The fixed character cut loses part of “retain” and the repair instruction. | Shorten on a word boundary and keep the recovery instruction visible or offer a detail action. |
| H7 | [Census human pause](modes-b-evidence/H7-census-pause.txt): `/continue` instructions, all assignments done, but “Report in progress” | `widgets/contest_status.rs` treats every nonterminal state as `RunOutcome::Running` and renders “Report in progress”; it does not distinguish `WaitingForPlan`. | Render “Waiting for your revision” with `/continue` as the selected action when no provider work remains. Do not imply another report is still running. |
| H8 | [Nancy settled transcript wrapping](modes-b-evidence/H8-prose-wrap.txt): final period on a separate line | `markdown.rs::wrap_lines_policy` uses Unicode word boundaries, which separate trailing punctuation from a word at the right edge. | Keep trailing sentence punctuation with its word in prose wrapping. |
| H9 | [Nancy failed-rewrite reader](modes-b-evidence/H9-partial-json.txt): embedded JSON and internal artifact labels in the main partial document | `crates/squad-core/src/export/result.rs::parts` routes every partial result through the shared `partial` writer before mode-specific writers. Generic JSON cleaning leaves JSON embedded inside an off-task string. | Add typed partial summaries and keep raw diagnostics in the evidence appendix/export. Preserve the critique evidence without showing `negative_nancy.attack` or nested JSON as prose. This is a shared partial-document/reader policy, not a change to Nancy's successful report. |
| H10 | [Unsupported quit command](modes-b-evidence/H10-quit-command.txt) despite `/quit` in mode/result hints | The shared command parser has no `/quit`, while several help/export strings recommend it. It opens a refusal instead of leaving. | Align command handling and hints: implement the intended alias, or consistently advertise idle Ctrl+C. All clean-exit proofs here use the actually displayed Ctrl+C key and assert process exit 0 before resuming. |

| V2 | [Onramp completion timeout](modes-b-evidence/V2-onramp-timeout.txt), `review_cancelled_paid_scan_releases_inflight_holds` | `crates/squad-cli/tests/onramp.rs:832` times out after 5 s with “completion still pending” in the full gate; the unchanged test passes alone. This is the shared startup-scan test; its files are unchanged. | Investigate completion/readiness scheduling under the full suite; retain the cancellation/accounting assertions. The final full gate passes this test; retain the earlier full-suite timing evidence for investigation. |
| V1 | [Palette snapshot output](modes-b-evidence/V1-palette-current.txt), `palette_draws_only_its_own_rectangle_and_snapshot` | The unchanged shared palette snapshot expects “174 more”; this checkout renders “175 more”. Mode-local Grill help tips do not change the palette inventory. | Reconcile the shared help inventory and its snapshot in the shared owner’s change; do not accept this diff as part of a mode review. |

Exact original frame locations: H1: `rank-standalone-80x24-none/024-running.txt`; H2: `rank-standalone-80x24-none/031-key.txt`; H3: `rank-standalone-80x24-none/036-input.txt`; H4: `blow_it_up-standalone-80x24-none/027-input.txt`; H5: `grill-standalone-80x24-none/014-running.txt`; H6: `survey-standalone-80x24-cancel/019-key.txt`; H7: `census-standalone-80x24-none/025-running.txt`; H8: `negative_nancy-standalone-80x24-none/032-input.txt`; H9: `negative_nancy-standalone-80x24-format/021-key.txt`; H10: `quit-command-probe/005-key.txt`.

## Scope, execution, and evidence

Branch base: `c82c3b4a` (the supplied candidate). Source changes are confined to the six modes’ exporters/views/help, their tests/snapshots, the review driver/fixtures, CHANGELOG, and this evidence.

Runtime recordings use `squad-tui/review-state`. The canonical matrix contains 56 journeys from `0db3c904806c8b5583867c2ba152c0d7f192e3c9`, eight Rank rechecks from `82200c1d19620fc9e1b8cf1a55827afbf23fac38`, and eight Survey rechecks from `a15ca87e54ff202aeffff3dd10a1787edbb0a896`. Later writer changes affect only the rechecked mode. The final Census search fix preserves unknown labels and does not change the recorded fixtures’ recognized gap-search/review labels; both compact/full exporter tests and the unchanged shared search/copy/quote test verify that fallback. Each index entry records its exact application/provider/driver SHA-256, source pin, and artifact paths. Clean-resume proofs use the Rank build for the other 64 cases and the Survey build for Survey’s eight cases; both preserve the same settled result without starting work.

All 72 canonical journeys completed: six modes, the three additional finished-plan follow-ups, two geometries, and healthy / one-member 429 / one-member bad-format / mid-run Ctrl+C variants. Every fault targets only `fixture/member0`; healthy peers retain their response contracts. Cancellation waits until fixture work is in flight. No model/provider call leaves the private loopback-only namespace. App configuration uses a clean environment, disposable HOME/data, and `--env-file /dev/null`.

The ordinary default choices use Enter. Selecting the requested mode requires navigation. Rank receives criterion + `--` + three items with Ctrl+J newlines. Census's default two passes require one `/continue`. Grill's shared picker requires one typed eligible @name (H5). Follow-ups begin with a completed Tournament, choose the labelled mode action, and accept its preselected admission preview. Each result's default is also opened and backed out before reading.

A PASS means the intended settled state was reached, reading was exercised when offered, `/save` and export were checked, and the session was recovered. A failed author rewrite is reported as Failed with partial evidence, not treated as a successful revision. Cancelling Survey/Census before useful output correctly offers no partial result: reading/saving are unavailable, export and recovery remain available. Their absence is not reported as a successful saved result.

The initial recorder used unsupported `/quit`; that recording bug was corrected before all canonical journeys were rerun. Each canonical journey uses idle Ctrl+C and asserts process exit **0** before resuming. Supplemental proofs reopen **every original session**, verify its expected result headline, quit cleanly, and reopen again. All 72 retain the settled result/recovery menu, with **zero streaming work requests** during supplemental resume. Those proofs are separate artifacts, not inferred from a redraw.

Evidence: **3,445 main text captures + 360 clean quit/resume captures**. [Index](modes-b-evidence/index.json), [format and replay instructions](modes-b-evidence/README.md), and [screen-content audit](modes-b-evidence/screen-audit.json). Every live main-journey capture has a way-out hint; no empty screen or fixture identity sentinel appeared in the main journeys. The audit found 11 raw-JSON screens, all Nancy partial readers (H9), plus provenance UUIDs/fences (H2/H4). Key-by-key and waiting captures retain every distinct observed pane; the 120 ms polling interval is not a claim to capture every animation paint.

The recorder's early no-result assumption and duplicate `/continue` were corrected. The affected Census rate-limit cases were rerun successfully; the latter initial failures are retained in [recorder-initial-failures.json.gz](modes-b-evidence/recorder-initial-failures.json.gz). No product assertion, timeout, or test was weakened.

## Mode-local fixes and tests

| Fix | Change | Regression evidence |
|---|---|---|
| R1 | Rank compact reports use item names and readable outcomes; heading markers are removed from its own view. Saved documents lead with the order and named explanations; participation/missing-comparison disclosure remains in the main document, and the full comparison audit remains in the appendix/export. | `rank_export.rs`, `rank_saved_result.rs`, `widgets/rank.rs` tests. Original audit assertions are retained/strengthened. Shared-card bypass remains H3. |
| R2 | Census compact view and saved main document omit estimator branch/input IDs; expanded/full audit is retained. Its own terminal view explains wire reasons while preserving ordinary sentence casing; recognized missing phases say gap search/review, and unknown labels remain unchanged for literal search. | `census_export.rs` compact/full/saved-body assertions; `widgets/census.rs` terminal test. |
| R3 | Nancy compact revision dispositions use human finding numbers instead of R1-style wire identifiers, keeping each finding title once; its own terminal view explains reasons and stops saying to wait after failure. | New `negative_nancy_workflows.rs` compact-vs-full evidence test; `widgets/negative_nancy.rs` terminal test. |
| R4 | Grill's mode-specific saved writer tolerates the parser dropping an empty appendix heading. The final revised plan leads, question/answer evidence remains in the appendix, and the summary does not claim the plan is proven safe. Help says exactly which @name to type and what follows. | `grill_saved_result.rs` normal and zero-question cases; Grill help contract test. Only the Grill/Rank/Census/Survey functions in the result-writer file changed; shared parsing/partial/reader code did not. |
| R5 | Blow it up's export omits the internal `reported` token and explains failure codes. | Exporter's status regression test. Shared terminal-card reason remains H3. |
| R6 | Survey saved summaries distinguish roster membership from accepted answers/votes, disclose degraded status, and avoid doubled punctuation after a quotation. [Before](modes-b-evidence/R6-survey-before-participation.txt), [corrected degraded document](modes-b-evidence/survey-rate-result.md). | Two `survey_saved_result.rs` regressions and the unchanged Survey saved-artifact golden pass; eight recorded Survey rechecks. |
| F1 | New `modes_b.py`, `modes_b_provider.py`, and `modes_b_resume.py` provide complete state-aware offline journeys, per-member faults, text evidence, and asserted clean quit/resume. Initial prose uses documents rather than isolation-test identity sentinels. | Four Python tests: rate-limit isolation/readiness unaffected, malformed-member vs healthy structured response, readable fixture prose, and exactly one `/continue` while a stale pause remains visible. All 72 executable paths plus 72 clean-resume proofs. |

## rank

| Journey | 80×24 execution | 120×36 execution | Defects fixed | Defects handed off |
|---|---|---|---|---|
| Healthy — guided Build | [PASS](modes-b-evidence/rank-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/rank-standalone-120x36-none.txt.gz) | R1 | H1, H2, H3, H6, H10 |
| One member rate-limited — guided Build | [PASS](modes-b-evidence/rank-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/rank-standalone-120x36-rate.txt.gz) | R1 | H1, H2, H3, H6, H10 |
| One member bad format — guided Build | [PASS](modes-b-evidence/rank-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/rank-standalone-120x36-format.txt.gz) | R1 | H1, H2, H3, H6, H10 |
| Ctrl+C mid-run — guided Build | [PASS](modes-b-evidence/rank-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/rank-standalone-120x36-cancel.txt.gz) | R1 | H1, H2, H3, H6, H10 |

Healthy default: BlowUp. [Representative saved document](modes-b-evidence/rank-saved-result.md). The listed shared UI failures remain open.

## survey

| Journey | 80×24 execution | 120×36 execution | Defects fixed | Defects handed off |
|---|---|---|---|---|
| Healthy — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-none.txt.gz) | R6 | H1, H2, H6, H10 |
| One member rate-limited — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-rate.txt.gz) | R6 | H1, H2, H6, H10 |
| One member bad format — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-format.txt.gz) | R6 | H1, H2, H6, H10 |
| Ctrl+C mid-run — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-cancel.txt.gz) | R6 | H1, H2, H6, H10 |

Healthy default: BlowUp. [Representative saved document](modes-b-evidence/survey-saved-result.md). The listed shared UI failures remain open.

## census

| Journey | 80×24 execution | 120×36 execution | Defects fixed | Defects handed off |
|---|---|---|---|---|
| Healthy — guided Build | [PASS](modes-b-evidence/census-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/census-standalone-120x36-none.txt.gz) | R2 | H1, H2, H6, H7, H10 |
| One member rate-limited — guided Build | [PASS](modes-b-evidence/census-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/census-standalone-120x36-rate.txt.gz) | R2 | H1, H2, H6, H7, H10 |
| One member bad format — guided Build | [PASS](modes-b-evidence/census-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/census-standalone-120x36-format.txt.gz) | R2 | H1, H2, H6, H7, H10 |
| Ctrl+C mid-run — guided Build | [PASS](modes-b-evidence/census-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/census-standalone-120x36-cancel.txt.gz) | R2 | H1, H2, H6, H7, H10 |

Healthy default: Read. [Representative saved document](modes-b-evidence/census-saved-result.md). The listed shared UI failures remain open.

## blow_it_up

| Journey | 80×24 execution | 120×36 execution | Defects fixed | Defects handed off |
|---|---|---|---|---|
| Healthy — Break / pasted material | [PASS](modes-b-evidence/blow_it_up-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/blow_it_up-standalone-120x36-none.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| One member rate-limited — Break / pasted material | [PASS](modes-b-evidence/blow_it_up-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/blow_it_up-standalone-120x36-rate.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| One member bad format — Break / pasted material | [PASS](modes-b-evidence/blow_it_up-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/blow_it_up-standalone-120x36-format.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| Ctrl+C mid-run — Break / pasted material | [PASS](modes-b-evidence/blow_it_up-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/blow_it_up-standalone-120x36-cancel.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| Healthy — finished-plan follow-up | [PASS](modes-b-evidence/blow_it_up-followup-80x24-none.txt.gz) | [PASS](modes-b-evidence/blow_it_up-followup-120x36-none.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| One member rate-limited — finished-plan follow-up | [PASS](modes-b-evidence/blow_it_up-followup-80x24-rate.txt.gz) | [PASS](modes-b-evidence/blow_it_up-followup-120x36-rate.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| One member bad format — finished-plan follow-up | [PASS](modes-b-evidence/blow_it_up-followup-80x24-format.txt.gz) | [PASS](modes-b-evidence/blow_it_up-followup-120x36-format.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |
| Ctrl+C mid-run — finished-plan follow-up | [PASS](modes-b-evidence/blow_it_up-followup-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/blow_it_up-followup-120x36-cancel.txt.gz) | R5 | H1, H2, H3, H4, H6, H10 |

Healthy default: Patch. [Representative saved document](modes-b-evidence/blow_it_up-saved-result.md). The listed shared UI failures remain open.

## negative_nancy

| Journey | 80×24 execution | 120×36 execution | Defects fixed | Defects handed off |
|---|---|---|---|---|
| Healthy — Break / pasted material | [PASS](modes-b-evidence/negative_nancy-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/negative_nancy-standalone-120x36-none.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| One member rate-limited — Break / pasted material | [PASS](modes-b-evidence/negative_nancy-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/negative_nancy-standalone-120x36-rate.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| One member bad format — Break / pasted material | [PASS](modes-b-evidence/negative_nancy-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/negative_nancy-standalone-120x36-format.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| Ctrl+C mid-run — Break / pasted material | [PASS](modes-b-evidence/negative_nancy-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/negative_nancy-standalone-120x36-cancel.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| Healthy — finished-plan follow-up | [PASS](modes-b-evidence/negative_nancy-followup-80x24-none.txt.gz) | [PASS](modes-b-evidence/negative_nancy-followup-120x36-none.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| One member rate-limited — finished-plan follow-up | [PASS](modes-b-evidence/negative_nancy-followup-80x24-rate.txt.gz) | [PASS](modes-b-evidence/negative_nancy-followup-120x36-rate.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| One member bad format — finished-plan follow-up | [PASS](modes-b-evidence/negative_nancy-followup-80x24-format.txt.gz) | [PASS](modes-b-evidence/negative_nancy-followup-120x36-format.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |
| Ctrl+C mid-run — finished-plan follow-up | [PASS](modes-b-evidence/negative_nancy-followup-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/negative_nancy-followup-120x36-cancel.txt.gz) | R3 | H1, H2, H6, H8, H9, H10 |

Healthy default: Prd. [Representative saved document](modes-b-evidence/negative_nancy-saved-result.md). The listed shared UI failures remain open.

## grill

| Journey | 80×24 execution | 120×36 execution | Defects fixed | Defects handed off |
|---|---|---|---|---|
| Healthy — Break / pasted material | [PASS](modes-b-evidence/grill-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/grill-standalone-120x36-none.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| One member rate-limited — Break / pasted material | [PASS](modes-b-evidence/grill-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/grill-standalone-120x36-rate.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| One member bad format — Break / pasted material | [PASS](modes-b-evidence/grill-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/grill-standalone-120x36-format.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| Ctrl+C mid-run — Break / pasted material | [PASS](modes-b-evidence/grill-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/grill-standalone-120x36-cancel.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| Healthy — finished-plan follow-up | [PASS](modes-b-evidence/grill-followup-80x24-none.txt.gz) | [PASS](modes-b-evidence/grill-followup-120x36-none.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| One member rate-limited — finished-plan follow-up | [PASS](modes-b-evidence/grill-followup-80x24-rate.txt.gz) | [PASS](modes-b-evidence/grill-followup-120x36-rate.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| One member bad format — finished-plan follow-up | [PASS](modes-b-evidence/grill-followup-80x24-format.txt.gz) | [PASS](modes-b-evidence/grill-followup-120x36-format.txt.gz) | R4 | H1, H2, H5, H6, H10 |
| Ctrl+C mid-run — finished-plan follow-up | [PASS](modes-b-evidence/grill-followup-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/grill-followup-120x36-cancel.txt.gz) | R4 | H1, H2, H5, H6, H10 |

Healthy default: BlowUp. [Representative saved document](modes-b-evidence/grill-saved-result.md). The listed shared UI failures remain open.

## Validation

Four Python regression tests passed. All mode-local regressions pass, including unchanged Rank/Survey saved-artifact goldens, terminal-state and layout contracts, and reviewed Census/Nancy snapshots. No shared widgets, reader, key handling, layout, help controller, or generic partial renderer were edited.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

`CARGO_TARGET_DIR=/data/cache/targets/modes-b`, `CARGO_BUILD_JOBS=8`; one top-level Cargo build at a time. No timeout multiplier, snapshot auto-accept, ignored-test override, or weakened test was used.

Final gate at `d3dc39c0951c7fb4f48316b472465470d17b1f75`: **FAIL (exit 101), V1 only**. Formatting and strict Clippy passed. Across 400 test targets, **3,051 tests passed, one failed, 16 remained ignored** under the existing test definitions. The only failure is `squad-tui::palette::palette_draws_only_its_own_rectangle_and_snapshot`; the shared expected snapshot remains untouched. [Complete final gate](modes-b-evidence/validation-final-gate.log.gz), [machine-readable receipt](modes-b-evidence/validation-final-gate.json). All mode-local tests, unchanged `m4a_audit`, saved-artifact goldens, and the three previously intermittent timing tests passed in this final gate.

`/data/cache/targets/modes-b` was deleted after every Cargo process in this task finished; absence was verified. Frozen review executables remain outside the Cargo target for evidence replay. UI acceptance still fails on the shared handoffs listed first; successful functional journeys do not clear them.

Gate history: The initial full gate exposed owned regressions, which were fixed and rechecked, plus three shared timing failures and V1. A later complete run found the Census literal-search regression plus onramp and palette failures. The Census fix passed all three exporter tests and all five unchanged `m4a_audit` tests. [Complete pre-fix run](modes-b-evidence/validation-gate-census-search.log.gz), [exporter recheck](modes-b-evidence/validation-census-search-core.log.gz), [search/copy/quote recheck](modes-b-evidence/validation-census-search-tui.log.gz). The intermediate gate was explicitly interrupted (exit 130) for the Survey participation fix and is superseded; it is not a completed pass.

The unchanged shared timing tests pass when rechecked individually: `review_cancelled_paid_scan_releases_inflight_holds` (0.21 s), `hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection` (13.90 s), and `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts` (94.65 s whole-test runtime). Their original timeouts were retained. V1 reproduces deterministically in isolation.

Validation evidence: [initial complete gate](modes-b-evidence/validation-gate.log.gz), [superseded interrupted gate](modes-b-evidence/validation-gate-final.log.gz), [Python regressions](modes-b-evidence/validation-python-tests.log.gz), [mode regressions](modes-b-evidence/validation-owned-recheck.log.gz), [final Census checks](modes-b-evidence/validation-census-final-recheck.log.gz), [Nancy views](modes-b-evidence/validation-nancy-view-recheck.log.gz), [Rank golden](modes-b-evidence/validation-rank-golden-recheck.log.gz), [Rank participation](modes-b-evidence/validation-rank-writer-recheck.log.gz), [Survey regressions](modes-b-evidence/validation-survey-writer-recheck.log.gz), and [Survey golden](modes-b-evidence/validation-survey-golden-recheck.log.gz). Earlier owned-check logs retain intermediate failures; the final gate is the authoritative result.
