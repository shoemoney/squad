# Mode B review

## Shared-code handoffs — UI acceptance FAIL

These causes belong to shared code and were left unchanged. A functional journey PASS below does **not** mean these UI defects pass. Frame names identify the exact screen inside the corresponding compressed journey transcript; the linked copies are uncompressed.

| ID | Screen and capture | Cause | Suggested fix |
|---|---|---|---|
| H1 | [Rank result menu](modes-b-evidence/H1-rank-default.txt); also Survey and standalone chain breadcrumbs | `squad-tui/src/now_what.rs` applies the Tournament plan-chain breadcrumb and Blow it up default to Rank/Survey. Nancy standalone selects Write the PRD while warning that a failure reason remains. | Use mode/entry-path defaults. Rank and Survey should initially Read; avoid inventing a preceding Tournament. Consider Read before PRD for standalone Nancy with open reasons. Census and Grill Read, and Blow it up Patch, are sensible defaults in the healthy fixtures. |
| H2 | [Read the result, provenance page](modes-b-evidence/H2-reader-provenance.txt); Census also shows historical “waiting for participants” and estimator codes | `now_what.rs` reader feeds the whole saved Markdown, including `<details>` provenance, to the shared Markdown renderer. The appendix is not collapsed. | Keep the ordinary reader before `APPENDIX_HEADING`, with an explicit evidence action. Preserve the full export; label historical states as history rather than live status. |
| H3 | [Rank settled transcript](modes-b-evidence/H3-rank-reason.txt): `ranked` and `Result: ranked`; Blow it up's shared terminal card similarly says `reported` | `widgets/contest_status.rs::terminal_lines` passes through simple terminal tokens; `terminal_report_details` reconstructs Rank's header from `report.reason`, bypassing its readable exporter. | Use the human result description and mode-specific terminal explanation instead of reconstructing raw reasons. The mode-local Rank writer and Blow it up export are fixed in this branch. |
| H4 | [Blow it up room title](modes-b-evidence/H4-room-title.txt): literal triple backticks | `guided.rs` wraps pasted Blow it up material in fences; `squad-protocol/src/followup.rs::room_title` removes @/$ selectors but retains fence markers. | Derive a plain title from material while preserving the exact submitted target. |
| H5 | [Grill standalone picker](modes-b-evidence/H5-grill-pick.txt) | `guided.rs` sends pasted material through shared `QuestionFirst` admission. It becomes a brief for new answers, rather than the plan being reviewed. `widgets/pick.rs` shows eligible names and a placeholder, but has no highlighted/default pick; shared submission requires typed names. | Offer an explicit pasted-plan path and label the question-first path. Give the eligible picker a preselected, labelled option and Enter behavior, while retaining typed-name entry and Esc. The existing path was finished by typing the first eligible name. |
| H6 | [Survey cancelled-result warning](modes-b-evidence/H6-clipped-warning.txt): “Retry failed jobs and r…” | `now_what.rs` applies `widgets/menu.rs::compact_text(first, 120)` to the error before wrapping. The fixed character cut loses part of “retain” and the repair instruction. | Shorten on a word boundary and keep the recovery instruction visible or offer a detail action. |
| H7 | [Census human pause](modes-b-evidence/H7-census-pause.txt): `/continue` instructions, all assignments done, but “Report in progress” | `widgets/contest_status.rs` treats every nonterminal state as `RunOutcome::Running` and renders “Report in progress”; it does not distinguish `WaitingForPlan`. | Render “Waiting for your revision” with `/continue` as the selected action when no provider work remains. Do not imply another report is still running. |
| H8 | [Nancy settled transcript wrapping](modes-b-evidence/H6-prose-wrap.txt): final period on a separate line | `markdown.rs::wrap_lines_policy` uses Unicode word boundaries, which separate trailing punctuation from a word at the right edge. | Keep trailing sentence punctuation with its word in prose wrapping. |
| H9 | [Nancy failed-rewrite reader](modes-b-evidence/H9-partial-json.txt): embedded JSON and internal artifact labels in the main partial document | `squad-core/src/export/result.rs::parts` routes every partial result through the shared `partial` writer before mode-specific writers. Generic JSON cleaning leaves JSON embedded inside an off-task string. | Add typed partial summaries and keep raw diagnostics in the evidence appendix/export. Preserve the critique evidence without showing `negative_nancy.attack` or nested JSON as prose. This is a shared partial-document/reader policy, not a change to Nancy's successful report. |
| H10 | [Unsupported quit command](modes-b-evidence/H10-quit-command.txt) despite `/quit` in mode/result hints | The shared command parser has no `/quit`, while several help/export strings recommend it. It opens a refusal instead of leaving. | Align command handling and hints: implement the intended alias, or consistently advertise idle Ctrl+C. All clean-exit proofs here use the actually displayed Ctrl+C key and assert process exit 0 before resuming. |

Exact original frame locations: H1: `rank-standalone-80x24-none/023-running.txt`; H10: `rank-standalone-80x24-none/045-key.txt`; H2: `rank-standalone-80x24-none/030-key.txt`; H3: `rank-standalone-80x24-none/037-input.txt`; H4: `blow_it_up-standalone-80x24-none/031-input.txt`; H5: `grill-standalone-80x24-none/017-running.txt`; H6: `survey-standalone-80x24-cancel/019-key.txt`; H7: `census-standalone-80x24-none/028-running.txt`; H8: `negative_nancy-standalone-80x24-none/034-input.txt`; H9: `negative_nancy-standalone-80x24-format/025-key.txt`.

