# v0.9.0 chain E: executable recovery defaults

Branch: `fix/v0.9.0-chain-e`. Task base: `fba392fe` from `origin/integration/v0.8.0-rc1`. The single full gate started at `5f14f97e`; its corrections are in `e109a2db`, `a437a911` and `58b0e124` and were checked with focused reruns. This work targets v0.9.0, after the v0.8.0 release from that integration base. No main push, force push, tag, real-provider call, or credential-file read was used.

## Run 10 evidence

Read the complete external report at `/data/Projects/Squad-test-runs/shoe-marketplace-tournament/run-10-2026-12-02-9b8015b5/run-10-report.md`. Inspected its Nancy failure, lost-input preview/refusal, changed-roster refusal, PRD context/default and minimum-member frames, plus the corresponding native state captures. The native paid capture retains nine accepted critiques and a failed revision; the free capture confirms the three-member room before the context refusal. None of the private question, plans, or generated outputs was copied into this repository.

The recorded run established the two Enter loops. The checks below use invented offline material; they do not replay real providers.

## Requested changes

1. **One-member failover.** Eligibility now follows the actual frozen single-assignment step across all modes, rather than a three-mode allowlist. Provider/network errors, timeouts, exhausted format repairs and context failures can replace the model while retaining the logical role and input boundary. Explicit provider cut-offs enter the structured repair/failure path even if the returned prefix parses as JSON. Nancy's revision quote reserves the permitted alternate members. Paid replacements remain inside the admitted reservation; free replacements remain bounded by models already tried. Recent failures on another task lower preference rather than excluding every remaining candidate.

   Replacement state includes PRD per-work validation, Decide per-work validation, Grill/Crosscheck/Survey private input maps, Census frozen inputs, Forge/Forecast/Negotiate input tables, Tune's active job pointer, and Census's unfinished-work journal. Debate, Crosscheck and Survey barriers ignore explicitly replaced history; Probe never revives replaced work. Historical failed work and accounting remain retained. The native fault tests caught and verified these consumer paths, beyond merely queuing an alternate.

2. **Retry material.** The result reads the `SavedFollowup` from its committed admission event before considering volatile UI intent. This preserves a fitting recovery variant, exact plan/finding identities and the selected summary flag. A fresh UI without a pending request reconstructs the same Nancy admission and byte-identical material. Direct Nancy/Blow it up repeats can resolve their stored setup fields; stored follow-up wrappers resolve their committed source rather than parsing the wrapper as a bare question. Missing material produces an explicit refusal with Back selected.

3. **Retry after model changes.** If saved participants are no longer seated, Retry uses the current roster and repairs its leader. A still-valid explicitly selected subset is retained. Retry labels name the members who will run. The resume/roster test checks unchanged material and current participants; the existing native explicit-cohort test continues to require exactly the three members the user selected.

4. **Executable recovery options.** Context alternatives use speculative admission: parser/member minimums, context/output limits and remaining budget are checked together. Invalid choices are displayed disabled with a reason, and their shortcut and Enter cannot dispatch. With PRD's three seats and one small-context model, removing that member is disabled; a fitting extractive summary retains all three and is selected. If no checked execution fits, Back is selected, restores the result menu, and does not immediately reselect the blocked action. A resumed queued save also has an enabled default.

   The generated property covers 192 configurations across PRD, Nancy, Forge and Blow it up, varying room size, context, budget and material size. It produced 158 refusals, 15 working summary defaults and eight disabled PRD minimum violations. Every selected submission changes the source and passes a fresh planner quote within the remaining budget. Other defaults change the decision state. Separate keyboard tests exercise disabled shortcuts/Enter and recovery Back.

5. **First PRD attempt.** Failed completion-criteria and tree seats can use replacements before the barrier evaluates quorum. Judge replacements retain their validation material. The existing no-consensus fallback remains available on that first attempt and discloses criteria not agreed by the squad. The chaos test rejects two tree models, requires successful replacements and checks that there was exactly one PRD contest, a readable final `-prd.md`, and the disclosed no-consensus fallback.

6. **Release bar.** `guided_pty::enter_only_chaos_chain_is_the_v090_release_bar` runs the real CLI at 80×24 against a loopback fixture. It runs with a zero-dollar daily cap and supplies only the required question text; every decision uses Enter. The fixture injects a tournament judge rate limit, an attack member's exhausted bad format, a cut-off Patch, cut-off Nancy critiques, an invalid Nancy rewrite, and context rejections for two PRD tree members. Assertions prove the faults/replacements occurred and read the final saved Markdown. Ctrl+C is process cleanup after the saved result, not a menu decision.

