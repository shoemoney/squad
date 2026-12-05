# Batch25 interrupted gate: per-cause matrix

**Not a completed gate receipt. Words is withdrawn from the main path. No successor has been qualified.**

Frozen source646ceba5613141dca3243d87dd869be44b98c11f combined published0dd4b95f5 with wordsb7e2988c4 and reviewed generated metadata. The exact standard gate began2026-12-04 at13:12:16 UTC. Formatting and strict workspace Clippy passed. The test run was stopped at13:30:38 after the coordinator withdrew words for product repairs; its lock was released for the core owner. The final log contains24 unique observed failures: the24th arrived after the earlier23-name scan and before shutdown. No final test totals or full-green claim can be derived from this interrupted run.

Raw immutable evidence remains on dev3 in `/data/cache/targets/rc09/integration-logs/v1-batch25-gate.log` and `v1-batch25-aborted.json`. Source/history classifications below are verified by the frozen log, test predicates, changing commits and reports. Every repair on this branch has formatting/whitespace checks only; compilation and runtime after adaptation are explicitly UNRUN.

## Causes and intended changes

| Cause | Classification | Words commit / old expectation | Action and retained contract | Test repair |
|---|---|---|---|---|
| W1 | Deliberate wording | 519ae4f88; old snapshot00a41bd7b | Session/day wording; exact reserve/remaining/limit and recovery retained; false exhaustion/reached-code negatives added. | 4aab6530a |
| W2 | Deliberate wording | 519ae4f88; old expectationcaebffcae | MCP session scope plus nonzero microprice; same cap/code/retry/idempotency and zero-provider-call guards. | d247ee181 |
| W3 | Deliberate wording | 519ae4f88 | Keep legacy scan input strings; require translated Session limit, exact original amounts, session/day scope, separate ledgers and actual configuration command; preserve no-paid-call consent checks. | 6c98459eb |
| W4 | Deliberate wording | 95e0b7baf | Default→recommended only; same ready-model count, selection, Back, key-save and free-only provider checks. | 0e913b8b9 |
| W5 | Deliberate wording | b949869da | Recognize displayed [Enter/Y: Run (recommended)] instead of old Confirm footer; same 8192 chain, dispatch guards, saved PRD, replacement coverage and absolute45s deadline. | ee6b33b81 |
| W6 | Deliberate wording | 519ae4f88 (sub-cent producer7f846b64a) | Five core refusal expectations now require session/day scope and original amounts; retain rounding, cap/code, provider, ledger and no-contest checks. Three were observed; two predicted tests never ran. | 305da1a73 |
| D1 | Deliberate approval contract | 55157294d /138f7ee28 | Fixtures previously approved an undrawn quote. Render real production UI at80x24 and120x36; retain exact authority and add undrawn approval rejection. No receipt injection. | 298e4e8c1 |
| D2 | Deliberate approval contract | 1ee7c8516 /affbb73d2 /96eea3328 /012a3fe3a | Keep original $4.68 quote and default $2 confirmation allowance. Preserve Enter/Esc cancellation; explicit Y for native or3/t for guided approves the same exact stage once after real drawing. All19 stage/resume/prior-authority domains retained. | 298e4e8c1 + e94d832f6 |
| P1 | Product regression | 55157294d +138f7ee28 | Per-row bound and These are bounds, not charges were removed, then shared Planned full-attempt bounds heading disappeared. Aggregate full path at most remains but does not label all five stage numbers as upper bounds. Preserve tests; dev2 words owner restores meaningful visible bound labels. | NOT adapted |
| P2 | Product regression | a8327ad51; later layout17783159b | Enter saves (recommended) now pushes the previously fitting3-more-models count across rows at80columns. Captured frame also lacks selected-free summary required later in that test. Preserve counts, rows, full ID, cap and footer assertions; fix product layout. | NOT adapted |
| P3 | Product regression | a4d62f796 | ordinary::ensure reclassifies Patch replies and overrides recovery; same-work-only dismissal leaves predecessor error modal after replacement completion. Preserve chain tests; owner fixes classification/superseded failure handling. Distinct from inherited transcript-focus Enter. | NOT adapted |

Intent references:

- `docs/reports/tui-paid-approval-r2/report.md` sections3 and5 require exact current quote/viewport receipts, explicitly invalidate no-draw approval, and promise complete current/future bound disclosure.
- `docs/reports/tui-blind-c-words/report.md` PF-03 and F1 state the limit-aware Run/Back defaults and that the old recovery exception cannot approve above/no allowance; F9 lines59–66 document recommended Save and visible controls; lines170–179 explicitly describe default→recommended without changing its action.
- `docs/reports/v1.0.0-readthroughs/fix-check-batch-25.md` independently verifies the first two repairs are test-only, not weaker, and that the limit is per saved session AND per local calendar day. Its remaining wording findings belong to the words owner.

## All24 observed failures

