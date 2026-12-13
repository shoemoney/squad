# CLI seats Phase 1 verification

Phase 1 only: foundations, dark. All eight kinds are unadmitted; all model generation
still uses OpenRouter. No live model call, login/logout, real CLI login-folder read,
Docker daemon or networking manager was used. No PR was opened; the coordinator
owns PR creation.

Base: origin/main 051b66ba1. Branch: feat/cli-seats-p1.
Golden commit: 66222f93e, before the first engine change.
The only engine change is a default-None CLI outcome on an existing error literal.

## Acceptance evidence

Test names below use their unique suffix unless ambiguity requires a module name.

| Step | Implementation | Tests proving it |
| --- | --- | --- |
| 1.0 | Committed idea, Code Review and Feature quote/request goldens, code-mode notes; tests read fixtures | no_seats_idea_golden; no_seats_code_modes_golden |
| 1.1 | Runtime tempfile and Tokio process support; safe Unix process_group | echo_spawns_in_own_group_and_reads_output; release build |
| 1.2 | Kind/settings/pin/router types; every kind unadmitted; test-only Codex allow-list draft checked against captured help | an_unadmitted_kind_has_no_argv; a_model_starting_with_a_dash_is_refused; argv_is_allow_listed_for_every_admitted_kind |
| 1.3 | Seat config, named errors, full syntactic pin fields, independent seats.env overlay, process precedence, timeout bounds | known_unadmitted_kind_loads_despite_launch_file; seat_errors_name_the_key; seats_env_wins_over_the_selected_file; incomplete_pins_are_absent; the_cli_timeout_clamps_to_1800; defaults_have_no_seats_or_off_gate |
| 1.4 | Exact role/prefix filtering before own-key exception; lower-only launch cap and off flag that survives later false values; setup strips foreign seat lines | exact_kill_switch_and_seat_prefix_trust; a_launch_file_can_only_lower_the_call_cap; setup_drops_foreign_seat_lines_but_keeps_safer_limits; existing config/setup trust tests |
| 1.4L | Cancellable std::fs advisory lock, same OS lock as the ledger pattern; independent processes | two_processes_serialize; cancelled_waiter_returns_without_work |
| 1.4a | Private roots/homes/profiles, empty child env, managed-layer refusal/relocation, credential lock/copy/refresh/conflict handling, task-owned group cleanup, CallError.cli | root_and_every_ancestor_marker_refuse; system_paths_refuse_and_relocated_layers_are_owned; owned_profiles_match_the_matrix; child_env_has_no_keys; direct_spawn_ignores_runtime_path_and_strips_injection; two_credential_processes_refresh_in_sequence; rotating_credentials_serialize_copy_through_writeback; writeback_conflict_preserves_real_login; exit_timeout_cancel_and_drop_kill_grandchildren; openrouter_errors_have_no_cli_outcome |
| 1.5 | Nonexecuting discovery, typed path validation, explicit version confirmation returning a draft pin, canonical pinned interpreter, atomic seat-line save | listing_executes_nothing; relative_path_entries_and_repo_binaries_are_refused; confirm_applies_the_path_rules; repo_interpreters_fail; confirm_pin_roundtrip_and_interpreter_change; a_changed_file_breaks_the_pin; hanging_version_times_out_and_reaps_group; direct_spawn_ignores_runtime_path_and_strips_injection |
| 1.6 | Flag/auth contract and outcomes, 10-second combined probe deadline, no production admission bypass | synthetic_health_checks_flags_auth_and_probe_argv; missing_login_and_unsafe_root_have_distinct_outcomes; missing_pin_fields_are_unconfirmed; a_hanging_probe_times_out; a_removed_required_flag_fails_the_contract; only_a_plan_login_runs; only_timeout_and_unknown_exit_retry; stderr_is_classified; io_error_has_workspace_message_only |
| 1.7 | doctor --seats, ignored/shadowed line notes, explicit dark backend/pin/version/flags/auth, read-only daily record | no_seats_passes_and_fake_config_is_dark; today_is_read_only_and_corruption_refuses; real release-binary output below |
| 1.8 | Gate applied in actual MCP Backend::new and web::start; user off flag preserved | surface_gates (MCP/remote web true; TUI/local web false) |
| 1.9 | .env.example block, docs/cli-seats.md, README and Unreleased CHANGELOG state foundations/nothing enabled/OpenRouter default | files reviewed; committed with this phase |

The injected-environment test starts another copy of the test executable with
NODE_OPTIONS, LD_PRELOAD and a synthetic provider key present in its parent env.
Its fake shell interpreter observes all three unset, so removal of env_clear fails
the test. The process cleanup fixture checks exit, timeout, cancellation and a
dropped waiting task; no running fake grandchild or scratch directory remains.

## Final gates

On dev3. The observed 1-minute load was below 24 before each full build.

```sh
export CARGO_TARGET_DIR=/data/cache/targets/cli-seats-p1 CARGO_BUILD_JOBS=12
cargo fmt --all --check
nice -n 10 cargo clippy --workspace --all-targets -- -D warnings
nice -n 10 cargo nextest run --workspace -j 8
nice -n 10 cargo build --release -p squad-cli
```

