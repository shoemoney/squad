# CLI-seat hardening checks

Phase 8 keeps the supervised seat boundary shared by terminal, local web and
consented stdio MCP. Tests below are executable offline regressions, not claims
that a synthetic CLI qualifies a vendor binary. Native qualification and its
limits live in the [seat guide](cli-seats.md) and [benchmark records](benchmarks/cli-seats-p4/README.md).

Run `cargo nextest run --workspace` on an authorized build host. The following
checks must pass before the MCP change is pushed.

| Property | Tests that enforce it | Failure observed by the test |
| --- | --- | --- |
| Configuration cannot add bypass flags | `claude_command_is_fixed_and_model_cannot_add_flags`, `gemini_command_is_fixed_and_model_cannot_add_flags`, `qwen_command_is_fixed_and_model_cannot_add_flags`, `admitted_muse_uses_only_the_verified_file_command_and_model`, `argv_admission_argument_gates_every_implemented_kind` | Arbitrary model/flag injection is refused; held kinds cannot obtain production argv. |
| Repository paths are never child arguments | `writer_large_pack_argv_env_stream_and_cleanup`, `gemini_argv_uses_stdin_and_requires_a_gemini_call`, `admitted_muse_uses_only_the_verified_file_command_and_model` | Packed text travels through stdin or a private prompt file; cwd/private policy paths are owned scratch paths, not the source repository. |
| Child environments exclude billing keys and injection | `child_env_has_no_keys`, `reviewed_environment_reaches_child_without_unreviewed_values`, `fixed_child_environment_wins_over_reviewed_pass_through`, `parent_system_override_is_refused_and_never_inherited` | OpenRouter/Anthropic API keys and runtime injection variables cannot enter the child; HOME/PATH stay private/fixed. |
| Admitted kinds cannot load user customization | `owned_profiles_match_the_matrix`, `every_kind_refuses_each_system_path_at_use_time`, `root_and_every_ancestor_marker_refuse`, `claude_owned_settings_disable_hooks_mcp_and_each_observed_builtin_plugin`, `claude_native_cancellation_and_system_guard` | Owned profiles disable customization; unsafe system/ancestor/remote settings refuse before dispatch. |
| Cancellation leaves no supervised processes | `exit_timeout_cancel_and_drop_kill_grandchildren`, `bare_control_cancellation_kills_the_whole_group`, `agy_stream_cancellation_reaps_process_group`, `gemini_call_and_health_preflight_cancel_release_home_guard_and_permit`, `cancelling_live_mcp_cli_reaps_process` | Child and TERM-ignoring descendant are reaped; cancellation releases private home and permit. |
| MCP cannot inherit consent from another call | `missing_required_gate_routes_openrouter_and_all_three_run_fake_cli`, `allow_cli_with_http_is_a_parse_refusal`, `changed_seat_map_or_pin_invalidates_receipt`, `unrelated_installation_does_not_change_receipt`, `missing_ceiling_without_effective_seats_keeps_receipt_valid`, `unconfirmed_binary_returns_cli_unhealthy_with_next`, `explicit_fallback_is_priced_and_does_not_grant_the_next_call_consent`, `debate_missing_gates_start_paid_or_quote_only_without_cli` | Any missing dispatch gate uses OpenRouter; HTTP refuses enablement; changed pins/seat maps invalidate receipts; MCP cannot confirm binaries. |
| Muse limitation is disclosed before dispatch | `muse_notices_in_quote_and_start_for_debate_summary_and_leader` | Debate, summary-only and leader-only quotes and starts include the Contributor limitation before model calls. |
| Estimate refusals retain CLI recovery | `leader_integrity_passes_but_size_refusal_keeps_cli_code`, `writer_only_stage_refusal_has_mcp_recovery`, `quota_guidance_distinguishes_own_cap_from_plan_quota`, `mid_debate_paid_consent_is_not_a_health_failure`, `already_paid_debate_seat_price_growth_is_not_new_cli_consent` | Typed later-stage refusals have CLI codes and applicable Next steps; paid consent is distinct from unhealthy seats. |
| Default MCP wire replies retain the original contract | `default_mcp_wire_matches_main_baseline`, `default_wire_matches_normalized_no_seat_baseline`, `debate_without_server_cli_consent_has_identical_wire_and_log` | Quote, roster, quote-only start and started responses match normalized main snapshots; disabled operator seats do not change replies. |
| Whole-run quote notes merge stage prices | `whole_prd_quote_merges_stage_counterfactual_and_saving_notes` | One combined counterfactual, savings estimate and Muse notice per PRD quote. |
| No silent paid fallback | `max_usd_below_remainder_refuses_above_remainder_below_baseline_starts`, `quota_without_fallback_consent_fails_and_saves_files`, `failing_debate_cli_uses_explicit_paid_fallback_and_records_it` | Only the routed OpenRouter remainder gates spend; quota failure retains files without making paid model requests. |

The environment rule excludes API-billing keys, not the explicitly qualified
Claude plan OAuth token: `claude_token_is_private_env_only_and_never_copies_a_shadow_login`
proves its deliberate, private environment-only transport. Qwen's proposed Token
Plan key transport remains unadmitted (`production_qwen_refuses_even_a_qualified_package_and_key`).
No new environment forwarding or argv configuration is introduced by MCP.

Admitted dispatch remains exact-pin and platform bound: Linux Muse, Claude Code,
Workspace Gemini and Antigravity. Muse Contributor-off flag acceptance is proven;
its effective Contributor/training behavior remains unverified by Squad, an
owner-accepted known limitation (signed off by the owner 2026-12-15). Kimi is excluded, Grok and Codex deferred, Qwen unadmitted. MCP consent
cannot change admission, load a custom executable through request arguments, or
relax isolation. USD ceilings bound OpenRouter money, not vendor plan quota;
the existing daily call cap also applies.

The Phase 8 baseline gate passed 1,240 Rust tests, 47 Python tests (including
13 PTY cases), and 91 browser cases. The eight frozen goldens and default DOM
were unchanged. These counts describe that baseline; run the checks above for
current changes. No credentials or raw login data belong in evidence.