None of these24 is labelled a known baseline timeout. The two known all-menu/large-follow-up timeouts were never reached in this run. The approval-fixture cases are deliberate behavioral changes, not merely renamed strings; their downstream single-approval guarantees remain unverified until execution.

| # | Test | Cause | Classification / disposition |
|---|---|---|---|
| 1 | `send::diagnostic_tests::low_spend_reservation_refusal_does_not_claim_cap_was_spent` | W1 | Deliberate wording; test adaptation committed; runtime unverified |
| 2 | `stdio_preconfirmation_still_obeys_the_daily_cap` | W2 | Deliberate wording; test adaptation committed; runtime unverified |
| 3 | `default_picker_caps_answering_models_and_keeps_distinctive_id_suffixes` | P2 | Product regression; product fix required; test unchanged |
| 4 | `every_onramp_state_keeps_warnings_and_controls_at_80_columns` | W3 | Deliberate wording; test adaptation committed; runtime unverified |
| 5 | `blocked_free_setup_paid_choice_opens_fresh_priced_consent_before_paid_calls` | W3 | Deliberate wording; test adaptation committed; runtime unverified |
| 6 | `guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd` | P1 | Product regression; product fix required; test unchanged |
| 7 | `guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves` | P1 | Product regression; product fix required; test unchanged |
| 8 | `guided_pty::guided_and_expert_pty_chain_from_start_to_result_and_back` | P1 | Product regression; product fix required; test unchanged |
| 9 | `guided_pty::guided_and_expert_pty_short_prd_path_survives_quit_and_resume` | P1 | Product regression; product fix required; test unchanged |
| 10 | `guided_pty::five_member_patch_failover_exhausts_four_bindings_then_saves_prd_enter_only` | P3 | Product regression; product fix required; test unchanged |
| 11 | `guided_pty::guided_pty_each_door_starts_a_real_offline_contest` | P1 | Product regression; product fix required; test unchanged |
| 12 | `help_coverage_live_results_and_reader_roundtrip` | P1 | Product regression; product fix required; test unchanged |
| 13 | `guided_pty::patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd` | P1 | Product regression; product fix required; test unchanged |
| 14 | `guided_pty::enter_only_chaos_chain_is_the_v090_release_bar` | P3 | Product regression; product fix required; test unchanged |
| 15 | `guided_pty::enter_only_8192_paid_roster_repairs_from_first_tournament_and_saves_prd` | W5 | Deliberate wording; test adaptation committed; runtime unverified |
| 16 | `guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop` | P1 | Product regression; product fix required; test unchanged |
| 17 | `mixed_free_quota_keeps_the_actual_usable_model_selectable` | W4 | Deliberate wording; test adaptation committed; runtime unverified |
| 18 | `guided_paid_tournament_review_already_approves_its_exact_plan_once` | D2 | Deliberate approval contract; test adaptation committed; runtime unverified |
| 19 | `every_stage_second_review_is_forward_only_with_correlated_prior_approval` | D2 | Deliberate approval contract; test adaptation committed; runtime unverified |
| 20 | `every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices` | D1 | Deliberate approval contract; test adaptation committed; runtime unverified |
| 21 | `d_shaped_nancy_quote_continue_is_the_only_stage_approval` | D1 | Deliberate approval contract; test adaptation committed; runtime unverified |
| 22 | `run08_prices_admit_blow_it_up_under_six_dollars_or_explain_remaining_budget` | W6 | Deliberate wording; test adaptation committed; runtime unverified |
| 23 | `confirmation_rechecks_daily_cap_after_restart` | W6 | Deliberate wording; test adaptation committed; runtime unverified |
| 24 | `daily_max_refuses_before_dispatch` | W6 | Deliberate wording; test adaptation committed; runtime unverified |

## Two additional source-predicted expectations: NOT run

| Test group / test | Cause | Evidence and retained guards |
|---|---|---|
| `squad-core::survey_workflows::daily_max_refuses_survey_before_any_provider_call` | W6 | Reader6fa11b5e4 predicted old today wording. Require exact$0.001000 session remaining/limit and scope; retain DAILY_MAX_REACHED, no provider calls and ledger check. |
| `squad-core::tournament_scoped_stop::over_cap_tournament_is_refused_without_creating_a_contest` | W6 | Reader6fa11b5e4 predicted old today/daily wording. Retain$0.05/$0.050000, expected cost/reservation, fewer-members repair, no active contest and zero persisted contest rows. |

## Execution boundary: what never ran

