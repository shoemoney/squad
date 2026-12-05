> 📚 Historical record (2026-11-30); describes the project as it was then. For current guidance see [the living documentation](ci.md).

# CI wait audit

Completion guards use `squad-test-support`; product timing contracts remain strict.
The table records pre-change source locations and base budgets. All poll cadences
remain unchanged. Local helper copies keep their behavior assertions and state
dumps; their clocks and timeout errors come from one shared implementation.

## Asynchronous completion guards

| Original location | Waiting helper/test | Base budget | Change |
|---|---|---|---|
| `crates/squad-agents/tests/agents_worker.rs:44` | `until_count` | `Duration::from_secs(2)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_resolver.rs:397` | `cancelled_billed_call_and_delayed_cost_remain_reconcilable` | `std::time::Duration::from_secs(2)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_resolver.rs:577` | `identity_probe_uses_first_token_deadline_including_response_body` | `Duration::from_secs(2)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_integration.rs:214` | `wait_completed` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_integration.rs:479` | `cancellation_interrupts_active_http_and_retains_unknown_charge` | `Duration::from_secs(2)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_integration.rs:490` | `cancellation_interrupts_active_http_and_retains_unknown_charge` | `Duration::from_secs(2)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_integration.rs:684` | `permanent_member_failure_is_reported_without_engine_transition_or_retry` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_integration.rs:719` | `provider_http_error_status_and_message_reach_failure_record_without_secrets` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_integration.rs:931` | `exhausted_empty_answers_surface_reason_and_retain_both_charges` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-agents/tests/agents_openrouter.rs:287` | `assert_cancelled` | `Duration::from_secs(1)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/agents_judge.rs:114` | `judges_never_retry_transport_retry_after_and_cancel_queued_and_active_calls` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/agents_judge.rs:321` | `final_and_round_deadlines_are_terminal_without_hidden_retries` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/crosscheck_room.rs:108` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/negotiate_workflows.rs:861` | `public_one_shot_dispatch_completes_and_exports_negotiate` | `std::time::Duration::from_secs(30)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/readback_workflows.rs:104` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/contest_reservations.rs:170` | `ordinary` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/contest_reservations.rs:206` | `quote` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/contest_reservations.rs:493` | `wait_for` | `Duration::from_secs(20)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/tune_workflows.rs:136` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/grill_workflows.rs:113` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/forge_workflows.rs:103` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/m5_debate_audit.rs:81` | `terminal` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/e2e_room.rs:107` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/blow_it_up_workflows.rs:177` | `wait` | `Duration::from_secs(25)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/debugging_workflows.rs:595` | `public_one_shot_reaches_human_then_isolates_and_exports` | `std::time::Duration::from_secs(30)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/debugging_workflows.rs:624` | `public_one_shot_reaches_human_then_isolates_and_exports` | `std::time::Duration::from_secs(30)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/grill_isolation.rs:113` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/rank_workflows.rs:611` | `public_run` | `std::time::Duration::from_secs(30)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/bass_ackwards_prd_workflows.rs:100` | `wait` | `Duration::from_secs(90)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/privacy_injection.rs:112` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/trace_workflows.rs:274` | `owned_run` | `std::time::Duration::from_secs(25)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/agents_worker.rs:216` | `full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/agents_worker.rs:238` | `full_capacity_one_mailbox_never_blocks_bounded_ingress_or_loses_durable_work` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/room_feed.rs:65` | `drain_settled` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/room_m3_feed_audit.rs:68` | `grill_feed_preserves_committed_payloads_and_order_without_private_context` | `std::time::Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/probe_workflows.rs:113` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/pre_provider_release.rs:65` | `executor_error_before_the_provider_releases_the_hold_and_fails_the_work` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/pre_provider_release.rs:107` | `store_outage_inside_an_executor_still_stops_the_worker` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/tournament_workflows.rs:107` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/census_workflows.rs:107` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/forecast_workflows.rs:106` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/survey_workflows.rs:107` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/contest_engine.rs:481` | `tournament` | `std::time::Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/mode_recovery.rs:209` | `crash` | `Duration::from_secs(8)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/mode_recovery.rs:348` | `execute` | `Duration::from_secs(8)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/decide_workflows.rs:100` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/support/mod.rs:174` | `until` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-core/tests/support/m6_room.rs:79` | `wait` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-tui/tests/blow_it_up_view.rs:139` | `enabled_mode_preserves_tournament_champion_with_a_fresh_terminal_snapshot` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-tui/tests/contest_completion_runtime.rs:169` | `completes_in_timeline` | `Duration::from_secs(25)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-tui/tests/m4a_conversation_audit.rs:39` | `wait_for` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-tui/tests/m4b_tournament_runtime_audit.rs:70` | `fake_provider_tournament_reaches_the_static_tui_and_exports_the_same_champion` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-tui/tests/grill_runtime.rs:44` | `wait_for` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/streaming_memory_audit.rs:104` | `six_and_twelve_agent_streaming_for_thirty_minutes` | `Duration::from_secs(60)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/m6_performance.rs:56` | `deterministic_first_delta_and_replay_measurements_six_and_twelve_workers` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/release.rs:1237` | `interrupting_a_running_contest_cleans_up_and_leaves_exportable_state` | `std::time::Duration::from_secs(20)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/real_room.rs:66` | `send_history_live_and_offline_export` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/real_room.rs:134` | `no_wait_does_not_dispatch_and_interactive_restart_resumes` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/real_room.rs:171` | `real_room_feed_reduces_into_tui_session` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/real_room.rs:367` | `readback_answer_after_restart_waits_for_rewrite_and_fresh_round` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/save_artifacts.rs:72` | `drive` | `Duration::from_secs(90)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp_shutdown.rs:42` | `shutdown_with_open_input` | `DEADLINE` (5s) | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp_shutdown.rs:77` | `shutdown_with_open_input` | `DEADLINE` (5s) | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/sessions.rs:316` | `resume_dispatches_eligible_unfinished_work` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp.rs:125` | `write` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp.rs:138` | `call` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp.rs:203` | `finish` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp.rs:210` | `finish` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp.rs:418` | `stdio_tournament_confirms_runs_and_retries_once_per_request` | `Duration::from_secs(15)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/mcp.rs:738` | `streamable_http_requires_bearer_for_discovery_and_calls` | `Duration::from_secs(10)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/offline_fixture.rs:69` | `run_expected` | `Duration::from_secs(90)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/offline_fixture.rs:137` | `run_expected` | `Duration::from_secs(3)` | Shared async deadline; existing assertions/diagnostics retained. |
| `crates/squad-cli/tests/offline_fixture.rs:260` | `transport_failure` | `Duration::from_secs(5)` | Shared async deadline; existing assertions/diagnostics retained. |

Event-loop fixture lifetimes now also have 15s shared outer guards in
`event_loop_shell` (six calls), `m6_effects`, and `m4b_fx_integration_audit`.
Their scheduled input/feed/channel-close stimuli remain unchanged.

MCP HTTP response headers and JSON-RPC bodies each have a shared 5s completion
guard, replacing the request client's internal 5s timeout so failures also carry
the common timeout diagnostic. The connection-refused readiness loop remains bounded.

Additional guards: inline OAuth `JWKS refresh entered` (2s), TUI
`actions_retry_stop::targeted_stop_cancels_only_that_member` (2s, replacing the
900ms observation loop), and `room_feed` replacement final delivery (15s,
replacing the 100ms sleep). The latter two now wait for the actual condition.

### Added after the original audit (release/v0.6.0)

Tests that landed after the table above was written now use the shared helper too:

| Location | Waiting helper/test | Base budget | Change |
|---|---|---|---|
| `squad-agents/tests/agents_integration.rs` | `accounting_rejection_after_dispatch_never_retries_a_paid_call` | 3s | Shared async timeout (was a raw `tokio::time::timeout`). |
| `squad-cli/tests/offline_fixture.rs` | `seven_member_all_and_perplexity_replies_preserve_sources_and_actual_cost` | 30s | Shared async timeout. |
| `squad-cli/tests/ux_r4_cli.rs` | `fresh_mcp_completes_handshake_without_provider_io` (initialize reply, exit after stdin close) | 10s each | Shared async timeout. |
| `squad-cli/tests/ux_r4_cli.rs` | `provider_start_failure_in_real_terminal_leaves_no_session` | 15s | Shared `Deadline`; the owned child is still killed and reaped, and the panic now carries the multiplier. |
| `squad-cli/tests/ux_r4_recovery.rs` | `until` | 30s | Shared async timeout; the failure message still dumps the work table. |
| `squad-tui/tests/ux_r4_terminal.rs` | `a_copy_request_is_written_to_the_terminal`, `copy_a_reply` | 15s each | The unbounded wait for demo records is now bounded by the shared timeout. |
| `squad-tui/tests/ux_r4_terminal.rs` | signal PTY driver (Python) | 40s | The driver's deadline is multiplied by `SQUAD_TEST_TIMEOUT_MULTIPLIER`. |
| `squad-tui/src/terminal.rs` | `process_exit_waits_for_the_competing_restoration_to_finish` | 1s (x2) | Completion waits scale with the multiplier; the 20ms "must still be waiting" window is unchanged. |

Retained on purpose: `leftover_slow_catalog_has_no_completion_delay` (5s) asserts the catalog
does not inherit a 10s delay, so scaling it would loosen the assertion; the `ux_r4_speed`
`Instant` timings are measurements, not waits; the `ux_r4_terminal` 300ms held-key sleep,
600ms and 50ms stimuli, the clipboard-tool 200ms/3s limits and the fake-clock timestamps are
product timing contracts or scheduled stimuli.

### Added in the v0.7.0 line

Waits written on the v0.7.0 branches before the shared helper reached them now use it too
(budgets unchanged; the multiplier applies only where a test waits for something to finish):

| Location | Waiting helper/test | Base budget | Change |
|---|---|---|---|
| `squad-cli/tests/free_judge.rs` | `shipped_free_config_reaches_a_verdict_for_every_member_pair` | 15s | Shared async timeout. |
| `squad-cli/tests/mcp.rs` | five contest-status polls (`offline_empty_directory_tournament_estimates_and_resumed_details`, the two ordinary-question tests, the peer-jury test) | 60s, 15s, 5s, 15s, 15s | Shared async timeout. |
| `squad-cli/tests/offline_fixture.rs` | `stream_barrier_holds_finish_until_explicit_release` (first-token and drain reads) | 3s each | Shared async timeout. |
| `squad-cli/tests/onramp.rs` | `review_cancelled_paid_scan_releases_inflight_holds` | 5s | Shared async timeout. |
| `squad-cli/tests/pty.rs` | reader EOF drain, requests reaching the fixture, room lease release, opener pid file | 30s, 30s, 30s, 5s | Shared `Deadline` or timeout. |
| `squad-cli/tests/release.rs` | `executable_ready` launch retry window | 1s | Shared `Deadline`. |
| `squad-tui/tests/event_loop_shell.rs` | terminal-failure case | 3s | Shared async timeout. |

Left strict on purpose (product timing contracts, so scaling them would loosen the assertion):

- `squad-cli/tests/pty.rs` `wait_hangup` (5s) and the stdin-EOF exit check (5s): Squad must exit
  by itself within a few seconds of its terminal closing or hanging up.
- `squad-cli/tests/pty.rs` `started.elapsed() < 5s` and `cancel.elapsed() < 5s`: a two-minute
  catalog fetch must never gate terminal output or Ctrl+C.
- `squad-cli/tests/offline_fixture.rs` 100ms read (the held stream must stay silent until released)
  and `squad-agents/tests/catalog.rs` `FETCH_TIMEOUT` measurement (concurrent fetches finish within
  their three-second limit).
- Fixture delays (`set_delay`, scenario stagger) and poll cadences are stimuli, not deadlines.

## Synchronous guards and supervisors

| Location/helper | Base budget | Treatment |
|---|---|---|
| CLI `commands` subprocess completion | 15s | Shared Deadline; kill/reap own child on expiry, report output and multiplier. |
| CLI `release::spawn_and_collect` | caller's seconds (4/10/20/40s) | Shared Deadline; preserve `(Output, timed_out)` and emit timeout diagnostic before kill/reap. |
| CLI `pty::wait_for` | WAIT (30s) | Shared Deadline; retain rendered-screen state. |
| CLI `pty::wait_exit` | WAIT (30s) | Shared Deadline; retain screen state. |
| CLI `pty::drain` | 2s | Shared Deadline bounds best-effort quiet-byte draining; five stable polls still finish early. |
| CLI `pty` provider-request wait | WAIT (30s) | Shared Deadline; retain screen state. |
| CLI `pty` divider-color wait | WAIT (30s) | Shared Deadline; retain final exact color assertion. |
| Store WAL lifecycle subprocess | 20s | Shared Deadline; kill/reap owned child; report pending subprocess. |
| Core `lease_renewal` running/renewal polls | 20s real time | Shared Deadline; retain status/lease checks and paused product-time cadence. |
| Core `mode_recovery` crash/restart loop | 90s real time | Shared Deadline; report label and served/seen counts. 500ms crash observation unchanged. Shutdown deadline errors now fail instead of being discarded. |
| Shared `support/pty_deadline::run_test` | 60s | Same multiplier from shared helper, passed to Python supervisor; owned process cleanup unchanged. |
| Shared `support/pty_deadline::run_command` | caller budget | Unchanged: tests exercise this supervisor's timing and process cleanup as product behavior. |

## Delays and timing checks deliberately retained

Negative observation windows must allow late activity before checking its absence;
turning these into an immediate predicate would weaken the tests. They do not
wait for successful completion:

- Core `agents_worker`: 150ms OneShot silence and completed-work non-replay.
- Core `census_workflows`, `crosscheck_room`, `decide_workflows`, `grill_workflows`:
  50/100/150ms completed-contest restart non-replay windows.
- Core `e2e_room`: 150ms duplicate-request non-replay window.
- CLI `sessions`: 100ms resumed-session non-replay window.
- Core `grill_workflows`, `blow_it_up_workflows`, `room_clear`: 2200ms delayed
  result rejection windows after stop/clear.
- Core `forecast_workflows` (900ms) and `forge_workflows` (700ms): late-result
  rejection after stop; `probe_workflows` (50ms): no premature report.
- CLI `pty` (400ms): late terminal replies must not leak into typed text.
- Core inline accounting poisoned-row test (300ms): reconciler must remain alive.
- Agents cancellation helper (100ms): cancel an already running stream; its
  completion is separately bounded by the shared helper.
- CLI release interrupt fixture (500ms): stimulus timing after durable admission.
- Agent fake HTTP/fragment peers and offline scenarios: response/chunk delays,
  including the intentional 3600s accounting stall, are stimuli, not test deadlines.
- Store `second_store_open_waits_for_the_active_writer` (300ms) releases the
  deliberately held writer; CLI `cli_errors` (5ms) paces fixture replies.
- CLI `send` (200ms), TUI event-loop/effects fixtures (2/10/50/100ms, 5/5.3s):
  scheduled stimuli or fixture lifetime/channel close, not completion guards.
- CLI streaming-memory audit: 1800s soak duration, 10s sampling; its 60s per-wave
  completion guard is shared. These are opt-in resource measurements.
- SQLite busy-handler timeouts (zero, 2s, 5s), HTTP client accounting timeout
  (80ms), inline OAuth cache-hit timeout (100ms),
  TUI 300ms held-key expiry assertion and terminal probe/hold fake-clock timestamps, performance elapsed assertions,
  lease durations, worker retries and product transport deadlines remain strict.
  The Python PTY supervisor retains its 2s inspection/reaping cleanup bounds
  after an already-failed primary deadline; these cannot make a passing test fail.
- Bounded `for` loops in workflow driver tests step deterministic state machines
  or generate test data; they do not wait on background work. Their iteration
  counts and assertions remain unchanged.

Production files were searched too. Runtime/provider shutdown, attempt, lease,
reconciliation, session-lock, terminal-probe and UI frame deadlines are product
contracts and do not use the multiplier. `squad-test-support` is only a dev dependency.

The release metadata gate now explicitly includes the seventh workspace package,
checks the same metadata and versioned dependencies for it, and additionally
asserts that the test-support crate is private. Existing release checks remain.

## Validation

Measured on dev2, 2026-11-30, with `SQUAD_TEST_TIMEOUT_MULTIPLIER=10`,
`RUST_TEST_THREADS=1` and `OPENROUTER_API_KEY` empty. Two waves launched 30
processes each: ten complete copies of each binary per wave. Each copy used
`--test-threads=1`; no case was filtered and no run was retried. Other services
remained active; the doctest gate and four-job final Clippy check ran near the
start of the measurement. The binary metadata and context record identify code
commit `fd99720dc55bace59159e8110446742ccf39836f`.

| Binary | Failures / runs | Binary wall time range |
|---|---|---|
| `offline_fixture` | **0/20** | 82.53–85.23s |
| `tune_workflows` | **0/20** | 73.22–77.46s |
| `decide_workflows` | **0/20** | 17.61–21.65s |

The measurement lasted 170s. Sampled one-minute load peaked at 34.06
on 32 logical CPUs; minimum available RAM was 19.18 GiB. Swap was already
full before testing. No OOM was deliberately induced. The preliminary smoke
used `stress-ng --cpu 32 --vm 1 --vm-bytes 1G --vm-keep --timeout 180s`;
its 180s pressure process and test processes were tracked by PID. That smoke
caught a new proof-fixture setup error (two members where tune requires three),
which was fixed before the final measured 60 runs. No product assertion failed
in that smoke. Only processes started by this task were stopped.

On 2026-11-30 the final run wrote logs, binary SHA256s, load samples and
individual exit codes to `/tmp/squad-ci-contention-final/`. The run used
`/tmp/squad-contention-final.py`, outside the build directory.

The deliberately stalled proof uses commit-only admission of a real three-member
OneShot tune contest, with no wake. Its isolated child exits unsuccessfully at
multiplier 1 and the parent checks the full diagnostic. Observed output:

```text
timed out waiting for deliberately stalled tune contest to complete after 100ms (SQUAD_TEST_TIMEOUT_MULTIPLIER=1); state: completion still pending; last observed state: [("tune.cases", "queued"), ("tune.cases", "queued"), ("tune.cases", "queued")]
```

The shorter base budget keeps this regression check fast; it uses the same
`Deadline` and multiplier implementation as the 15s and 90s guards. The 2026-11-30 proof wrote its raw
output to `/tmp/squad-stalled-proof.log`.

There is no behavioral failure or persistently stuck workflow in these samples.
A separate multiplier-1 `happy_prd` probe passed in **35.28s wall / 35.05s user
CPU / 0.13s system**, peaking at 66,364 KiB RSS. The debug PRD fixture therefore
has substantial CPU cost in addition to scheduling pressure. This is a useful
profiling candidate for the speed branch's optimization work; it does not prove
a release-mode product performance regression. The 2026-11-30 probe wrote raw evidence to
`/tmp/squad-prd-profile.log`. No assertion was relaxed to accommodate that cost.
The contention test covers CPU/scheduler load, not recovery from host-wide memory
exhaustion. Product timing/performance assertions remain strict.

The first workspace run also caught a proof-harness integration error:
`isolation` and `mode_recovery` include `tune_workflows.rs` as fixture code and
replace its Tokio test attribute with instrumentation. A plain Rust test
attribute accidentally registered the proof inside both fixture modules.
The proof now uses the same Tokio test convention as the other workflow tests,
so it remains registered in its own binary and is an ordinary fixture function
in the include sites. No test was newly ignored or flaky-retried.

Final Linux validation on the implementation commit:

- `cargo nextest run --workspace --offline --locked --profile ci`: **2,116 passed**,
  zero failures/retries, four pre-existing skipped entries, two slow reports;
  test execution took 1,540.543s. The corrected proof was registered once and passed.
- `cargo test --workspace --doc --offline --locked`: passed across seven crates
  (there are currently zero runnable doctest cases).
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: passed.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- Focused final HTTP/PTY checks passed: MCP 7, CLI PTY 12, TUI PTY/supervisor 3.
  Its existing ignored subprocess entry is exercised through the parent test.

All Cargo commands used four build jobs; nested Cargo validation inherited
`CARGO_NET_OFFLINE=true`. Only Linux was rerun here. `cargo clean` is the final
workspace cleanup; logs and the measurement driver stay outside the target tree.

## Leftover `squad` processes from PTY tests (release/v0.6.0)

A strict gate run on release/v0.6.0 left three orphaned `squad` processes using a full core
each. Cause: the `Pty` helper in `squad-cli/tests/pty.rs` had no cleanup, and tests that send
Ctrl+C and return without awaiting the exit (for example
`an_explicit_theme_or_no_color_never_asks_the_terminal_anything`) dropped it while the child was
still running. With its terminal gone and no hangup delivered, the child kept spinning (the known
0.6.0 issue in CHANGELOG.md). `Pty` now kills and reaps a child that is still alive when it is
dropped; tests that already wait for the exit are unaffected. Before the fix a run of the `pty`
binary left three such processes; after it, none.

On v0.7.0 the root cause is fixed in the product: `squad` exits promptly when its terminal closes,
hangs up or a terminating signal arrives, and the test above waits for that exit. The v0.7.0 `Pty`
helper therefore keeps its stricter drop: it kills and reaps a child that is still alive (so a
failing test never leaves a spinning process) and then fails the test with "PTY test left a running
child", which is the check that the product exits by itself. It replaces the more forgiving
kill-and-reap helper from release/v0.6.0, which only existed because 0.6.0 had the leak.