## Scope, execution, and evidence

Reviewed runtime source: `c79e53a5d0f7c78a3f3420ad7126a7f6efe39881`, built with `squad-tui/review-state`. Frozen application SHA-256: `2048fc9e73f789e977bcc554998a3c64c4022af0685e60f0aa05c41fb462f3cb`; fixture provider SHA-256: `8a3743672d3d31de9ff59caa2acdf8271808da09a4f2b83d74af319c6305cfb7`.

All 72 final-binary journeys completed: six modes, the three additional finished-plan follow-ups, two geometries, and healthy / one-member 429 / one-member bad-format / mid-run Ctrl+C variants. Every fault targets only `fixture/member0`; healthy peers retain their response contracts. Cancellation waits until fixture work is in flight. No model/provider call leaves the private loopback-only namespace. App configuration uses a clean environment, disposable HOME/data, and `--env-file /dev/null`.

The ordinary default choices use Enter. Selecting the requested mode requires navigation. Rank receives criterion + `--` + three items with Ctrl+J newlines. Census's default two passes require one `/continue`. Grill's shared picker requires one typed eligible @name (H5). Follow-ups begin with a completed Tournament, choose the labelled mode action, and accept its preselected admission preview. Each result's default is also opened and backed out before reading.

A PASS means the intended settled state was reached, reading was exercised when offered, `/save` and export were checked, and the session was recovered. A failed author rewrite is reported as Failed with partial evidence, not treated as a successful revision. Cancelling Survey/Census before useful output correctly offers no partial result: reading/saving are unavailable, export and recovery remain available. Their absence is not reported as a successful saved result.

The initial recorder used unsupported `/quit`, so its first replay proved recovery after restart rather than a clean exit. Supplemental checks reopened **every original session**, used idle Ctrl+C, asserted tmux process exit status **0**, and reopened the same data again. All 72 retained the settled result/recovery menu, with **zero streaming work requests** during resume. Those proofs are separate artifacts, not inferred from a redraw.

Evidence: **3,808 main text captures + 360 clean quit/resume captures**. [Index](modes-b-evidence/index.json), [format and replay instructions](modes-b-evidence/README.md), and [screen-content audit](modes-b-evidence/screen-audit.json). Every capture has a way-out hint; no empty screen or fixture identity sentinel appeared in the main journeys. The audit found 8 raw-JSON screens, all Nancy partial readers (H9), plus provenance UUIDs/fences (H2/H4). Key-by-key and waiting captures retain every distinct observed pane; the 120 ms polling interval is not a claim to capture every animation paint.

The recorder's early no-result assumption and duplicate `/continue` were corrected. The affected Census rate-limit cases were rerun successfully; the latter initial failures are retained in [recorder-initial-failures.json.gz](modes-b-evidence/recorder-initial-failures.json.gz). No product assertion, timeout, or test was weakened.

## Mode-local fixes and tests

| Fix | Change | Regression evidence |
|---|---|---|
| R1 | Rank compact reports use item names and readable outcomes; heading markers are removed from its own view. Saved documents lead with the order and named explanations; full comparison audit remains in the appendix/export. | `rank_export.rs`, `rank_saved_result.rs`, `widgets/rank.rs` tests. Original audit assertions are retained/strengthened. Shared-card bypass remains H3. |
| R2 | Census compact view and saved main document omit estimator branch/input IDs; expanded/full audit is retained. Its own terminal view explains wire reasons. | `census_export.rs` compact/full/saved-body assertions; `widgets/census.rs` terminal test. |
| R3 | Nancy compact revision dispositions name findings instead of R1-style identifiers; its own terminal view explains reasons and stops saying to wait after failure. | New `negative_nancy_workflows.rs` compact-vs-full evidence test; `widgets/negative_nancy.rs` terminal test. |
| R4 | Grill's mode-specific saved writer tolerates the parser dropping an empty appendix heading. The final revised plan leads, question/answer evidence remains in the appendix, and the summary does not claim the plan is proven safe. Help says exactly which @name to type and what follows. | `grill_saved_result.rs` normal and zero-question cases; Grill help contract test. Only the Grill/Rank/Census functions in the result-writer file changed; shared parsing/partial/reader code did not. |
| R5 | Blow it up's export omits the internal `reported` token and explains failure codes. | Exporter's status regression test. Shared terminal-card reason remains H3. |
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
| Healthy — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-none.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-none.txt.gz) | F1 (no mode defect found) | H1, H2, H6, H10 |
| One member rate-limited — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-rate.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-rate.txt.gz) | F1 (no mode defect found) | H1, H2, H6, H10 |
| One member bad format — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-format.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-format.txt.gz) | F1 (no mode defect found) | H1, H2, H6, H10 |
| Ctrl+C mid-run — guided Build | [PASS](modes-b-evidence/survey-standalone-80x24-cancel.txt.gz) | [PASS](modes-b-evidence/survey-standalone-120x36-cancel.txt.gz) | F1 (no mode defect found) | H1, H2, H6, H10 |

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

Four Python regression tests passed. The required workspace gate is recorded separately below once it finishes. No shared widgets, reader, key handling, layout, help controller, or generic partial renderer were edited.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

`CARGO_TARGET_DIR=/data/cache/targets/modes-b`, `CARGO_BUILD_JOBS=8`; one top-level Cargo build at a time. No timeout multiplier, snapshot auto-accept, ignored-test override, or weakened test was used.

Gate status: pending completion. The first attempt has one shared onramp five-second timeout; its full `--no-fail-fast` run is still finishing. Final status and target cleanup follow.