- Agents and CLI targets were reached, including the failing CLIlib, MCP, onramp, PTY and stage-admission targets. This does not make their failures passing.
- Core execution stopped inside `room_feed`: four tests had printed success, but that target had no final result summary. It is incomplete.
- The29 later core targets listed below did not start (comparison against the prior complete0dd gate target order). This list does not claim a new candidate test enumeration was executed.
- No `squad-protocol`, `squad-store`, `squad-test-support` or `squad-tui` test target started in this gate. Compilation as dependencies is not test execution. In particular, words palette/help/paid-visibility tests, all-menu/large-follow-up workflows, keyboard/help contracts, dead-end and palette-safety targets were not exercised here.
- In particular, neither the `squad-test-support` library test target nor `tests/multiplier.rs::multiplier_is_strict_and_process_local` started. This seventh workspace crate was omitted from the first version of this matrix; its absence is now checked against the frozen Running records, not inferred from dependency compilation.
- The committed `execution-targets.json` lists all183 observed Running records with their original line numbers and the raw log SHA-256. It contains target starts, not passing counts or a complete-run receipt.
- Workspace doctests did not start. The post-gate scripts, fresh CLI artifact suite and four quota diagnostics did not run on646. Earlier0dd receipts qualify only0dd.

```text
tests/room_history.rs
tests/room_judge.rs
tests/room_lifecycle.rs
tests/room_m3_feed_audit.rs
tests/room_requests.rs
tests/room_state.rs
tests/room_support.rs
tests/router_debates.rs
tests/router_fencing.rs
tests/router_store.rs
tests/router_validation.rs
tests/save_result.rs
tests/summary_counts.rs
tests/survey_saved_result.rs
tests/survey_tallies.rs
tests/survey_workflows.rs
tests/tournament_deadlines.rs
tests/tournament_export.rs
tests/tournament_jury.rs
tests/tournament_scoped_stop.rs
tests/tournament_workflows.rs
tests/trace_export.rs
tests/trace_tallies.rs
tests/trace_workflows.rs
tests/tune_export.rs
tests/tune_tallies.rs
tests/tune_workflows.rs
tests/ux_r4_artifacts.rs
tests/verbatim.rs
```

## Product handoff beyond copy adaptations

P1, P2 and P3 are the three regressions already routed to the dev2 words owner. No additional product regression is established by the remaining observed failures: W1–W6 are deliberate wording changes; D1/D2 are deliberate displayed-price and allowance contracts with stale fixtures. This classification does not prove their adapted runtime behavior. Do not change P1/P2/P3 tests to conceal the product defects.

The original7 stage-admission test names remain. Assertions increased61→75; actual UI drawing covers80x24 and120x36. Original prices, default$2 allowance, exact plan/quote/fingerprint and accounting assertions remain, with explicit above-limit approval and negative no-draw/Enter/Esc controls. No deadlines, test domains, caps, prices, provider-count or ledger assertions were removed or relaxed.

First two repair commits predate the later per-message commit-ID rule; their immutable published history is retained and their words provenance is in this matrix. All later cause commits name their words intent IDs. No force-push or source/product change was used.

## Independent follow-up and coverage limits

The second independent read at review commit5cfa14b70 (`fix-check-batch-25-2.md`) clears the adaptations as sound and confirms the same24 primary classifications. It independently recounts61→75 lexical assertion sites and all7 original stage test names. It does not authenticate the dev3 log or establish a repaired runtime pass.

Its real corrections are incorporated here:

- `squad-test-support` is the seventh crate; its library and process-local multiplier test did not run, as now explicitly listed above.
- Row15 has a deliberate footer change but also retains the P1 bound checker. The wording adaptation alone cannot make that whole8192 journey pass; it still requires the product fix.
- Rows18–19 deliberately reject the former positive above-limit Enter behavior. Preserving the money/identity/accounting guards does not mean preserving that old permission; the new contract explicitly forbids it.
- The post-`pending.take()` assertion that the slot is empty does not establish replay/idempotency or duplicate-approval rejection. The test checks the one decision's exact plan identity and no second panel on that path. It does not send a second approval after acknowledgement. No runtime exactly-once proof is claimed.
- The19-kind loop covers fresh/resumed and absent/correlated prior review; its false-prior branch does not inject an adversarial unrelated review. No broader domain is implied. The ten-mode display helper adds visible price tokens while preserving exact request/source/fingerprint checks; it is not a full-screen golden assertion.

Next: dev2 merges the repair branch without copying/editing its adapted tests, repairs P1–P3 red-first, then reports full cross-crate validation. Integrator waits for that new product head before starting any successor gate. Main/trunk remains0dd4b95f5.

Runtime after repair: unverified.

## Gate26 follow-up: saved paid scan consent

Coordinator relay from the words owner's fixed-P1 run exposes a downstream expectation in `patch_cutoff_models_default_preserves_findings_then_nancy_resume_saves_prd`. Cause519ae4f88 deliberately labels the saved paid room's existing paid choice `(recommended)` before `(billed)`; the old adjacent-label predicate never recognized that consent screen. The preserved default keeps the person's saved paid choice; it is not permission for a new price class.

