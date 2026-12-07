# Self-review findings ledger (fix/selfreview-wins, base 557c048b5)

| ID | Verdict | Evidence |
|---|---|---|
| F1, F2, F17, F18, F19, F20, F21, F37, F45 | already fixed | Fixed elsewhere per brief. |
| F3 | deferred | engine.rs: price the repair chain in `extra_line`. |
| F4 | deferred | app.rs / engine.rs: stamp Submit/Prepare/Approve with request ids. |
| F5 | fixed (partly) | `Defaults::from_env` now uses `config::select_file` + `parse_env` (./.env, else config-dir .env); `env_value` deleted; new `from_file` / `from_entries`. Tests `the_env_reader_handles_export_quotes_and_comments`, `an_explicit_env_file_feeds_the_debate_defaults`. Deferred: app.rs should call `Defaults::from_file(config.env_file)` so `--env-file` is honoured. |
| F6 | deferred | app.rs: `start_new_plan()` helper for `n` and finale_act(4). |
| F7 | deferred | engine.rs: stage-aware fit allowance. |
| F8 | deferred | openrouter.rs: timeout on error-body read. |
| F9 | fixed | debate/runner.rs Approve takes the old `Run`, sends stop, `release_pool`. Test `a_second_approve_stops_the_first_run_instead_of_orphaning_it` (tests/debate_flow.rs). |
| F10 | deferred | app.rs: `v` key arm on the Blow it up tab. |
| F11 | fixed | files.rs `read_member` sorts `-via-` files by mtime, newest first. Test `a_reopened_run_prefers_the_newest_fallback_prd`. |
| F12 | deferred | engine.rs: label combine sources from `used`. |
| F13 | fixed | runner.rs `let prepaid = take(..)` passed to the summary Call. Covered by the debate flow tests (no isolated test: needs a short pool). |
| F14 | deferred | engine.rs: drop fallbacks equal to earlier models. |
| F15 | not real | `python3 scripts/release-notes.py v1.0.0` succeeds on the full checkout (CHANGELOG.md exists). Hardened: OSError now prints "Release blocked" instead of a traceback; `scripts/test_release_notes.py` (4 tests). CI hook for the test is deferred (.github). |
| F16 | deferred | app.rs, debate/view.rs: pin the total line on the price screen. |
| F22 | fixed | codepack.rs `secret_in`: Stripe sk_/rk_live_, npm_, JWT, URL credentials, password-style assignments; `credentials.{yaml,yml,toml}` by name. Test `more_credential_shapes_are_caught_and_their_controls_are_not` (positives + negatives). README wording deferred (README not mine). |
| F23 | fixed (part) | Pack header says content is evidence, not instructions, and ends with `=== END OF CODE PACK ===` (test `the_pack_says_its_text_is_evidence_not_instructions`); hand-off prompts now require approval of the change plan and drop "never stop to ask" (test `the_agent_prompts_ask_for_plan_approval...`). Deferred: openrouter.rs role/caching experiment. |
| F24 | fixed | `find_review_prd` checks run.json `code.repo` against the repo (older folders without a record still match by name). Test `a_review_from_another_repository_with_the_same_folder_name_is_not_matched`. |
| F25 | fixed | config.rs: `InsecureBaseUrl` for non-HTTPS unless loopback; `redact` handles any non-empty key. Tests `a_plain_http_base_url_is_refused_unless_it_is_this_machine`, `a_short_key_is_still_redacted`. |
| F26 | deferred | install.sh `checksum_from_file` filename match (outside my files). |
| F27 | fixed | handoff.rs `OSC52_MAX_BYTES` = 75,000; `Copied::TooLarge` points to `s`. Test `a_huge_prompt_is_never_written_as_one_osc52_escape`. |
| F28 | fixed (Unix) | codepack.rs `read_pinned`: `O_NOFOLLOW` open, dev/ino must equal the verified canonical path, size-limited read; libc added under `cfg(unix)` (Cargo.toml + Cargo.lock). Test `a_file_swapped_for_a_symlink_after_the_checks_is_not_read`. Non-Unix keeps the old checks. |
| F29 | deferred | app.rs `reader_text` clone per frame; debate/saved.rs clones `log`/`summary` per frame (viewer owns the fields; borrow-split change is in the viewer state). stream.rs attempt retention left as designed. |
| F30 | deferred | `Pack::text` as `Arc<String>` touches engine.rs and every consumer; spawn_blocking write is in engine.rs. |
| F31 | fixed | codepack.rs body pre-sized, `writeln!` instead of `format!` per line. Covered by the existing pack tests. |
| F32, F33 | deferred | app.rs; squad-ui fx/battle.rs. |
| F34 | fixed | `Rule.literal`: wildcard-free patterns compare as strings, skipping the glob. Test `literal_gitignore_rules_match_like_globs`. |
| F35, F36 | deferred | Architecture refactors (app.rs split, merging the three stream reducers) are larger than one fix and out of scope for this wave. |
| F38, F39, F40, F41 | deferred | app.rs / money.rs / plain.rs consolidation, squad-ui markdown, engine+app tally, modes.rs `tag`. |
| F42 | deferred | NOTICE path fix (one line, outside my files). |
| F43 | deferred | codeui.rs label text. |
| F44 | deferred | tests/code_screens.rs scan-helper test (belongs with the F1 owner). |
| F46 | fixed | rules.rs test now injects the process getter and asserts exact values. |
| F47 | deferred | screens.rs / milestone.rs tests are not mine. The git-dependent codepack tests are left running (an `#[ignore]` would stop them running by default). |
| F48, F49 | deferred | squad-ui fx/battle.rs tests. |
| F50, F52, F55 | deferred | tests/flow.rs, tests/screens.rs. F52's second-Approve case is covered by the F9 test above. |
| F51 | partly fixed | New tests for F25 and the Defaults/env paths above; the ledger and setup cases live with the money/setup owners. |
| F53 | deferred | .github/workflows/ci.yml installer checks. |
| F54 | deferred | tests/support/mod.rs fixture sharing. |

## Deferred findings, wave 2 (fix/selfreview-engine)

| ID | Verdict | Evidence |
|---|---|---|
| F3 | fixed | `extra_line` prices the repair chain. Covered by the quote tests; the pricing is exercised by every priced run. |
| F7 | fixed | `allowance` + `MEMBER_FIT_OUTPUT_TOKENS`; test `the_answer_allowance_is_the_stage_minimum_unless_the_model_caps_lower`. |
| F8 | fixed | `read_error_body`; test `a_stalled_error_body_gives_up_instead_of_hanging`. |
| F12 | fixed | `Shared::finished` labels from `used`. |
| F14 | fixed | `distinct_models` in `run_chain_skippable`; test `a_fallback_equal_to_an_earlier_model_is_dropped`. |
| F26 | fixed | `checksum_from_file` matches the archive name; `scripts/test_install.sh`. |
| F30 | fixed | `Pack::text` is `Arc<String>`; pack files written in `spawn_blocking`. |
| F42 | fixed | NOTICE path corrected. |
| F53 | fixed | CI job `scripts`. |