## One-member audit and tests

`every_isolated_single_seat_preserves_material_and_replaces_each_failure_class` enumerates the protocol schema: 73 isolated work kinds × four failure classes = 292 transaction cases with the default feature set. Each checks a fresh work identity, retained role/context/boundary, actual alternate binding, retained failed history, copied per-work inputs and bounded exhaustion. This also covers a normally parallel phase if its frozen assignment set contains just one seat.

The native tests below require accepted replacement output and terminal settlement. The table names fixed single-member phases; conditional single-seat fanout phases are listed afterward.

| Mode | One-member steps | Native fault test (plus the transaction cases above) |
|---|---|---|
| Tournament | `judge.tournament`, including separate jury calls | Enter-only chaos; `unavailable_free_tournament_judge_is_replaced_in_the_same_round_slot` |
| Debate | `judge.round`, `judge` | `singleton_debate` |
| Blow it up | `blow_it_up.rule` | `judge_fallback_and_unruled_findings_both_leave_patch_material`; chaos |
| Negative Nancy | `negative_nancy.revision` | Chaos; `nancy_critique_cutoffs_exhaust_repair_instead_of_becoming_nonanswers`; `failed_nancy_retry_recovers_the_committed_admission_without_pending_ui_state` |
| PRD | `freeze`, `merge`, `revise`, `finalize`, `apply` | Chaos; format-exhaustion chain |
| Grill | `grill.question`, `grill.answer`, `grill.rebuild` | `singleton_grill` |
| Census | `census.merge`, `census.final` | `singleton_census` |
| Crosscheck | `crosscheck.goal`, `crosscheck.normalize`, `crosscheck.rule` | `singleton_crosscheck` |
| Survey | `survey.extract`, `survey.report` | `singleton_survey` |
| Probe | `probe.report` | `singleton_probe` |
| Forge | `forge.judge` | `singleton_forge` |
| Forecast | `forecast.frame`, `forecast.cruxes` | `singleton_forecast` |
| Decide | `decide.shortlist`, `decide.freeze`, `decide.explain` | `singleton_decide` |
| Negotiate | `negotiate.brief`, `negotiate.playbook`; individual move/counter seats when only one table remains | `singleton_negotiate` |
| Readback | `readback.diff`, `readback.rewrite` | `singleton_readback` |
| Debug | `debug.merge`, `debug.select`, `debug.report` | `singleton_debug` |
| Trace | `trace.merge`, `trace.assemble` | `singleton_trace` |
| Rank | `rank.explain` | `singleton_rank` |
| Tune | `tune.freeze`, `tune.score`, individual `tune.execute`; mutation when only one mutator is assigned | `singleton_tune` |

The schema-driven transaction property additionally tests singleton assignments for every member phase: Tune cases/mutate/execute; PRD done/tree/review/must-have; Forge draft/rank/fuse; Forecast estimate/revise; Decide options/criteria/score; Negotiate map/package/move/counter; attack/challenge and Nancy critique; Readback interpret; Debug hypothesize/test; Trace extract/verify; Rank compare; Crosscheck inventory/cell/audit; Survey vote/revote; Census hunt/rate; Probe explain/check/predict. Debate turns are allocated as a pair, and Tournament entrant phases are multi-member; their single judge calls are covered separately. Ordinary Patch is covered by both format/length chain tests and the chaos PTY.

## Validation

The single full gate passed formatting and workspace Clippy, then completed all tests with **2,938 passed, seven failed and 16 ignored** across 396 result suites. Its seven failures and final corrections are recorded below. Focused checks: 15 native per-mode fault tests, the strengthened chaos PTY, the 192-configuration property, fresh-UI Nancy retry, explicit cohort retention, 42 Now what tests, and 13 plan-chain tests. Six failed-result snapshots changed only to show named Retry members and the accurate admitted-material description. No assertion was removed to conceal a failure; the guided-path fixture now contains its real event references and surviving-finding ledger before requiring an enabled default.

Full gate, run once on dev3 with `CARGO_TARGET_DIR=/data/cache/targets/chain-e` and `CARGO_BUILD_JOBS=8`:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The dedicated target directory was removed after all checks; see the cleanup receipt below.