The test now recognizes the consent label and billing marker on the same row, then independently requires that row's recommended marker and selected `> Enter/a` key before Enter. It retains the optional free-first scan path, all recovery uniqueness, readiness/model/roster checks, saved PRD and accounting assertions, and the original deadlines. No product code changes. Gate26 remains pinned without this adaptation; this follow-up's runtime is UNRUN until the successor gate. This is a newly exposed downstream expectation, not a revision of the interrupted gate25's24 observed names.

## Gate26 follow-up: unfunded PRD quote default

Coordinator relay from the fixed-P1 run exposes `resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop` pressing Enter on an unfunded retry quote. Cause1ee7c8516 defines Enter as Run only when the frozen reservation fits remaining funds and the positive confirmation allowance; affbb73d2 wires dispatch and96eea3328 makes its notice agree. Above that bound the selected Back row is intentional. The test must exercise the core budget refusal using the displayed explicit approval key, not demand that Enter bypass the safe default.

The adaptation waits for the actual drawn quote's selected `Enter: Back (recommended)` and same-row `Y Run`, asserts both, then sends uppercase Y. It retains the original $1 session budget, native DAILY_MAX_REACHED and terminal-reason checks, zero work/user-message assertions, free-only readiness scan, roster repair, summary/saved nonpartial PRD and charge assertions. An additional zero-PRD-work check after this explicit attempt proves the core refusal still creates no executable PRD work. No cap, deadline, provider guard or product code changes. Gate26 runs unchanged; this adaptation's compilation/runtime is UNRUN pending the successor gate.

## Gate26 fourth product cause: whole-cent price formatting

`every_followup_mode_distinguishes_authoritative_quote_approval_from_sample_prices` reaches its preserved Patch quote assertion at line890 after the earlier fixture repairs. It requires `Likely $0.34; at most $1.25`; cause138f7ee28 changed human whole-cent amounts to six decimals. The coordinator has explicitly ruled this a **fourth product regression**, not an expectation to adapt. Line890 remains untouched. Other six stage-admission cases pass in this run; the gate continues through all remaining targets.

The owner's new display rule is: whole cents use two decimals; ceilings round up, remainders down and estimates nearest; a nonzero sub-cent amount shows its first two significant digits and never `$0.00`. Machine output retains exact micro-dollars. The words owner will repair formatting together with durable replacement-seat projection after the pinned gates finish. Qualification therefore waits for that newer product head, not just3ba9 plus the two PTY adaptations. Existing six-decimal whole-cent expectations introduced in earlier test adaptations are being inventoried for reconciliation with the eventual formatter fix; none is silently changed during this exploratory gate.

This fourth cause is new gate26 evidence; it does not alter the primary classifications of gate25's24 observed failures. The gate26 `m6_setup` and `ux_r5_install` tests both pass on dev3. Their dev2 failures are the stray-musl-loader host condition, separately routed as an installer product defect, not a words regression or a baseline timing weakness.

## Earlier adaptations requiring reconciliation with the new money format

Read-only inventory on repairbe8d5e1a6 found six whole-cent human-display expectation sites. No test is changed here; reconcile them only when the owner's formatter fix arrives. Line numbers below pin that repair, not a promise that later source lines stay fixed.

| Adapted site | Whole-cent human prices currently forced to six decimals | Cause |
|---|---|---|
| `stage_admission.rs:259`, D-shaped Nancy quote | `$18.840000` remainder; the other two prices are runtime-derived and unclassified | 298e4e8c1 |
| `stage_admission.rs:506`, all19 stage reviews | `$4.680000`, `$10.380000`, `$18.840000` | 298e4e8c1 |
| `stage_admission.rs:611`, guided tournament | Same three amounts | 298e4e8c1 |
| `stage_admission.rs:840`, authoritative follow-up | Same three amounts | 298e4e8c1 |
| `stage_admission.rs:899`, sample Patch quote | `$0.340000`, `$1.250000`, `$18.840000` | 298e4e8c1 |
| `tournament_scoped_stop.rs:175`, over-cap refusal | Human `session limit $0.050000`; six-decimal precision pre-existed the wording adaptation | 305da1a73 |

The five CLI sites call `assert_prices_drawn` at line35, which constructs `format!("${amount:.6}")` after actual UI drawing at80x24/120x36. That shared expectation is the central point to reconcile while preserving all three exact amount checks and display receipts. The unchanged line890 remains the two-decimal product-regression detector.

Separate human sub-cent expectations are MCP line887 `$0.000001` (d247ee181), Probe line841 the same remainder/limit and Survey line664 `$0.001000` (305da1a73). They are not whole-cent findings, but the eventual first-two-significant-digit formatter may require their display expectations to change. Machine JSON prices, exact quote/authority values and microdollar accounting checks retain their original precision. No Cargo, provider calls or runtime verification was performed for this static inventory.

## Gate26 completed exploratory result

