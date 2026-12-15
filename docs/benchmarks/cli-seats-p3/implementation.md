# Phase 3 review fixes

Branch `feat/cli-seats-p3`. Current raw evidence is exclusively outside the
repository at `/data/cache/cli-seats/evidence-p3-r3/`; historical evidence remains
in `evidence-p3-r2/` and `evidence-p3/`. The [measurement report](README.md)
separates small and default rosters and supersedes the earlier joint-stage
quality judgments. The original records remain archival evidence.

| Finding | Implementation and check |
| --- | --- |
| Q1 | `cli-seats-run` requires `default` or `small`, records the complete roster, and changes routing without changing the selected default members. Capacity choices record mixed routing when OpenRouter takes the Squad Leader and ruling. The idea pair retains its failed late-capacity attempt and used the then-current conservative 16,000-token idea writer allowance to exercise the real up-front OpenRouter choice on a fresh full attempt. Both attempt folders and every cost remain counted. Each new pair has a saved pre-pair Muse usage check; the runner enforces the paid and turn caps and strict washout. See the three default-roster pair records and their raw summaries. |
| Q2 | The committed quality script judges writers and effective final Ultimate in separate calls, both seeded randomized label orders, using plan-billed Gemini CLI 0.73.0 (`gemini-3.8-flash`, read-only plan mode) and Codex CLI 0.177.4 (`gpt-6.1-sol`, low reasoning, read-only sandbox). CLI name/version identifies the judge; failed CLI calls can use one explicitly recorded cheap OpenRouter replacement. Every call retains task/artifact hashes, labels, usage, scores and bill. The report gives per-pair and aggregate scores, order/judge agreement and the agreed-order subset. `QualityGate` covers task isolation, separate artifacts, label reversal, mapping and agreement. |
| Q3 | `cli-savings-ab.py`, `cli-savings-export.py` and `cli-savings-quality.py` are the actual scripts used. `historical-reproduction.json` proves all ten r2 records reproduce byte for byte; `reproduction.json` does the same for the thirteen new exports. The report names frozen annotations in the two earliest schema-1 archival files. Seventeen offline Python tests cover washout, input identity, failed-attempt bills, secret-field exclusion and judging. |
| Q4 | The benchmark report is rebuilt from exported raw records, with separate roster tables, median/range/aggregate savings, per-pair quality, retained v1s and every failure/repair. Root README, CHANGELOG and the CLI guide describe the measured scope, actual runner options and checked seat fields. |
| Q5 | Remove the unconditional chmod. `phase3_unrouted_run_json_keeps_original_mode` runs isolated test processes under 022 and 077 umasks and compares `run.json` with main's plain `std::fs::write`; 077 yields 0600. |
| Q6 | An unrouted Squad Leader calls `catalog.priced` before combine prompt construction, preserving main's error and timing. `phase3_no_seats_unpriced_leader_error_matches_catalog_at_combine`; all eight no-seat goldens remain byte-identical to origin/main. |
| Q7 | A terminal CLI failure names its seat, CLI, outcome, named OpenRouter takeover model and the upper bound for up to three tries. It never invents HTTP 0. `phase3_member_paid_policy_and_bound_are_once_per_seat` checks the actual takeover event and plain-text rendering. |
| Q8 | Omit `stages.laterCounterfactualTypicalUsd` when MCP seats are off (default; consented stdio can enable them). `seats_forced_off_quote_omits_later_counterfactual_field` checks the MCP response; `phase3_seats_off_engine_estimate_omits_counterfactual` checks the engine event. |
| Q9 | Exclude skipped members from combine stand-ins, attack quotes and both later-cost calculations. `phase3_skipped_writer_is_excluded_from_later_estimates` checks lower estimates, excludes the attack and proves a skipped unlisted model cannot poison pricing. |
| Q10 | Doctor and engine use `cli_seats::plan::combine_fits` and `expected_writer_chars` for the capacity decision. Allowances use the largest recorded B writer plus 5% at six characters/word: idea 52,200, feature 32,200, review 23,800 characters per writer. Design is uncalibrated and uses 52,200. All gates reserve 4,096 answer tokens for Muse. Doctor names the resolved seats.env path and offers removing/changing SQUAD_LEADER_SEAT to OpenRouter (recommended, priced before approval), reducing the configured roster and rerunning doctor, or keeping settings and exiting. `phase3_doctor_warns_when_ready_leader_cap_cannot_fit_default_combine` and `phase3_leader_capacity_choice_precedes_writer_dispatch` and `phase3_default_idea_capacity_routes_before_any_writer`. |
| Q11 | `SeatProblem.leader_capacity_writers` selects capacity recovery; no message matching. One option builder supplies both numbered explanation and real menu, including Back at two writers. The route names Squad Leader **and ruling**; price notes use Squad Leader. `phase3_upfront_capacity_cancel_and_minimum_roster_have_working_exits`, `phase3_leader_options_fit_80x24_with_long_refusals`, and `web_leader_capacity_lists_match_typed_roster_options`. |
| Q12 | `record::seat_record` is the only per-seat builder. Health provides checked `flags_ok` and `auth`; supervisor refusal outcomes update changed login/flag values. `phase3_combine_uses_framed_cli_parser_and_no_paid_request` checks all three actual seats and the exact six-field contract; `real_approved_cli_run_records_seats_and_old_folders_still_open` covers initial records and old folders. |
| Q13 | Case 14b runs the same real engine session from a CLI quota failure through consented member Retry, combine and the later OpenRouter attack: `choosing_openrouter_for_retry_prices_one_member_in_the_same_folder`. Case 22b starts with an actual writer Overflow, then refuses the next-stage attack without another spawn: `case_22b_writer_overflow_refuses_next_stage_attack_without_spawn`. The takeover and all-seat contract tests are listed above. |

