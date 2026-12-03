# Superseded historical report

The following report predates review of renewable completion guards. Its green confirmation/gate does not establish compliance with the original hard total limits. See the current parent report for corrected validation.

# v1.0.0 flake hunt

Status: verified.

## Scope and evidence

Original discovery build: `50f98d5eee32f1ca1011845906d881a807b91038`. Eight complete suites reused those compiled binaries. Interrupted run 05 and setup/partial probes are retained but excluded from that count.

Integration `a8dfd63161d32c83c863bd0e2d572dc7130d5efc` was merged in `480a19b47ddb9ef6282c77405351819673ce5c1a` before fixed-build validation and the standard gate. The fixed source revision for complete verification is `59ebbab86bb0c785fce092d769c6d4a25bda960c`. Integration and the added regressions increased the enabled suite from 3,722 to 3,737 tests; 16 existing skipped tests remain.

Rust 1.99.1; repository-pinned cargo-nextest 0.9.152; `CARGO_TARGET_DIR=/home/shoemoney/squad-targets/flakes`; `CARGO_BUILD_JOBS=8`. Every nextest invocation explicitly uses `--retries 0 --no-fail-fast`. Timeout multipliers are unset. Providers are loopback fixtures; inherited provider API keys are removed from the matrix environment. No real provider calls or service stops were used.

Every completed run has a `.jsonl.gz` nextest JSON stream, `.log`, and `.meta.json` in [the evidence directory](v1.0.0-flake-hunt/). [summary.json](v1.0.0-flake-hunt/summary.json) preserves all outcomes and failure output; [flake-classification.json](v1.0.0-flake-hunt/flake-classification.json) maps each observed identity to its cause and fix. Build attempts and focused probes are retained separately and do not count as complete suites.

## Conditions and complete runs

The stress harness owns eight `yes` processes and two `dd` loops, each writing a bounded 64 MiB file. It stops only its own process groups. Ordinary matrix temp files use tmpfs; slow cases use a private disk TMPDIR beneath HOME, with a preload shim adding 2 ms to fsync/fdatasync only below that run directory. Stress files stay on disk. Coordinated suites admit at most 20 test slots; an independent run adds one thread during discovery and four in final confirmation. Independent runs overlap the shared stress interval but do not start their own load. The eight complete discovery suites include one, four and sixteen threads; final confirmation uses four and sixteen. Coordinator logs record overlap and load lifetime. Durations include overlap and fixture compiler/release-build helpers; these are not benchmarks.