Pinned3ba9f3101513da1ca0816c255b40b4192112bb72 completed the exact standard gate, no fail-fast, at2026-12-04T14:46:50.569634Z. Formatting and strict all-target workspace Clippy passed. The full test run returned101: **5,082 top-level passed,4 failed,17 ignored**, across482 targets including all seven doctest groups. Emitted summaries show5,084/6/17 because PTY children repeat two successes and two failures; those are not extra top-level tests. See `gate26.json` and complete `gate26-execution.json`, both pinned to the immutable raw-log SHA.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| agents | 246 | 0 | 0 |
| CLI | 793 | 3 | 2 |
| core | 1,118 | 0 | 0 |
| protocol | 1,191 | 0 | 0 |
| store | 167 | 0 | 1 |
| test-support | 1 | 0 | 0 |
| TUI | 1,566 | 1 | 14 |

The four failing tests are exactly the two PTY follow-ups above, P4 whole-cent price formatting, and the owner's stale `guided_full_price_80x24` snapshot in `guided_visibility::guided_complete_prices_and_controls_share_supported_frames`. Root read and archived the snapshot diff but did not regenerate it; the restored upper-bound heading and rows explain that diff. Its owner refreshes it after the formatter repair.

All29 core targets missed by gate25 and all previously unrun crate/doc groups now completed. Both known long workflow cases passed here with unchanged deadlines and no timeout multiplier. Both installer-contract tests (`m6_setup`, `ux_r5_install`) passed on dev3; dev2's stray musl loader is separately routed. No additional product cause emerged in this run.

This is **not qualification**. The next words head must contain durable replacement-seat projection across reopen/resync and the new money formatter; the two PTY adaptations also need execution in that successor. No trunk push, post-gate scripts, fresh CLI acceptance or live calls were performed on this red exploratory head. The core owner's reserved build turn follows the final release; root has no Cargo queued.

## Reconciliation with formatter9499088a3

The coordinator authorized one literal-only reconciliation after formatter9499088a3 arrived. Human whole-cent expectations now use literal `$18.84`, `$4.68`, `$10.38`, `$0.34`, `$1.25`; the helper checks complete amount tokens so those literals cannot pass by matching a six-decimal prefix. Tournament's human limit is `$0.05`; Survey's sub-cent limit/remainder is `$0.0010`. MCP/Probe one-microdollar expectations stay `$0.000001`. The unchanged line890 remains the original two-decimal quote predicate. No product formatter is called by these tests; machine JSON, numeric ledger, raw authority, caps and deadlines stay unchanged.

For D-shaped Nancy, the literal frame requires estimate `$0.69`, ceiling `$6.19`, remainder `$18.84`, with Run selected/recommended. The three raw values are retained from the native read-only quote, not reconstructed from the rounded ceiling. Independent integer-cent assertions check nearest estimate, upward reservation and downward remainder before checking drawn literals. Exact quote ID/fingerprint/source, no-write/no-provider work before approval, and original native approval/accounting assertions remain.

**Inherited: default row decided on the estimate; changes with `fix/v1.0.0-one-admission`.** This fixture has UI threshold `$2`, estimate `$0.686159` and ceiling displayed `$6.19`; the words formatter deliberately leaves existing `within_limit` policy unchanged. The coordinator explicitly authorizes recording the current Run default here. The admission batch will intentionally flip this test's expected default to Back by comparing the ceiling for every caller; that later change is required repair, not a words regression.

The focused reconciliation run passed27/27 against formatter head e4b763f7e plus b11ce3eeb and the3288fdecc delimiter check. A qualifying workspace gate still waits for the owner's final head and independent clearance.

## Literal reconciliation focused receipt

Focused union2fbd19fa207400f9ae19bd1e50b7242d19c86f9d, built from e4b763f7e plus the test repairs, passed all27 selected tests: stage_admission7, survey_workflows16 and tournament_scoped_stop4, zero failures or ignored cases. Command and exact source/tree are in `money-literals-focused.json`. The final release was2026-12-04T15:11:01.280177Z; no multiplier or deadline change was used. The raw values and all original authority/cap/accounting controls remain, with independent Nancy rounding and complete drawn literal checks at both sizes.

The main reconciliation is b11ce3eeb (cause9499088a3). A one-character strictness follow-up3288fdecc requires `session limit $0.05.` including punctuation, so the old six-decimal prefix cannot satisfy the new expectation. Both commits are included in this green source. No full workspace gate, CI, live call or trunk push is claimed. The reviewed flow-followups lane2a5036e56 is ready to ride with the final words head; all other uncleared lanes remain held.

## Additional human-money expectations, cause9499088a3

The words owner's nonfinal34d3ee24c run exposed additional protected human-display expectations. The catalog fixture runs all four `Probe::ALL` probes; each receipt is `$0.000045`, so the exact sum is `$0.000180` and the literal human display is `$0.00018`. The successful-proof test now requires exactly four calls rather than merely a positive number, plus that full literal usage line. Free known-zero usage is `$0.00`; a reported `$0.000123` is shown as `$0.00012`, while its original numeric `known` value and persisted accounting assertions stay exact. Invalid cost remains unknown with a human known-zero `$0.00`; stop-before-next-call and all fixture cases remain unchanged.

