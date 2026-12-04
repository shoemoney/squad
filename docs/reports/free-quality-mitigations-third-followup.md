# Third independent read: follow-up

This supersedes the automatic release-default fallback described in the second follow-up. A pack-less release session and a pack-less intermediate-head session cannot be distinguished by a missing map. Neither is now sent with guessed default text.

## Prompt recovery and saved data

The saved-data schema version remains **27**. There is no migration, new SQL column, or changed saved-data version. New Crosscheck allocations store `crosscheck.prompt:WORK_ID` in the existing `contest_private_maps` table. Its `value.pack` contains the complete manifest, template strings and overrides; `value.inputs` contains the authorized rendering values for that specific work. Repairs add only their retained rejected-output diagnostics. Existing work/event/provenance records are not rewritten. New admissions continue to retain the contest pack as well.

Pending work selects its own stored source and inputs first, then an existing saved contest pack. A legacy custom normalization override can be read from its retained configured file when its modification time predates the saved admission. A missing, newer or unidentified source stops before the provider request. The visible error carries structured options: **Rerun with current prompts (recommended)** with the original command as its draft, or **Leave it; keep the saved work**. The original work fails locally without a provider start or automatic replacement. Rerun creates a new explicitly submitted run; it does not relabel the original work as having used current prompts.

The original byte-equality regression retains its assertions. It now also exercises the per-work source snapshot after removing the contest-level pack. The genuinely map-less custom and intermediate-head fixtures remove both source records: the retained custom file replays exactly, while the ambiguous intermediate head makes no request and offers recovery. This explicitly supersedes the previous blanket claim that missing source proves release-default provenance. Retained-file recovery depends on the original configuration/path and unchanged file; it cannot reconstruct overwritten or lost historical text.

## Disclosures and detection

Tune score sheets, generations and holdout records have additive defaulted `gradeSource: "model"` fields. New score events assign this application disclosure after validation. Legacy JSON projections, including the separate `ContestReport` archive, add the same disclosure. Partial Tune exports label grades provisional and model-graded before the JSON evidence and label the individual structured grades. Scores, promotion and winner selection are unchanged.

Forecast final report events now carry numeric-prose warnings in `data.warnings`, using the same detector and member attribution as the human report. Aggregate and report data also include the evidence qualification. Original accepted revision bodies, probabilities and labels are retained. Warning detection never rejects, repairs or requests another answer.

The numeric grammar now requires an explicit probability-value construction rather than an arbitrary nearby number. It abstains on the report's developer count, version-review, date-review and money-field examples. Source/literal quotes and block quotes are skipped, while a model-owned quoted estimate is retained for detection; mixed source/own-estimate lines have a regression too. It remains a wording heuristic: unquoted source percentages, indirect attribution, nested/unbalanced quotes, other languages, spelled-out values and unfamiliar constructions can remain ambiguous. A missing warning certifies neither compliance nor evidence quality.

## Row-by-row disposition

| Row | Disposition |
|---|---|
| 1 | Retained custom file replay, per-work source/inputs, ambiguous earlier-head no-send recovery, and explicit fresh rerun are tested. Missing source no longer selects release defaults. |
| 2 | Model grading disclosed for score sheets, generations, holdout, report artifacts and legacy separate archives. |
| 3 | Final Forecast JSON derives the same numeric-prose warnings as human output; new application report events persist them. |
| 4 | No-archive Tune export carries both the provisional human label and structured grade source. |
| 5 | Count/date/version/money negative controls and owned quoted probability positive controls added; proximity scanning removed. |
| 6 | Existing exact-message assertions retained; the revised source-evidence boundary and map-less ambiguity are explicit above. |
| 7 | Original source and rendering inputs stored per new work item; contest pack round-trip checks retained. |
| 8 | Existing Forecast screen and Markdown warning/evidence placement retained. |
| 9 | Partial CLI JSON check strengthened to one warning plus exact original body equality. Persisted-event/no-repair assertions retained. |
| 10 | Human Tune result qualification retained; numeric grades are not independently verified. |
| 11 | No active prompt text changed in this follow-up; the three narrow original edits remain. |
| 12 | Rank and Nancy saved-source paths unchanged. |
| 13 | No assertion, cap or deadline removed. New tests failed on the reported defects before fixes. Existing replay equality assertions remain. |
| 14 | Saved-data version remains 27; additive JSON fields and existing-table private records are described above. Old strict readers are not promised to understand new JSON fields. |
| 15 | No price formula, probability pool, grading, promotion, cap or deadline change. The special missing-source refusal terminates locally instead of treating configuration loss as a transport retry. |
| 16 | No Forecast/Tune tool-server mode was added; MCP suite execution is not claimed as a nonexistent mode-specific result route. |
| 17 | Local verification results are recorded below. |

## Verification

Tested code head `90f760cb8` locally with offline fixtures. Formatting, Clippy with `-D warnings` across all targets of the six touched crates, and the TUI, CLI and MCP/data inventory checks passed. Cargo emitted its existing redundant CLI homepage metadata warning.

The full test command selected `squad-agents`, `squad-core`, `squad-cli`, `squad-tui`, `squad-protocol` and `squad-store` with `--offline --no-fail-fast`. It recorded 4,894 passes, four timeouts in the core `tune_workflows` suite, 15 ignored tests and 13 filtered tests across 454 suites. Both known TUI workflow timeout cases passed.

All 13 tests in `cargo test --offline -p squad-core --test tune_workflows` passed on a serial rerun with `RUST_TEST_THREADS=1` and `SQUAD_TEST_TIMEOUT_MULTIPLIER=1`. All Cargo commands used the internal mitigations target directory and at most eight build jobs. The test deadlines stayed the same.
