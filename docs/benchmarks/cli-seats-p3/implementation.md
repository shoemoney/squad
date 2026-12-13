# Phase 3 implementation report

Branch `feat/cli-seats-p3`, based on `07f0aeb80`. No PR opened. The implementation
was pushed at `685577b60a0aeb6c1072a20de183bd79abeca18e`; the final documentation
commit also contains every attempted pair record.

1. **3.1 — Combine.** Leader plans use seat preflight, supervised CLI dispatch and
   the unchanged combine parser. The real leader smoke saved analysis, audit and
   an Ultimate PRD on Muse. Fake integration checks no paid combine request and
   functional priced recovery through the engine command loop.
2. **3.2 — Attacks/ruling.** Member routes apply to attacks; explicit OpenRouter
   overrides persist. Failed attackers are unanswered. Actual ruling prompts are
   checked after findings exist, before count/spawn. A real seeded-v1 smoke made
   two Muse attacks and a Muse ruling, saving findings and v2. Fakes verify the
   shortening guard, overflow memory, late fit refusal and leader recovery.
3. **3.3 — Failure policies.** `ask`/`fail` suppress paid generation chains.
   `openrouter` prices the own-model bound; `fallbacks` adds member fallback
   models, once per seat. Leader fallback stays on its own model. Policy and own
   model are bound in the approved plan. Tests cover actual dispatch, bounds,
   reload changes, no automatic spend and refused paid model pricing.
4. **3.4 — Estimate split.** CLI later stages can have $0 OpenRouter cost and a
   positive counterfactual. Unknown baselines remain unavailable. Hand arithmetic
   checks the 8,808-character/3,000-token input and later-stage totals. Typed seat
   refusals name the seat, reason and available action.
5. **3.5 — Records.** Optional run fields retain seat metadata, actual OpenRouter
   cost, approved-stage estimates, CLI spawns, paid-policy transitions and turns.
   Each turn records cache read/write tokens when supplied and CLI framing.
   Missing cache information stays null. Supervisor-owned records finish after
   cleanup, including cancellation. Old/no-seat JSON keeps its former shape.
6. **3.6 — Measurement.** Pair 1 starts A; pair 2 starts B. The second arms wait
   strictly more than one hour after the first arms' last pack calls. Every
   attempt is committed, including incomplete runs. Completed writer bundles are
   counted, section-checked and ranked blind by an outside OpenRouter model with
   a per-pair ceiling below $0.10. Full-pipeline comparability is reported
   separately from observed attempted spend and writer-stage spend.

Named verification (under `engine::seats::tests` unless otherwise noted):

| Step | Checkable tests/evidence |
|---|---|
| 3.1 | `phase3_combine_uses_framed_cli_parser_and_no_paid_request`; `phase3_leader_recovery_reprices_the_combine_in_the_engine_loop`; private `leader-smoke` saved Ultimate/analysis/audit |
| 3.2 | `phase3_blow_saves_cli_findings_v2_and_preserves_shortening_guard`; `phase3_failed_attackers_are_unanswered_without_seat_issue_or_ruling`; `phase3_later_attack_respects_off_and_overflow_and_unlisted_models`; `phase3_complete_ruling_input_rechecked_before_spawn`; private `attack-smoke` saved findings/v2 |
| 3.3 | `phase3_member_paid_policy_and_bound_are_once_per_seat`; `phase3_leader_failure_and_policy_bound_use_own_model`; `phase3_retry_and_blow_quotes_hold_routed_paid_bounds_once`; `phase3_requested_unpriced_paid_fallback_refuses_before_any_dispatch`; `phase3_approved_policy_survives_reload_without_gaining_permission` |
| 3.4 | `phase3_fully_routed_later_estimate_is_zero_with_nonzero_counterfactual`; `phase3_estimate_refusal_names_the_seat_and_available_action` |
| 3.5 | `phase3_run_record_roundtrip_preserves_old_json_and_new_measurements`; `phase3_run_estimates_accumulate_approved_stages_only`; `phase3_run_counterfactual_keeps_unknowns_and_uses_weighted_savings`; `phase3_bad_framing_recorded_without_paid_repair`; `openrouter::tests::phase3_cache_usage_preserves_partial_reports_and_distinguishes_missing_from_zero` |
| 3.6 | Both adjacent pair JSON records; `MeasurementGate`'s four Python tests; private blinded review requests/responses and mappings |