Onboarding and the real-terminal notice now require the complete bound `up to $0.02 per request` and exact rates `$3.00/M` and `$15.00/M`. The fee `$0.018` rounds upward to a true bound; retaining `up to` is mandatory. Other controls, default-roster/version/once-only behavior and zero provider-call assertions remain. No production code, machine metadata, deadlines or budgets changed. These adaptations await focused execution against the named current words head; they do not authorize a qualifying gate.

## Catalog/notice literal focused result

Source12ef213067a275f4fac8eaea11e03184cbcea2e3 combines nonfinal words34d3ee24c and repair881f1ddbc. Focused validation passed73 tests: accessibility60, onboarding12 and the one exact real-terminal default-roster notice case. The other81 PTY tests were filtered, not executed. Final release was16:15:36.234884 UTC. All original ledger/call-count/unknown-charge/no-provider-before-notice assertions remain; proof now additionally requires four calls. `cli-money-focused.json` records the commands and exact source/tree. This is not workspace qualification; the final words head, combined ready flow lane, full gate and coordinator push word remain pending.

## Doctor configuration literals, cause9499088a3

Source review of9499088a3 (message: share conservative readable human money formatting) confirms only the amount changed on doctor's rounds/grill/limit/judge line; the label remains `daily max USD:` even at34d3ee24c/latest21191b11b. The two protected configuration tests now require exact complete lines with `$150.00` and `$12.50`; no session-label change is invented. All existing roster, precedence, paths, error and key-redaction assertions stay.

Doctor's `--json` is a `command.result` envelope containing report text, with no dedicated numeric limit field. Its environment inventory still uses the raw configured number via `daily_max_usd.to_string()`. Both tests now additionally invoke JSON doctor with the same configuration/overrides, require the exact raw effective-value fragments `150` and `12.5` in that inventory, and apply the same stdout/stderr/log secret-absence check. Numeric configuration and machine metadata are not reformatted by this test adaptation. Focused execution remains pending.

## Doctor configuration focused receipt

The complete configuration target passed2/2 on19eeafd413602c8855311de4751a9edb68b29ad9 (words21191b11b plus repair1b40eec76 and reviewed mapping refresh), released16:42:17.735009 UTC. Both human line literals and JSON report text's raw effective150/12.5 checks pass; original precedence, roster, paths and key-redaction guards remain. `doctor-focused.json` pins command/source/log hash. This is focused proof only, not a qualifying gate or permission to push the trunk. Re-run inventory generation against the final words union before qualification.

## Raw catalog receipt lint and Census literal, cause9499088a3

The literal adaptation881f1ddbc left `known` unused because human text no longer interpolates its six-decimal value. The original exact persisted tuple `(1, Some(123), 0)` (or unknown/None) is retained, and a second assertion now compares that raw persisted cost with `known` converted independently to microdollars. Human `$0.00012` must never replace raw123microdollars. No lint suppression or weakened accounting check.

The noninteractive Census preflight now requires the full exact human line `census preflight: 28 model calls; estimate $0.85; reserved $2.67; remaining $150.00`, replacing the old rounded-down reserved-prefix expectation. This follows9499088a3's upward ceiling display. Exit2, confirmation-required guidance, no Accepted and zero provider calls remain unchanged; machine preflight and raw reservation assertions elsewhere are untouched. Focused/lint execution is pending the rehearsal helper turn.

## Tiny paid price token adaptation, cause9499088a3

The paid picker test now requires literal `about $0.000010 per reply` and `Ticked replies: about $0.000010;`, independently retains the raw `reply_prices["paid"] ==0.00001` value and checks every complete currency token has a nonzero digit. This rejects zero-valued tokens of any precision without incorrectly rejecting a nonzero amount merely because it starts `$0.000`. The original paid-model selection and frame remain; no formatter call or product edit. Runtime pending.

## Wrapped price-class disclosure, cause9499088a3

The8192 Enter-only chain's disclosure tracker strips only vertical border glyphs row by row and collapses whitespace for the single full phrase `replacing the paid roster`. It still requires the visible zero-price disclosure, and every original before-save class, Enter/Esc, progress, model/charge and original45-second deadline guard remains. `$0.00` changed the wrap position; no word or action was removed. Other screen predicates are untouched. Runtime pending.

## Correction of the unfunded follow-up renderer wait

Source tracing confirms this is not a formatter-induced new layout or key regression:138f7ee28 introduced `paid_disclosure::render_followup` and the `ui` dispatch for `now_what.confirmation + quoted_cost`. That exact saved-follow-up list path, footer and recommendation logic already exist at3ba9f3101; the separate native `PreflightView` renderer produces the bracketed `Enter: Back` footer. Existing app menu labels/over-limit selection originate in ceaf7ef364. Comparison through21191b11b changes money text, not this renderer choice or key/recommendation policy. My earlier be8d5e1a6 adaptation targeted the wrong preflight surface.