The historical Muse cap proof remains in [muse-cap-admission.json](muse-cap-admission.json).
Its passing long-answer proof establishes the 60,000 combined Squad-estimated
limit; overrides only lower it. The failed requested-length repeat remains
failed evidence. No extra capacity-proof model calls were made this round.

Required gates are `cargo fmt --check`, strict workspace/all-target Clippy,
workspace Nextest, unchanged no-seat goldens, Python tests and a zero-hit live-key
scan of evidence and diff. Exact logs and source hashes are in the external
current evidence directory. No tests were weakened to pass. Native macOS and
hosted CI are outside this Linux gate; no PR was opened.

## Final targeted pass

- `phase3_doctor_warns_when_ready_leader_cap_cannot_fit_default_combine` asserts
  the resolved XDG_CONFIG_HOME path on Linux / Application Support path on macOS.
- `phase3_muse_before_writers_admits_three_and_offers_choice_for_four` exercises
  the engine gate with an admitted Muse Squad Leader and the up-front choices.
- `phase3_muse_capacity_estimate_matches_actual_gate_at_boundary` uses pair 11's
  largest real word count and compares the shared estimate with actual combine
  planning at the exact token limit and one token below it.
- `writer_allowances_cover_largest_measured_b_writer_plus_five_percent` checks
  every committed r3 B writer. `phase3_largest_writer_allowances_keep_measured_feature_and_review_admitted`
  retains five-writer admission with the measured source-pack fixtures.
- `seat_display_names_cover_members_leader_and_debate` covers the shared mapping.
- `local_sessions_never_idle_out_but_keep_the_absolute_limit` injects a clock:
  idle passage stays valid, while touching at 199 ms cannot extend 200 ms expiry.
- `six_streams_of_twenty_thousand_words_stay_smooth` counts bytes searched,
  wrapped and copied per frame. It compares complete early/late tab/paragraph
  periods and bounds individual late frames; CPU scheduling cannot fail it.
  This guards growth with total text without wall-clock speed targets.