## Wiki provenance

The canonical wiki already had an unmerged `log.md` and unrelated index/page changes. Those were preserved. The durable recovery note, index entry and log entry were committed in an isolated wiki checkout and pushed as `docs/squad-v090-chain-e` (initial `a0a3c80`, final `84ba1cfe`). Both the isolated wiki lint (403 pages) and `/data/wiki/bin/wiki-lint` (404 pages) reported zero errors and warnings. The clean isolated wiki checkout was removed after its final push. No wiki main push was made.

## Full-sweep correction

The one full sweep exposed a compatibility regression in the new cut-off guard: Blow it up and Nancy previously accepted one unambiguous JSON object wrapped in explanatory prose. Sending those modes through the strict JSON parser made three attack-chain tests and one MCP partial-report test fail. The final guard preserves their existing object-extraction contract while rejecting provider `length`; modes that were strict remain strict. A regression test checks wrapped-object acceptance, ambiguous-object rejection, strict-mode rejection of prose, and cut-off rejection. The failed fixtures and assertions are unchanged. Final focused rerun results follow with the gate totals.

Two presentation failures were reproduced on untouched base `fba392fe`: `debugging_view::composed_differential_greys_only_eliminated_rows` exposed Markdown conversion discarding semantic row styles, and `m4a_audit::expanded_input_and_f12_redacted_diagnostics_snapshot_at_both_viewports` retained roster text which the existing complete-row overlay clearing intentionally removes. Markdown conversion now keeps explicitly styled rows separate and preserves their semantic style. The unchanged eliminated/live assertions use an explicit true-color fixture; the two Diagnostics snapshots match that already-tested clearing policy. The rendering assertions remain. A detached baseline checkout was removed after recording this proof.

The seventh failure, `terminal_states::dead_end_every_contest_terminal_outcome_opens_now_what`, expected a suggested retry/review even though its synthetic state supplies no admitted question or saved material. It now requires the suggested action to be disabled with an explanation, Leave to be selected, and the selected default to be enabled for all 19 modes and four terminal outcomes. This strengthens the missing-material requirement; the real-material retry and chain tests still require executable forward progress.

The strengthened zero-dollar chaos run initially caught contradictory fixture accounting: its catalog advertised free models but completion usage still reported a paid cost. The fixture now returns zero usage cost for its three new free scenarios, matching the existing free-scenario policy. Budget admission was not bypassed or increased. The extra Nancy cut-off test also corrected its setup assumption: `@member0` selects the author while all five members critique. It requires two failed critique seats at attempt two, no accepted member0 nonanswer, and all eight other critique seats completed. Nancy's actual one-member revision remains covered by the chaos release bar and the schema-driven replacement cases.

## Final verification and cleanup

All seven original sweep failures are resolved. The complete workspace gate was **not repeated**. Final focused evidence combines the latest successful run of each affected target: **177 distinct tests passed, zero failed**. This includes 22 native attack/chain tests (all 15 per-mode cases), 31 MCP tests, 63 offline-fixture tests, two cut-off/parser unit tests, 57 affected TUI/Markdown tests, the ordinary Enter-only PTY, and the zero-dollar chaos PTY. Final formatting and workspace Clippy both passed again at source head `58b0e124`. The last recheck logged 80 tests, all passing; the other 97 passed in the preceding focused run and were unaffected by the final changes. The original failures and the intermediate focused failures remain recorded, rather than being replaced by a green-only log.

The 192-configuration recovery property and 292 single-seat/failure-class cases passed in the full sweep. The zero-dollar chaos PTY saved its PRD in 12.03 seconds, required actual failed/replaced work and a single PRD contest, and checked the saved document's requirements and disclosed no-consensus fallback.

Evidence:

- [Machine-readable checks and cleanup](validation.json)
- [Single complete gate log](full-gate.log.gz)
- [First focused run, including intermediate failures](focused-first.log.gz)
- [Final focused recheck](focused-final.log.gz)
- [Untouched-base presentation reproduction](baseline-tui.log.gz)

No owned build/test process remained before cleanup. Removed `/data/cache/targets/chain-e` (41,734,024,380 bytes at final removal); verified that the path no longer exists. The earlier baseline-check cache reset also removed 116.8 GiB. The temporary detached baseline checkout was removed. Source and evidence are pushed on `fix/v0.9.0-chain-e`; review/integration can proceed from that branch. No tag or main push was made.

verified