The corrected wait requires the actual saved-follow-up form: selected `> [q] Back` row with `(recommended)`, the `[y] Run this step · Y approves` row and both `Enter Back`/`y Approve` footer controls. It then sends the explicit lowercase`y` from the drawn footer. Original$1 cap, native budget-refusal and no-user-message checks, zero PRD work after the attempted approval, free-only model scans, saved nonpartial result and all other guards/deadlines remain unchanged. It cannot approve through Enter or a hidden quote. No product change; runtime pending.

## Protected CLI focused result and two harness corrections

Source02d6ed8eb / words21191b11b completed16:54:27.278919Z:5passed,2failed,0ignored. Accessibility3, tiny-price1 and8192PTY1 passed. The resumed PRD test reached the fully drawn quote but uppercaseY received Shift and was rejected by `now_what_event` before case folding. The footer advertises lowercase`y`, now sent by repairaa7b49cd3 with all selected-Back/Enter-Back, explicit approval, cap and zero-work guards retained. The contradictory uppercase hint is a product defect routed to the words owner; the coordinator requires future y/Y support and an uppercase regression after its fix. No uppercase runtime success is claimed.

The Census test compared a complete multiline warning to its expected first line. Repair5c8d163 compares exactly `lines().next()` while preserving the fee/participant/plan disclosures and every no-confirmation/no-call assertion. The numerical literal itself matched. These successor repairs have not yet run. Receipt `cli-protected-focused.json` pins the red run; no qualifying gate or trunk push.

## Repaired protected checks verified

Exact source0eda44585 / words21191b11b completed16:58:06.280923Z: both resumed paid-PRD journey and noninteractive Census preflight PASS (2/0/0). Original deadlines and all financial/refusal/no-start guards remain. The PRD runtime proves lowercase y only; uppercase coverage waits for the owner's product fix. Combined with the earlier five independent passes, all seven selected cases have passed, but not on one exact source and not as a full gate. `cli-protected-repair-focused.json` pins this successor check. Final words and qualifying gate remain pending; no trunk push.

## Approval-key product fix and stronger native coverage (preparation)

Owner cause766c61277 accepts lowercase y and Shift+Y on the exact drawn saved quote, rejects Ctrl/Alt combinations and uses `[Y] Run` / `Y Run`. It merged cleanly into this preparation branch; no qualifying gate is claimed. Test1111a92cb shares the complete original resumed-PRD scenario between two separately named PTY tests, each retaining its original deadline. Each sends Ctrl+Y then F1 as an ordered help barrier and requires the durable receipt count remain unchanged; after returning to the same fully drawn quote, its explicit y or Y must add exactly one receipt. The selected Back/Enter Back, $1 cap, native refusal, zero PRD work, free-only model scan and saved-result checks remain. Runtime pending the core owner's full-suite release.

Cause9499088a3 also changes send's human usage cost from `$0.001000` to literal `$0.0010`. Repair468e180bc retains every human privacy and unknown-cost/call guard, and adds exact raw0.001 assertions on both the JSON usage event and total. The earlier explicit f64 factor fix02d6ed8eb is already retained, as is the raw ledger assertion; no duplicate fix is needed.

## Frozen words3abe union and terminal input results

Union87baf07f7 contains trunk0dd, frozenwords3abe094ad, root repair, reviewedflow2a5036e56 and Markdown84e200624. All merges were clean, including Markdown. Regeneration changed exactly three FEATURES source line/anchor locations (all839 IDs/order/statuses retained), and only the markdown.rs TUI source hash; the TUI table stays785 rows/11 honest gaps. No qualifying gate was authorized.

The first six-case run had three passes: real paid-scan Alt+a/modifier/repeat rejection at80×24 and120×36, plus send human `$0.0010` with rawJSON0.001. Three PTY cases failed: two stale selected-row literals (`3/t Continue` vs deliberately advertised `3/t/T Run`, cause5c6f54a09), and the new native fixture. Source-corrected native command uses canonical `@all $tournament` and requires a durable tournament.preflight before testing input.

Diagnostic successorc85ca1947 reproduced a real native Ctrl+Enter defect: zero additional receipts/attempts, but after F1/help the preflight was replaced by a local unsupported-command error. Source tracing shows read_only_allows accepts modified Enter, native approval requires unmodified Enter, then InputEvents translates Ctrl+Enter to editor Submit. The coordinator ruled this a blocking product defect, reopened the words freeze solely for its fix and requires the unchanged return-to-same-quote assertion as acceptance. Do not weaken or delete it.

