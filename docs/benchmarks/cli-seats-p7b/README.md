# Phase 7b debate routing evidence

The preceding implementation's native run completed on 2026-12-15 after the consent-key, alternative-chain and terminal approval guards. The receipt below names the measured code commit; this documentation-only receipt update follows it. A second run on final head `b5a4876fad36` completed with three native calls and zero OpenRouter micros. Local cache paths are not needed to assess this summary.

| Measurement | Native run |
|---|---|
| Measured code commit | `43d790e1f83dcad6035e3e838d190e446f429e86` |
| Release binary SHA-256 | `8b1dc09b762e836986e0ba9754d8adac01aaabe5f7f4a98bbd2c2d245180b18c` |
| A / B / judge | Muse 1.4.28 default / Claude Code 2.1.346 haiku / Muse default |
| Rounds / completed turns | 1 / 2 plus parsed ruling |
| CLI calls / OpenRouter micros | 3 / 0 |
| Ruling | A wins, A 8–B 6 |
| Saved log SHA-256 | `2e8f98e3b634f7431e0a8fdae0eb4f1b9fc5ce30391921581837a38ed62cfb90` |
| Authentication | Temporary Muse login-only copy; Claude private seat token; no real Claude login or `--bare` |

The replacement final-pass checks retain completed turns on planning failure, record changed price approval, reject stale quote answers, and clear judge/summary web recovery state. Clean $0 routed quotes require consent under YOLO in both interfaces. No-seat race fixes (late quote Decline and web Stop id invalidation) are intentional and regression-tested; frozen golden and DOM output remains unchanged.

The routed actor is separate to preserve the original no-seat event/screen
sequence. Both actors share bounded quote request construction and pricing;
turn ordering, blind judging, recovery, money settlement and actual-backend
saving must stay in sync. D17 counts the largest fallback bound once per routed
role. Later paid turns on a role that used that bound require a fresh approval.
OpenRouter debaters in mixed rosters retain configured fallback-model chains. CLI-seat roles retain their picked model and Back → Check again on later paid turns. Failures before any completed turn return to the prompt without an empty saved log. No-seat events emit recovery clearing only when pending; the frozen goldens and browser DOM stay unchanged.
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
| 7.7 real debate | Three admitted native plan calls, saved log and the commit/binary/counter summary above |

The measured verification includes fmt, strict workspace Clippy, workspace Nextest, Python including real PTY checks, TypeScript and CI-style Playwright with no-seat DOM parity. The preceding closing head `b5a4876fad36` passed 1,199 Linux Nextest tests (13 existing skips), 1,156 macOS tests (11 existing skips), 47 Python tests (including 13 PTY tests), TypeScript, and 85 Chromium Playwright tests without retries. All four hosted jobs passed. Offline fixtures establish behavior; the native run above establishes real admission.


## Closing review-fix verification

The merged implementation `8d4364d49` includes phase 7a from main
`bc8866579` and the later-turn consent, empty-log, no-seat event and menu fixes.
All closing checks ran on dev3, one build at a time. This receipt-only update
follows that measured implementation; its executable and test sources are unchanged.

| Closing gate | Result |
|---|---|
| Formatting | `cargo fmt --all --check` passed |
| Strict Clippy | Workspace/all targets, warnings denied: passed |
| Workspace Nextest | 1,228 passed, 0 failed, 14 existing skips |
| Python suites | 47 passed, including all 13 real PTY tests |
| Release build / doctor | Passed |
| TypeScript | Passed |
| Chromium Playwright | 90 passed, no retries, including full no-seat DOM parity |
| Frozen output | Eight goldens and index.html byte-identical to baseline `230329047` |

The two-round paid-override regression fails with the old turn implementation
and passes with the fix: round-1 quota, picked-model override, round-2 consent,
Back to choices, Check again, ordered completion, no configured-alternative call.
The existing preflight paid-failure regression also passes; the earlier-CLI note
is rebuilt only for consent. Other new checks cover pre-turn refusal without an
empty log, no-seat recovery frames, the alternatives title and one Back on Pick a seat.