Carry-over verification also includes
`doctor::seat_tests::phase3_doctor_recommends_workspace_and_flags_fixes_for_proven_seats`,
`cli_seats::configure::tests::muse_prompt_limit_can_only_lower_the_proven_cap`,
`cli_seats::run::writer_tests::four_muse_seats_at_concurrency_four_all_dispatch`,
and the app's two `phase3_leader_*` recovery/layout tests. Private evidence lives
in `/data/cache/cli-seats/evidence-p3/`; no env file or key is stored there.

All carry-overs:

- Doctor gives unsafe-root and broken-flag repairs for admitted/proven versions;
  it does not prescribe unnecessary re-proof. Eight synthetic role/version/error
  combinations pass.
- Muse prompt overrides can lower, but cannot exceed, 8,192 proven tokens.
- The four-seat test uses slow inventories, distinct synthetic login paths, a
  common counter and a start barrier. Removing the queue fails; restoring it
  passes. The credential guard can no longer hide the missing queue.
- The guide documents serial inventory checks and about 30 seconds of inventory
  wait for the fourth seat, plus pin checks.
- `CallsOff` selects the disabled-call header by type.
- Path entry has one instruction plus one key-hint line.
- Real Muse turns record framing; the missing-marker synthetic fixture records
  `invalid` and triggers no paid repair.

Validation: fmt clean; workspace/all-target Clippy with warnings denied clean;
894 workspace tests passed, zero failed, seven existing skips. Four Python
measurement checks pass. Six no-seat golden tests pass; all eight golden fixture
files are byte-identical to origin/main. Forty leader recovery layouts retain
all choices and Back at 80×24. Native macOS was not run; hosted CI was not inspected.

Important limits/deviations:

- Default-roster Muse combines exceeded the proven limit. The first routed arm
  had a 51,307-token estimated combine input including the answer allowance,
  against 8,192. No truncation, enlarged limit or silent paid fallback was used.
- The first all-OpenRouter arm spent $0.833135 and saved all writers plus the
  Ultimate PRD, then refused the Blow it up hold under the $5 ceiling.
- Real combine and attacks/ruling were therefore proved with separate small
  seeded inputs. This proves the routes, parser and v2 guard; it does not prove
  completion of an all-routed default-roster pipeline.
- The first/second benchmark arms span diagnostic and record fixes. The prompt
  builders and default request bodies remain unchanged, as the goldens verify.
- The first attack smoke passed its v1 through Restore without saving that
  source file. A private note labels the exact helper seed reconstructed after
  the run; it is not presented as an original transport capture.

The [measurement note](README.md) contains the benchmark table, aggregate
measurements and every run's cost/call count. Paid total is $1.7333922; 14 Muse
turns were recorded, with 13 valid and one invalid nonce framing result. All
four default-roster arms stopped; full-run savings remain unverified. The blind
ranking split, and the produced Muse PRDs were longer on this feature task.

Login hash before:
`ba9684aac927ecb3dd258ee319c4d46ac6b3b2a81d6ebaead8573dd23470ed5a`

Login hash after:
`dd2e1223ecc316f9c1a8c9ed9fa4d0ad72ad0f2d843ec09b760d1aa02c8118cf`

Only guarded CLI login write-back was used; no login/logout or manual login-folder
edit occurred. The implementation is ready for owner review on the pushed branch.
Full default-roster pipeline completion under the current limits, native macOS
verification and hosted CI remain unverified.