The two approval tests also exposed an assertion error: Router commits a separate `budget-refresh` receipt after a terminal update. Repair53a240368 counts `producer_identity='me'` for exactly one human approval while ignored keys still require the ALL-receipt count unchanged. On exact53a240368/words3abe, both complete y/Y chains PASS (2/0/0), original deadlines, release18:02:12.288393Z. Each proves digit1, Ctrl+Y and RepeatY add no receipt, the same full quote/selectedBack remains, and y or Shift+Y creates exactly one human approval. Original$1 cap, native refusal, zeroPRDwork, free-only probes and final nonpartial saved PRD guards all remain and pass. These scoped results do not clear native Ctrl+Enter, the full gate, or the trunk push.

## Reopened words acceptance on b7a87a690

Clean union920c14846 merged b7a87a690 without conflicts; FEATURES and TUI inventories remain current. The exact two acceptance tests completed19:04:54.662579Z with two test failures. Native Ctrl+Enter passed every product guard: same exact drawn preflight after help, zero additional receipt, zero attempts. Only teardown failed because it sampled for a quit dialog immediately after Ctrl+C; cancellation had correctly restored the draft. Repair7a142db4c now waits for the drawn discard confirmation before explicit y, retaining every acceptance assertion/key/deadline. Runtime rerun pending.

The paid small-context Enter-only chain passed the initial forecast recovery and whole-chain review, then failed at summary PRD admission after Nancy: Enter on the extractive-summary recovery returned to the result menu with Read selected. The coordinator ruled this a second product defect and routed it to the words owner. The test's Enter keys and `forecast $` wait remain unchanged. Do not use the owner's interim2e24a1230 head or its Enter-to1 adaptation; wait for the next accepted product head. No qualifying gate or trunk push.

Native acceptance rerun on exact6734f8fc0/wordsb7a87a690 PASS1/1/0ignored, original deadline, released19:08:09.063621Z. Genuine tournament.preflight, zero new receipts/zero attempts, same drawn quote after Ctrl+Enter and help roundtrip all pass; preview cancellation restores draft and explicit drawn discard exits with terminal restored. `native-control-enter-acceptance.json` pins this pass. The second Enter-only paid small-context acceptance remains red and untouched pending the owner's next product fix. No qualifying gate or trunk push.

## Pre-main independent review: four integrator repairs

1. `b32ab442d` requires BOTH exactly one additional human receipt and exactly two total receipts. Every new row is enumerated: an Accepted `budget-refresh` and a `me` Rejected with `DAILY_MAX_REACHED`, with no other producer/result allowed. All ignored-key checks still require zero total new receipts.
2. `0bc0a16b6` restores the ORIGINAL `$tournament @all ...` bytes. The parser scans verb and recipient tokens independently; the old order still works. The earlier grammar attribution in c85ca1947 was an unproved inference, now corrected by actual native-preflight execution. The genuine durable-preflight, modified-Enter, zero-receipt/attempt and same-quote guards all remain.
3. `120d49e72` consolidates ten repeated fresh-key, modifier, safe-Enter and visible-price bullets into one behavior entry and adds the zero-width Markdown preservation repair84e200624. No shared admission or schema28 feature is claimed.
4. `c23e239e8` updates README with fresh printed approval, safe review-only navigation/Enter, ignored modified Enter and Markdown preservation. Source version remains0.9.0-beta.1 until tagging.

Exact `c23e239e8` / wordsb7a87a690 focused runtime completed19:20:12.465359Z: all three tests PASS (3/0/0), original deadlines. Both y/Y complete chains verify the exact total receipt delta and both identified receipts; native preflight proves the original command ordering and every acceptance guard. FEATURES839 and TUI785/11gaps checks also pass. `pre-main-review-repairs-focused.json` pins source/command/counts/log hash. This is focused validation only: paid small-context Enter-only remains unchanged/red, no qualifying gate or trunk push is authorized.

## Both final requested acceptances pass on frozen wordsd4a22c4e6

Exact unionb75120a50 contains trunk0dd, wordsd4a22c4e6, all four accepted integrator pre-gate repairs, reviewedflow2a5036e56 and Markdown84e200624. The only merge conflict was CHANGELOG.md: retain the accepted single approval-policy entry and add one distinct same-class/visible-layer recovery entry. No product/source-lock conflicts; FEATURES839 and TUI785/11gaps checks pass.

Both requested PTY acceptances PASS (2/0/0), original deadlines and Enter keys unchanged: native Ctrl+Enter preserves its genuine quote with zero extra receipts/attempts, and the paid small-context Enter-only chain reaches a saved PRD. The `forecast $` wait was not changed. Runtime sourceb75120a50 / wordsd4a22c4e6 released19:25:08.821818Z. `words-d4-acceptance-focused.json` pins source, command, counts and log hash. No qualifying gate is authorized until the coordinator sends go; no trunk push.

The interrupted gate on 33f9e3b2d found one display assertion drift in the captured task tracker PRD replay. Formatter 9499088a3 changed the six-decimal display. The focused probe on cbecda7a7 observed 1,260 raw microdollars and the exact saved line displaying `$0.0013`. The replacement pins the whole line and retains the raw reported sum, unresolved-zero and ledger checks.
