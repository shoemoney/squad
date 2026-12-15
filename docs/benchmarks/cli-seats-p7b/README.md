# Phase 7b debate routing evidence

On 2026-12-14, the Linux release binary at `9c59e001a7bf6467c42a7a4cf57716c786f8dd8d`
completed a real one-round debate on dev3 and saved its debate log. A used Muse
Code 1.4.28 (1.4.28-R10562.1), CLI default; B and the judge used Claude Code
2.1.346, `haiku`. All three calls completed with valid framing. The blind ruling
parsed successfully (B, 7–8); both turns and the ruling were saved. The durable
CLI counter records exactly three calls. OpenRouter session spend was 0 micros;
no paid fallback choice was made. The run used a $0 OpenRouter cap and `fail`
policy, a temporary Muse login-only copy and Claude's private seat token in the
process environment. No real Claude login or `--bare` was used. Login copies and
runtime workspaces were removed after process cleanup.

Private evidence is outside this repository under
`/data/cache/cli-seats/evidence-p7b/real/`: `milestones.json` binds the source head,
quote, final role states, saved path and zero spend; `private/runs/cli-calls.json`
records the three counted spawns. The generated transcript stays there. A prior
debug-binary attempt was cancelled during integrity work before its first
counted model call; it is retained separately as `real-debug-cancelled/`.

## Review round 1

The original receipt above predates the review repairs and its judge header was
incorrect. The replacement final-head native receipt is outside the repository
at `/data/cache/cli-seats/evidence-p7b/r1fix/real/milestones.json`. It records the
pushed source commit and binary SHA-256 alongside the actual A/B/judge backends,
saved readable ruling, CLI counter and OpenRouter spend. Gate results and
inspected screen paths are in `r1fix/final-report.md`. Historical receipts are
retained separately and are not final-head proof.

The routed actor is separate to preserve the original no-seat event/screen
sequence. Both actors share bounded quote request construction and pricing;
turn ordering, blind judging, recovery, money settlement and actual-backend
saving must stay in sync. D17 counts the largest fallback bound once per routed
role. Later paid turns on a role that used that bound require a fresh approval.
OpenRouter debaters in mixed rosters retain configured fallback-model chains.
Every routed quote, including $0, pauses YOLO to show plan-quota disclosures.

Additional regression checks: `final_turn_end_decision_cannot_answer_later_judge_recovery`,
`mixed_roster_openrouter_failure_uses_only_configured_fallbacks`,
`multiround_recheck_preserves_turn_order_and_blind_prompts`,
`d17_multiround_counts_maximum_bound_once_per_routed_role`,
`debate_stop_reaps_running_cli_process_group`,
`debate_stop_cancels_preflight_probe_before_any_model_call`,
`debate_guard_rejects_writer_only_clis_before_any_spawn`,
`summary_estimate_does_not_redirect_pending_debate_approval`,
`hard_plan_error_after_a_turn_never_calls_judge_or_reports_finished`,
`poisoned_debate_ledger_is_reported_as_storage_failure`,
`debate_prepare_respects_run_seat_off_and_design_bypass`, and
`shared_quote_builder_preserves_original_no_seat_price_arithmetic`.

## Decisions

- Gemini and Antigravity retain PRD-writer-only admission. Debate A/B/Judge and
  summary are separate roles; no admission was widened.
- Debate `fallbacks` uses the same chosen role model as `openrouter`, rather than
  member fallback configuration. Custom choices are preserved. The summary uses
  the chosen leader. Only explicit paid policies include the routed bound before
  the initial approval; `ask` and `fail` require a new priced approval.
- Seat-enabled debates use a separate actor and decision channel in the existing
  runner. OpenRouter-only debates retain the original implementation. Current-id
  seat issues and consent events are handled by the terminal and web debate
  screens; Check again reprices the same step and retains earlier turns.
- Terminal seat pricing keeps the total and numbered Approve/Cancel choices
  visible while quota, baseline, model/version and Muse notices can be scrolled.
  Failure lists keep their numbered exit visible at 80×24.

## Named acceptance checks

| Plan DONE | Check |
|---|---|
| 7.5 routed quote, baseline, retry split and D17 | `debate_d17_bound_counts_routed_fallback_once_and_retries_only_openrouter` |
| 7.6 saved fake log, no paid turns, blind judge | `one_round_fake_debate_saves_log_without_openrouter_turns_and_blind_judge` |
| 7.6 A/B/judge/summary quota, no spend before choice, chosen model | `debate_quota_rows_pause_ask_and_fail_until_priced_chosen_model_consent`; four browser `Phase 7b case 34/38` cases |
| 7.5/7.6 case 38 same step and one new spawn | `debate_recheck_resumes_same_turn_once_and_keeps_current_id_case38`; `debate_preflight_fallback_is_priced_once_and_recheck_spawns_once` |
| 7.6 case 34 and current-id TUI/web actions | `debate_seat_lists_case34_case38_keep_current_id_and_use_debate_channel`; `debate_judge_summary_case34_case38_web_lists_and_actions_are_current_id` |
| Debate assignment and disable | `debate_assignment_keys_keep_settings_and_preserve_writer_only_limits`; two real PTY debate tests; browser `Phase 7b: assign A B judge, save a one-round CLI log, zero OpenRouter turns` |
| 7.7 real debate | Three admitted native plan calls, saved log and milestone/counter records above |

Gate logs, terminal/browser captures and their inspection manifest are retained
under `/data/cache/cli-seats/evidence-p7b/`. Full-gate counts and final pushed head
are reported separately; an offline fixture is not evidence of native admission.