- Formatting: exit 0.
- Clippy: exit 0; warnings denied.
- Workspace: **702 passed, 0 failed, 4 skipped**, across 19 binaries.
- Release build: exit 0.
- Four skipped tests are the pre-existing ignored exhaustive size sweeps in
  code_screens, debate_screens, squad-ui fx/battle and fx/milestone. No test was
  weakened, deleted, newly ignored or filtered out of the workspace gate.

Logs on the implementation box:
- /tmp/cli-seats-p1-clippy-final.log
- /tmp/cli-seats-p1-workspace-final.log
- /tmp/cli-seats-p1-release-final.log

## Real doctor output

Both runs used the compiled release binary, an empty inherited environment,
synthetic OPENROUTER_API_KEY and temporary HOME/config/data paths. The working
directory was /tmp. Neither temporary home had any CLI login. The second case
contained only SQUAD_SEAT_GPT=codex in its config-folder seats.env. Both exited 0.

No seats:

```text
Squad doctor
info Env file: none found (using the process environment and defaults); `squad setup` creates one
OK   OPENROUTER_API_KEY: set (20 characters)
info Member gemini: ~google/gemini-neon-latest
info Member gpt: ~openai/gpt-sol-latest
info Member grok: ~x-ai/grok-latest
info Member haiku: ~anthropic/claude-haiku-latest
info Member kimi: ~moonshotai/kimi-pro-latest
info Squad Leader: ~anthropic/claude-opus-latest
info Format repair model: ~anthropic/claude-haiku-latest
info Fallback models: ~anthropic/claude-haiku-latest
info Daily cap: $150.00 (SQUAD_DAILY_MAX_USD)
info Data directory: /tmp/cli-seats-p1-doctor-evidence/none/data
OK   CLI seats: none configured; all seats on OpenRouter
info Terminal: not an interactive terminal; run squad in a terminal window
info Online checks: not run (use --online)
Overall: PASS
Next: Keep OpenRouter (recommended): run squad. Inspect again: squad doctor --seats. Exit: this command has finished.
```

One temporary configured seat:

```text
Squad doctor
info Env file: none found (using the process environment and defaults); `squad setup` creates one
OK   OPENROUTER_API_KEY: set (20 characters)
info Member gemini: ~google/gemini-neon-latest
info Member gpt: ~openai/gpt-sol-latest
info Member grok: ~x-ai/grok-latest
info Member haiku: ~anthropic/claude-haiku-latest
info Member kimi: ~moonshotai/kimi-pro-latest
info Squad Leader: ~anthropic/claude-opus-latest
info Format repair model: ~anthropic/claude-haiku-latest
info Fallback models: ~anthropic/claude-haiku-latest
info Daily cap: $150.00 (SQUAD_DAILY_MAX_USD)
info Data directory: /tmp/cli-seats-p1-doctor-evidence/fake/data
info CLI seats: foundations, nothing enabled; OpenRouter stays the default
info member:gpt: codex (configured); effective backend OpenRouter; pin unconfirmed; version not pinned; flags not probed; auth unknown; not admitted: tool denial, config isolation, plan login, credential refresh and process cleanup not proven
info CLI calls today: 0 of 200 (SQUAD_CLI_DAILY_MAX_CALLS)
info Terminal: not an interactive terminal; run squad in a terminal window
info Online checks: not run (use --online)
Overall: PASS
Next: Keep OpenRouter (recommended): run squad. Inspect again: squad doctor --seats. Exit: this command has finished.
```

The exact command shape was:

```sh
env -i HOME=/tmp/cli-seats-p1-doctor-evidence/none/home \
  XDG_CONFIG_HOME=/tmp/cli-seats-p1-doctor-evidence/none/config \
  SQUAD_DATA_DIR=/tmp/cli-seats-p1-doctor-evidence/none/data \
  OPENROUTER_API_KEY=fixture-key-abcdefgh \
  /data/cache/targets/cli-seats-p1/release/squad doctor --seats
```

For the second run, replace each /none/ with /fake/.

## Deviations and explicit boundaries

- The first golden commit covers idea, review and feature, rather than a separate
  golden for design and debate. Their existing regression suites pass unchanged;
  no design/debate pricing, prompts or dispatch were edited. Separate design/debate
  goldens remain a coverage limitation.
- The public from_entries signature is retained to avoid changing all callers.
  load uses an internal entry point carrying LaunchLimits; the required merge
  semantics are tested.
- CallCounter::today is async and returns Result instead of a bare u64. This makes
  lock waits cancellable and preserves storage-corruption refusal instead of
  displaying zero.
- Every kind is conservatively serialized while credential rotation is unproven.
  No user-configurable inherited env names are reviewed yet, matching the empty
  initial allow-list in the plan. The fixed base and safety environment is tested.
- Complete launcher-bundle inventories, unknown system layers, real auth parsing,
  keychain/OAuth copying and no-execution effectiveness remain unproven admission
  work. Production credential copying and health status probes for unadmitted kinds
  remain blocked; doctor reports unprobed/unknown rather than running them.
- Interpreter acceptance/replacement is available at the confirmation API as a
  returned pin/replacement path. Interactive picker acceptance is later-phase UI.
- Spawn-count mutation, model dispatch, UI seat selection, live re-proof and user
  enablement were intentionally not added; their phases have not been authorized.

The Phase 1 runtime/config/diagnostic implementation is complete. The explicit
golden coverage limitation above remains; all real admission work is deferred
by design. No PR opened.