Nextest has no native shuffle flag at the pinned version. Supported [per-test priorities](https://www.nexte.st/docs/configuration/test-priorities/) provide seeded scheduling: seed 1000 for discovery 03 onward, seed 2000 for the first partial verification attempt, seed 3000 for the second attempt, seed 4000 for the third attempt, seed 5000 for the fourth attempt, seed 6000 for the fifth attempt, seed 7000 for the sixth attempt, seed 8000 for the seventh attempt, and seed 9000 for final verification. Ties use nextest ordering. Full priority mappings are retained in `shuffle-1000.json`, `shuffle-2000.json`, `shuffle-3000.json`, `shuffle-4000.json`, `shuffle-5000.json`, `shuffle-6000.json`, `shuffle-7000.json`, `shuffle-8000.json`, and `shuffle-9000.json`. The temporary override config is restored before the standard gate.

Clock cases use a progressing wall clock beginning at 23:59:59 UTC; neither the machine clock nor monotonic clocks are changed. Corrected clock runs select a per-test relative offset, shared unchanged by child processes. Filesystem timestamps remain real. See calibration exclusions below.

| Run | Threads | TZ | Owned/shared stress | Slow sync | Midnight | Passed | Failed | Seconds |
| --- | ---: | --- | --- | ---: | --- | ---: | ---: | ---: |
| diagnostic-16 | 16 | Pacific/Honolulu | overlaps other runs | 0 ms | no | 3719 | 3 | 611.760 |
| discovery-01 | 1 | UTC | overlaps other runs | 0 ms | no | 3719 | 3 | 5257.191 |
| discovery-02 | 4 | Asia/Tokyo | yes | 0 ms | no | 3721 | 1 | 1341.148 |
| discovery-03 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3717 | 5 | 479.772 |
| discovery-04 | 16 | Asia/Tokyo | yes | 2 ms | no | 3678 | 44 | 1305.547 |
| discovery-06 | 4 | Asia/Tokyo | yes | 0 ms | no | 3720 | 2 | 1720.038 |
| discovery-07 | 16 | UTC | yes | 2 ms | yes | 3664 | 58 | 1325.472 |
| discovery-08 | 4 | UTC | yes | 2 ms | no | 3681 | 41 | 3729.739 |
| attempt-02-verification-02 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3734 | 0 | 580.519 |
| attempt-03-verification-02 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3733 | 1 | 581.598 |
| attempt-04-verification-02 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3735 | 0 | 604.934 |
| attempt-05-verification-01 | 4 | UTC | overlaps other runs | 0 ms | no | 3735 | 0 | 1488.315 |
| attempt-05-verification-02 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3735 | 0 | 584.698 |
| attempt-05-verification-03 | 16 | Asia/Tokyo | yes | 2 ms | no | 3735 | 0 | 1487.509 |
| attempt-05-verification-04 | 4 | UTC | yes | 0 ms | yes | 3735 | 0 | 1509.305 |
| attempt-05-verification-05 | 16 | UTC | yes | 2 ms | yes | 3732 | 3 | 1471.811 |
| attempt-07-verification-02 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3735 | 0 | 743.743 |
| verification-01 | 4 | UTC | overlaps other runs | 0 ms | no | 3737 | 0 | 2258.970 |
| verification-02 | 16 | Pacific/Honolulu | yes | 0 ms | no | 3737 | 0 | 797.186 |
| verification-03 | 16 | Asia/Tokyo | yes | 0 ms | no | 3737 | 0 | 749.003 |
| verification-04 | 4 | UTC | yes | 0 ms | yes | 3737 | 0 | 2258.912 |
| verification-05 | 16 | UTC | yes | 2 ms | yes | 3737 | 0 | 1822.768 |

Run 07 completed all 3,722 tests: 57 failures plus one compiler-helper timeout (58 failed JSON events). It used the legacy global, non-MT clock preload; those instrumentation effects are distinguished below. Run 05 was deliberately interrupted after compiler stalls and is excluded. Its infrastructure sidecar lists operator-interrupted identities; their interrupted outcomes are excluded from flake classification. Initial metadata-format setup failures and the 313-test partial disk baseline are also excluded.

## Product defects

**PRODUCT RACE: premature Patch result during failover.** Live feed delivery can pause between envelopes from one committed transaction. The failed original work precedes its queued replacement and MODEL_FAILOVER notice; result preparation consumed the pending Patch at that intermediate point and permanently showed failure. A deterministic regression delivers the failure envelope alone and fails on the old code. Result preparation now waits until the final envelope of the commit before interpreting terminal work. It then waits for the queued replacement and accepts its completed result. No retry or timing allowance is involved. The ordered router feed and whole-commit replay preserve this boundary. See [result preparation](../../crates/squad-tui/src/now_what.rs) and the [split-commit regression](../../crates/squad-tui/tests/plan_chains.rs).

**PRODUCT RACE: duplicate model checks and charges.** The first verification batch exposed `pty::wizard_paid_scan_needs_consent_and_defaults_to_free_seats`. A candidate and judge can resolve to one model; concurrent cache misses issued duplicate ping/readiness requests. Initial scan counts varied with scheduling, while forced scans repeated every duplicate. A loopback regression on the old code deterministically produced eight pings for one resolved model. One shared in-flight check per resolved model now serves all seats in a scan, preserving per-seat results/progress, concurrency across distinct models and explicit retry. The regression checks one ping, one readiness probe, exact 90-micro accounting, a fresh forced rescan, and zero extra cached-call charges. The original wizard doubling/consent assertions are unchanged.

**PRODUCT CONCURRENCY BUG: session-index contention.** Eight concurrent valid launches could exhaust a five-second polling deadline while earlier index owners were still doing durable writes. Both non-clock slow-filesystem cases reproduced `sessions::concurrent_launches_serialize_session_index`. Selection/migration now queues on the OS advisory lock. The index critical section ends before a room is used; live-session ownership retains its separate nonblocking lease. Existing eight-launch, unique-ID and index-row assertions remain.

**PRODUCT PRESENTATION BUG: saved paths under HOME.** Home-relative abbreviation took precedence over temporary-root detection, clipping the saved filename in acknowledgements. Temporary paths now use the complete filename label, with an explicit-path regression for a temp root beneath HOME. No environment mutation is needed for that regression.

The duplicate startup-probe race above can cause duplicate paid checks. No new attempt-settlement race was established. Historical product cancellation/accounting race `b69fa0282`, already in the base, settles an attempt cancelled after durable start but before the provider call. The calendar failures below were incorrect fixture expectations about current-day projections, rather than lost charges.

## Causes and fixes

### `seeded_ledger_oracle`

The calendar correction introduced a known next-day fixture balance, but the generic ledger checker still equated total spend only with provider receipts. It failed only when a wait entered its polling body, hiding the omission in faster focused runs.

Track the exact known seeded spend separately and require spend=receipts+seed, with unchanged exact hold/reservation and unknown/unresolved equalities. Invoke the checker immediately after seeding so the assertion always executes, even when the subsequent wait completes immediately. Every other fixture defaults to zero seeded spend.

### `room_budget_day`

The daily-cap fixture expected its first charge to keep the budget full after the calendar rolled into a fresh day. A valid second call then ran instead of failing, so the test waited for a failure that should not occur on an empty new day.

Assert the first fixture provider charge is exactly 45 micro, then seed a separate known 45-micro next-day balance. Both valid days now have the intended full-budget input. Keep refusal codes and provider-call counts; assert actual receipts of 45/90 microdollars separately from the known seed, and exact combined ledger totals of 90/135.

### `pre_provider_barrier`

A calendar-filtered zero-hold check could observe a new empty day before the worker settled its failed attempt in the original day. The test then read the intermediate unknown outcome as final.

Wait for lifetime held/unknown totals to reach zero together with failed work, then keep the exact cancelled/false attempt assertion. The same 10-second guard remains; no retry or extra sleep.

### `patch_commit_race`

PRODUCT race: individually delivered envelopes exposed a terminal failed work before its queued replacement and MODEL_FAILOVER notice within the same SQL commit. The UI consumed the pending Patch and permanently showed failure.

Defer result preparation until the final envelope of the commit; then wait for replacement completion. A deterministic split-commit regression fails on old code and checks pending ownership and the completed replacement result. No retry or timing change.

### `model_ping_race`

PRODUCT race: member/judge seats sharing one model could concurrently miss the reachability/readiness cache, duplicating network probes and paid charges. Non-forced scan counts depended on scheduling; forced scans always duplicated work.

Share one in-flight model-check future across seats within a scan, while reporting each seat separately and keeping distinct models concurrent. Explicit retry checks each distinct model once afresh; the forced duplicate-seat regression checks calls, per-seat progress, cache reuse and exact accounting.

### `index_lock`

PRODUCT concurrency bug: valid launches exhausted a five-second index-lock polling window while prior owners made durable progress.

Queue the short selection/migration critical section on the OS advisory lock. Keep live-session ownership nonblocking and all eight-launch/unique-index assertions.

### `save_path`

PRODUCT presentation bug: home-relative abbreviation ran before temporary-root detection and clipped the saved filename.

Give temporary paths their filename label before home abbreviation; add an explicit-path regression without global environment mutation.

### `workflow_progress`

A shared 15-second guard timed the complete multi-stage workflow under CPU/disk load.

Use one shared completion helper that keeps every existing guard duration (15, 25, 30 or 90 seconds) and polling interval between durable-event checkpoints. Lease/heartbeat-only database writes cannot renew it. Two guard regressions distinguish stalled heartbeat writes from real commits spanning multiple intervals. Retain terminal, ledger, count, privacy and prompt assertions.

### `large_snapshot`

The full large-plan workflow exceeded a total 45-second guard; polling repeatedly cloned large snapshots for streaming deltas.

Subscribe before reading, refresh for committed/presence changes, coalesce notifications, and keep a 45-second committed-progress inactivity guard. Retain all 5,000-word and selected-artifact assertions.

### `provider_chunks`

A 28 KB context fixture submitted 28,009 one-character streaming deltas before its intended limit scenario.

Send the identical answer in 1 KB chunks; retain context thresholds, one rejection, provider diagnostics and exact ledger assertions.

### `mcp_completion`

A five-second HTTP-body or ten-second generic RPC guard included the complete direct-tool workflow.

Wait for the correlated JSON-RPC completion response. Keep transport-header/write/shutdown guards, product work deadlines, nextest watchdog and all result/schema/round/cost assertions.

### `mcp_jury`

The peer-vote workflow was enclosed in one total 15-second polling deadline.

Use the same 15-second guard between committed database changes; keep complete-status, voting estimate, jury-rule and export assertions.

### `recovery_cut`

A 500 ms fallback or HTTP-reply count cut the room before a completed work transaction was durable.

Require the served-call boundary, a gated next request, and durable completed work for later cuts; retain every immutable-row, identity and exactly-once recovery assertion.

### `mailbox_ack`

One five-second guard covered the whole queued batch of durable ingress acknowledgements.

Preserve the initial wake-delivery barrier and bound each correlated durable acknowledgement with the same five-second guard; retain capacity-one and recovered-work assertions.

### `budget_day`

Budget-unit fixtures assumed provider starts, cap checks and observations remained on the same wall-clock day.

Inject an explicit executor-accounting day into starts, effective limits and terminal balance publication. Lease/provider clocks remain live; cap/reservation/idempotency assertions remain exact.

### `daily_projection`

The test compared a lifetime charge/unknown hold with the current local-day projection after a midnight crossing.

Retain lifetime ledger assertions and verify each captured projection against its own day. Observation/clear checks seed distinct adjacent-day balances and require every ledger row to remain exact; restart checks preserve the original unknown/hold row. Published BudgetState and RoomState each converge to their own day. Missing uncharged days project zero. Admission estimates must match a day within the request interval; old charges remain in their original day.

### `opening_date`

The session error was compared with today rather than the persisted session opening date.

Assert the reported date against the indexed opening timestamp, retaining the stable error code, session ID and recent prompt checks.

### `doctor_day`

The fixture seeded one day before launching a CLI child, which could start after midnight or a cold release build.

Seed both adjacent valid days with the formatting fixture, while requiring exactly one day's balance and unknown count in output (never their sum).

### `pty_watchdog`

A total 60-second subprocess guard timed an entire multi-screen scenario despite accepted checkpoints.

Renew that same guard only at accepted PTY checkpoints; retain 30-second screen guards, process-tree cleanup, all UI/database assertions, and tested stall termination.

### `pty_canonical`

Database completion preceded the TUI follow-up menu or request acknowledgement. Optimistic draft clearing did not prove acknowledgement, and export dialogs retain the draft. Later composer input could be consumed or ignored before the UI was ready.

Wait for and dismiss the rendered follow-up/root, identify the actual composer draft, and await structural acknowledgement/export-modal telemetry. The opt-in channel adds only boolean flags. Preserve recipient-recall, quote-focus, search, export, signal and recovery assertions.

### `pty_chain`

The original 8192-token failures exhausted an additional total 45-second chain guard while Nancy was making progress. A later verification failure exposed the separate PRODUCT Patch commit-delivery race described above.

Keep the same 45 seconds between committed database progress/menu actions and accepted outer-watchdog checkpoints. Also defer product result preparation until the complete failover commit. Retain priced-context refusal, disclosed roster change, forced replacements and saved PRD assertions.

### `clock_interposition`

The legacy global non-MT faketime preload could stall multithreaded compiler helpers; isolated child clocks also diverged.

Use thread-safe MT faketime with a per-test progressing relative offset, real monotonic/stat clocks, explicit child clock/TZ/temp controls, and compiler launchers that clear interposition.

The clock implementation uses the extracted libfaketime MT library (package `0.9.10+2024-06-05+gba9ed5b2-0.6build1`), `FAKETIME_DONT_FAKE_MONOTONIC=1`, `FAKETIME_NO_CACHE=1`, and `NO_FAKE_STAT=1`. Explicit clock/TZ/temp controls survive fixture `env_clear`; credentials/application settings still come from each fixture. Cargo/rustc/rustdoc wrappers clear interposition. The original non-MT preload stalled compiler helpers; the corrected compiler probe and full verification exercise compile-fail isolation normally.

No retry, ignore, longer sleep, or enlarged guard duration is a fix. Workflow guards now measure inactivity between committed checkpoints. PTY watchdog self-checks retain hard-stall and progress-stall termination while allowing accepted checkpoints beyond one total interval. MCP direct tools synchronize on correlated completion responses, retaining transport guards, product work deadlines and the unchanged nextest process watchdog. All result, schema, ledger, ownership, privacy, round-count and saved-artifact assertions remain.

Inspection also found a latent port-allocation race in `mcp::streamable_http_requires_bearer_for_discovery_and_calls`: the probe listener was closed before the child bound its address. The child now binds `127.0.0.1:0` and the test awaits its bound-address announcement. This was fixed by inspection, not recorded as an observed failure.

### Per-test classification

Each row identifies the cause/fix above. Full failed/passed run maps are in the classification JSON; the pass column below gives one retained example. `Dnn` means discovery-nn; `Diag` means diagnostic-16; `P` means focused probe. Final full-suite validation applies to every enabled identity.

| Test identity | Cause/fix | Failure evidence | Pass example |
| --- | --- | --- | --- |
| `squad-agents::isolation$executors_cannot_import_storage_or_bus` | `clock_interposition` | D07 | Diag |
| `squad-cli::mcp$conformance_http_every_direct_tool_schema_validity_and_refusals` | `mcp_completion` | Diag, D03, D04, D05, D07, D08 | D01 |
| `squad-cli::mcp$conformance_stdio_every_direct_tool_schema_validity_and_refusals` | `mcp_completion` | D04, D07, D08 | Diag |
| `squad-cli::mcp$modes_free_default_needs_no_paid_authorization` | `mcp_completion` | D04, D07, D08 | Diag |
| `squad-cli::mcp$modes_grill_preserves_native_ten_round_limit` | `mcp_completion` | Diag, D01, D03, D04, D05, D07, D08 | D02 |
| `squad-cli::mcp$modes_other_fronts_use_existing_engines` | `mcp_completion` | D04, D07, D08 | Diag |
| `squad-cli::mcp$modes_stdio_nancy_progress_report_chain_and_refusals` | `mcp_completion` | D04, D07 | Diag |
| `squad-cli::mcp$stdio_peer_jury_argument_estimate_and_vote_export` | `mcp_jury` | D04, D07, D08 | Diag |
| `squad-cli::onramp$duplicate_model_seats_share_one_fresh_check_and_accounting_charge` | `model_ping_race` | ping-race-repro | attempt-02-verification-02 |
| `squad-cli::pty$canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery` | `pty_canonical` | D04, D07, D08, Pfixed-02, Pfixed, ping-race-fix | Diag |
| `squad-cli::pty$guided_pty::enter_only_8192_paid_roster_repairs_from_first_tournament_and_saves_prd` | `pty_chain` | D04, D07, D08, attempt-03-verification-02 | Diag |
| `squad-cli::pty$guided_pty::enter_only_chaos_chain_is_the_v090_release_bar` | `pty_watchdog` | D04, D07 | Diag |
| `squad-cli::pty$guided_pty::enter_only_guided_chain_saves_prd_reads_and_leaves` | `pty_watchdog` | D08 | Diag |
| `squad-cli::pty$guided_pty::enter_only_paid_small_context_chaos_chain_saves_prd` | `patch_commit_race` | chain-diagnostic, D04, D07 | Diag |
| `squad-cli::pty$guided_pty::guided_and_expert_pty_chain_from_start_to_result_and_back` | `pty_watchdog` | D04, D07 | Diag |
| `squad-cli::pty$guided_pty::resumed_paid_prd_budget_model_repair_summary_saves_without_recovery_loop` | `pty_watchdog` | D05, D07 | Diag |
| `squad-cli::pty$signals_during_stream_leave_work_resumable` | `pty_watchdog` | D04, D08 | Diag |
| `squad-cli::pty$wizard_free_path_and_room_picker_work_at_both_sizes` | `pty_watchdog` | D08 | Diag |
| `squad-cli::pty$wizard_paid_scan_needs_consent_and_defaults_to_free_seats` | `model_ping_race` | attempt-01-verification-01 | Diag |
| `squad-cli::release$doctor_reports_unknown_cost_calls_and_never_rounds_them_to_zero` | `doctor_day` | Pfixed | Diag |
| `squad-cli::sessions$concurrent_launches_serialize_session_index` | `index_lock` | D04, D08 | Diag |
| `squad-cli::sessions$unknown_id_returns_stable_code_and_recent_prompt` | `opening_date` | D05, D07 | Diag |
| `squad-core::agents_accounting$canonical_plan_reservation_splits_per_attempt_and_unknown_calls_survive_plan_release` | `budget_day` | attempt-02-verification-03 | Diag |
| `squad-core::agents_accounting$local_day_rollover_shared_totals_and_raised_limit_use_the_configured_message` | `budget_day` | D07 | Diag |
| `squad-core::agents_integration$actual_inflight_stream_finishes_after_other_call_reaches_daily_max` | `budget_day` | D07 | Diag |
| `squad-core::agents_worker$daily_limit_refuses_queued_calls_and_dispatched_calls_finish` | `budget_day` | D07 | Diag |
| `squad-core::agents_worker$full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work` | `mailbox_ack` | D04, D07, D08 | Diag |
| `squad-core::census_workflows$failed_rater_beside_a_slow_rater_does_not_fail_the_census` | `workflow_progress` | attempt-07-verification-05 | Diag |
| `squad-core::census_workflows$prose_budget_failures_use_member_plain_retry_and_one_private_judge_repair` | `workflow_progress` | attempt-07-verification-05 | Diag |
| `squad-core::context_fit$completed_tournament_history_does_not_inflate_a_new_contest_bound` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::context_fit$every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` | `workflow_progress` | D03, D04, D05, D07, D08 | Diag |
| `squad-core::context_fit$five_paid_models_get_computed_choices_and_each_run_choice_reprices_and_starts` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::context_fit$incident_roster_with_roomy_contexts_admits_without_a_recovery_decision` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::context_fit$largest_accepted_entries_cover_actual_later_round_requests_and_money_shares` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::dispatch_reservations$failure_stop_and_restart_release_only_unused_calls` | `budget_day` | D07 | Diag |
| `squad-core::dispatch_reservations$terminal_failure_releases_unused_reserve_and_publishes_balance` | `budget_day` | Pfixed | Diag |
| `squad-core::dispatch_reservations$unexpected_search_charge_is_published_and_blocks_the_next_call_at_cap` | `budget_day` | Pcalibration, D07 | Diag |
| `squad-core::e2e_room$alias_failure_degrades_one_member_and_persists_billed_probes_and_catalog_cache` | `daily_projection` | D07 | Diag |
| `squad-core::e2e_room$daily_max_refuses_new_calls_and_new_contest_reservations` | `seeded_ledger_oracle` | attempt-06-verification-02 | Diag |
| `squad-core::e2e_room$room_full_debate` | `daily_projection` | D05 | Diag |
| `squad-core::forecast_workflows$insufficient_quorum_and_failed_crux_keep_only_accepted_evidence` | `workflow_progress` | attempt-07-verification-05 | Diag |
| `squad-core::forge_workflows$restart_and_stop_fence_each_provider_state` | `workflow_progress` | attempt-07-verification-05 | Diag |
| `squad-core::isolation$tune_executor_requests_are_exempt_and_byte_exact_while_blind_requests_are_scrubbed` | `workflow_progress` | D04, D07 | Diag |
| `squad-core::m6_debate_recovery$recovered_admitted_debate_accounts_scores_once_with_low_reasoning_ceiling` | `daily_projection` | D05 | Diag |
| `squad-core::m6_operational$ordinary_missing_cost_must_retain_a_positive_priced_reservation` | `daily_projection` | D07 | Diag |
| `squad-core::m6_operational$real_room_daily_max_exact_message_restart_and_raised_max` | `room_budget_day` | attempt-05-verification-05 | Diag |
| `squad-core::mode_recovery$decide_recovers_at_every_boundary` | `recovery_cut` | D04, D07, D08 | Diag |
| `squad-core::mode_recovery$negotiate_recovers_at_every_boundary` | `recovery_cut` | D04, D07, D08 | Diag |
| `squad-core::mode_recovery$rank_recovers_at_every_boundary` | `recovery_cut` | D04, D07, D08 | Diag |
| `squad-core::mode_recovery$readback_recovers_at_every_boundary_and_human_step` | `recovery_cut` | D04, D07, D08 | Diag |
| `squad-core::mode_recovery$trace_recovers_at_every_boundary` | `recovery_cut` | D04, D07, D08 | Diag |
| `squad-core::mode_recovery$tune_recovers_at_every_boundary_without_repeating_an_execution` | `recovery_cut` | D07 | Diag |
| `squad-core::pre_provider_release$executor_error_before_the_provider_releases_the_hold_and_fails_the_work` | `pre_provider_barrier` | attempt-05-verification-05 | Diag |
| `squad-core::provider_rejections$hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection` | `provider_chunks` | Diag, D01, D02, D03, D04, D05, D06, D07, D08 | attempt-01-verification-02 |
| `squad-core::provider_rejections$size_recovery_changes_only_feedback_once_and_keeps_the_ledger_exact` | `workflow_progress` | D04, D07 | Diag |
| `squad-core::room_clear$clear_fences_streaming_text_and_stale_results_but_keeps_daily_accounting` | `daily_projection` | D05 | Diag |
| `squad-core::room_state$collection_spend_counts_as_daily_spend_but_not_in_the_execution_estimate` | `daily_projection` | Pfixed | Diag |
| `squad-core::room_state$contest_activity_counts_durable_starts_and_ledger_settlements_after_reopen` | `daily_projection` | Pfixed | Diag |
| `squad-core::room_state$scores_trophies_and_unknown_daily_spend_do_not_change_on_observation` | `daily_projection` | attempt-05-verification-05 | Diag |
| `squad-core::survey_workflows$failed_member_remains_missing_and_never_becomes_unsure_or_a_switch` | `workflow_progress` | D07 | Diag |
| `squad-core::survey_workflows$question_first_survey_runs_real_engine_and_private_fanouts` | `workflow_progress` | D08 | Diag |
| `squad-core::survey_workflows$revote_wire_shapes_preserve_valid_whitespace_and_flag_invalid_cycles` | `workflow_progress` | D07 | Diag |
| `squad-core::survey_workflows$survey_preflight_survives_restart_and_confirmation_dispatches_once` | `workflow_progress` | D08 | Diag |
| `squad-core::tournament_workflows$ballots_receive_complete_long_entries_and_end_with_strict_json_instructions` | `workflow_progress` | D07 | Diag |
| `squad-core::tournament_workflows$judge_http_failure_carries_sanitized_provider_status_and_message` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tournament_workflows$peer_below_quorum_is_labelled_as_judge_fallback` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tournament_workflows$peer_invalid_and_failed_ballots_are_recorded_and_quorum_survives` | `workflow_progress` | D07 | Diag |
| `squad-core::tournament_workflows$peer_jury_keeps_eliminated_voters_and_delivers_private_critiques` | `workflow_progress` | D08 | Diag |
| `squad-core::tournament_workflows$peer_tied_judge_unavailable_uses_roster_and_records_rule` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tournament_workflows$tournament_judge_exhaustion_replays_once_and_preserves_failed_evidence` | `workflow_progress` | Pcalibration, D04, D07, D08 | Diag |
| `squad-core::tournament_workflows$tournament_restart_during_replay_keeps_execution_identity_and_frozen_prompts` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$complete_blind_tune_reuses_outputs_and_balances_ledger` | `workflow_progress` | D07 | Diag |
| `squad-core::tune_workflows$early_ends_and_failures_are_explicit` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$invalid_notes_repair_once_and_skipped_member_keeps_quorum` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$missing_case_is_dropped_consistently_without_discarding_the_pass` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$named_executor_completes_without_proposing_or_mutating` | `workflow_progress` | D08 | Diag |
| `squad-core::tune_workflows$one_shot_default_launcher_drives_tune_to_report` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$preflight_restart_preserves_setup_and_can_confirm_or_stop_without_calls` | `workflow_progress` | D04, D07 | Diag |
| `squad-core::tune_workflows$report_commit_is_atomic_and_terminal_restart_makes_no_provider_call` | `workflow_progress` | D04, D07 | Diag |
| `squad-core::tune_workflows$restart_keeps_seed_suite_and_accepted_execution_pairs` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$stop_at_each_paid_phase_fences_results_and_releases_unstarted_reservations` | `workflow_progress` | D04, D07, D08 | Diag |
| `squad-core::tune_workflows$waiting_for_prior_member_work_survives_restart_and_can_stop` | `workflow_progress` | D04, D07 | Diag |
| `squad-tui::now_what_workflows$realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts` | `large_snapshot` | D01, D03, D06 | Diag |
| `squad-tui::save$stopped_contest_save_keeps_subject_and_labels_partial` | `save_path` | Pcalibration, D04, D07, D08 | Diag |
| `squad-tui::save$stopped_pick_saves_only_its_collected_answers_or_reports_none` | `save_path` | Pcalibration, D04, D07, D08 | Diag |

## Focused validation and prior history

- Shared-guard validation: 16 focused cases passed with midnight clocks, slow syncs and owned CPU/disk stress, covering both guard regressions, the four failed workflows and all ten E2E cases. Seven further checks passed for the public Debug/Negotiate/Rank/Trace paths and both guard regressions.

- Seventh verification attempt: one complete Honolulu suite passed all 3,735 tests with the corrected seed equation. The combined slow-midnight case exposed four more whole-workflow 15-second guards (two Census cases, Forecast and Forge). Mode fixture completion helpers and public Debug/Negotiate/Rank/Trace dispatch waits now share one durable-event helper, retaining each original 15/25/30/90-second period and polling interval. Two new regressions prove heartbeat writes cannot renew a stalled guard and real commits can span multiple intervals. The complete green 02 and partial 01/04/05 are retained under `iterations/attempt-07/`; four genuine failures and 24 operator SIGINT outcomes are distinguished. Five fresh 3,737-test suites follow.

- Seeded-ledger correction: all ten E2E cases passed at 16 threads under midnight clocks, slow syncs and eight owned CPU/two disk stress processes. The cap fixture now invokes its exact ledger checker immediately after seeding; polling timing cannot skip it.

- Sixth verification attempt: the new cap fixture exposed an omitted known seed in its generic E2E ledger checker. Its polling body ran in the 16-thread Honolulu case and compared 90 total microdollars with 45 receipt microdollars; a faster focused case had skipped that body. The checker now uses the exact receipts-plus-known-seed equation and runs immediately after seeding. Partial 01/02/04 are retained under `iterations/attempt-06/`; one genuine fixture failure and 17 operator SIGINT outcomes are distinguished. No product code changed.

- Fifth verification attempt: four complete suites passed all 3,735 tests, including real-clock Tokyo with slow syncs. The combined slow-midnight case exposed three remaining calendar-sensitive fixtures: observation/clear compared different day projections, a cap fixture crossed into a fresh empty day, and a pre-provider barrier inspected zero holds in the wrong day before settlement. The complete results are retained under `iterations/attempt-05/`. No operator interruption is excluded from this attempt. Calendar audit also corrected adjacent-day quote inputs, an unknown-charge restart oracle, missing-day reads, and day qualification in published/live balance checks. Exact receipt charges, known fixture pre-spend, holds and every original provider-call/refusal assertion remain explicit. Five fresh complete suites follow these corrections.

- Fourth verification attempt: a complete 16-thread Honolulu run passed after the Patch product fix. Before final confirmation, audit found that the new inactivity guards used SQLite data-version changes, which include lease renewals. Those guards now observe the maximum durable event sequence, so a stalled workflow cannot survive on heartbeat writes. Serial 01 and midnight 04 were deliberately interrupted; five operator SIGINT outcomes are excluded, and no test failure triggered that interruption. Evidence is retained under `iterations/attempt-04/`. Five complete suites follow the stricter guards.

- Third verification attempt: the complete 16-thread Honolulu suite passed 3,733 tests and failed the 8192-token guided Patch chain. Partial 01/03/04 and full failed 02 are retained under `iterations/attempt-03/`; 21 operator interruptions are excluded. A separate stressed 56-case diagnostic found the sibling paid chaos chain stuck at the same failed Patch screen. Sixteen isolated 8192-token runs all passed, illustrating the delivery-sensitive race. The deterministic split-commit regression established the product defect above.

- Second verification attempt: one complete 16-thread Honolulu suite passed all 3,734 tests in 580.519 seconds. The Tokyo slow-filesystem case exposed one remaining fixture oracle reading receipt.day instead of its injected durable accounting day. The unit now forces a foreign receipt day and proves the original day retains the charge while the foreign day stays empty. Partial 01/03/04 and the complete green 02 are archived under `iterations/attempt-02/`; 21 operator SIGINT outcomes are excluded. All 33 affected cases then passed in real Tokyo time and in per-test UTC midnight with slow syncs before five fresh suites.

- First full verification attempt: stopped after the new wizard failure, before queued slow runs began. Partial suites 01/02/04 and their JSON/logs are under `iterations/attempt-01/`. One genuine failure is retained; 21 deliberate SIGINT outcomes are listed in sidecars and excluded from flake classification. Only the captured owned scheduler, nextest roots and ten load process groups were stopped. These partial runs do not count toward the five final complete green suites.

- Corrected-clock old-binary calibration: 8 cases; compiler isolation, Tune, ordinary debate and accounting rollover passed; two save paths, a search-charge cap and judge replay still failed. This separated instrumentation issues from real fixture/product findings.
- First fixed-build probe: 107 cases, 102 passed and five failed. It exposed two further daily-projection assumptions, the doctor date fixture, an inconsistent injected-day terminal publication, and an overly strict new PTY barrier.
- Second probe: 107 cases, 106 passed. All rollover fixes passed; the canonical PTY wait still demanded the focused-input footer while the composer was available with a verdict selected.
- Intermediate follow-up: 5 cases passed, including the canonical audit and rollover/publication cases. The subsequent partial full-suite attempt exposed the shared-model startup race described above.
- Startup race regression: old code failed with eight pings for one resolved model. The first 102-case onboarding/PTY sweep passed 101 cases and exposed a later canonical export/acknowledgement race. After the structural acknowledgement fix, the complete 102-case onboarding/PTY sweep passed at 16 threads with midnight clocks and slow temp storage. Five fresh complete suites follow this last correction.

- Survey repair/exhaustion fix `9d2c9d314`, already in the base, waits for inactive COMPLETE after the report event before asserting settled reservations. The named release-candidate failure is covered in every complete suite; the test observation barrier is separate from provider settlement.
- Feed synchronization `3a3d70fd7` observes delivery after SQL commit. Interrupt probe `52384c91c` uses a unique topic. [history.txt](v1.0.0-flake-hunt/history.txt) retains earlier timing/race history.

## Serial isolation

No new serial groups, ignores or per-test exclusions were added. The existing CI default of one test thread is a resource policy; the complete 16-thread runs exercise the same enabled suite. Existing manual/performance ignores and isolated PTY child entry points remain unchanged.

## Standard gate and cleanup

The standard gate runs after integration merge and the five complete green suites, with the owned target and eight build jobs:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Gate passed; see [gate.log](v1.0.0-flake-hunt/gate.log), [gate.exit](v1.0.0-flake-hunt/gate.exit), and gate metadata.

Owned target directory removed after validation; cleanup checks are retained in [cleanup.json](v1.0.0-flake-hunt/cleanup.json).
