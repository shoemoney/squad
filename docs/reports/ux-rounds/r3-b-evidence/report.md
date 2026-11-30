# R3-B verification — help that answers first

Date: 2026-11-29. Branch: `ux/r3-b-help`. Base: v0.4.0 (`dc7cfd5415129a155384512e746c2912d0d86137`).

1. **Context:** visible surfaces retain priority; live Queued/Running provider work explains ordinary unknown-call counters. Completed calls with missing cost and explicit errors retain recovery help. Composer/mode blocks refresh while open and label completed results accurately.
2. **Compact reader:** question/answer or recovery guidance precedes local keys. The index collapses to one line; Tab opens it. Wrapped row positions and PgDn-more/end indicators remain visible. Enter labels follow topic-opening versus example-insertion ownership. Human UUID/version metadata follows the reference; literal step text in a question stays in the answer block. Global-key viewing cannot insert a hidden mode example, and filter footers offer only controls that work while editing.
3. **Keyboard audit:** canonical rows cover last-recipient insertion, ordinary editing, wheel/click behavior, help search/global keys and current redraw/suspend semantics. Keyboard descriptions come from the binding table.
4. **Lifecycle:** running, human-waiting, complete, complete-with-open-items, failed, stopped, cancelled and unjudged have supported next actions. Committed terminal state fences a stale human prompt. Readback OPEN counts come only from human-facing typed reports; unjudged Debate offers `/judge <id>`.
5. **Search:** exact topic IDs, keys and command tokens precede body matches. `retry` leads to a dedicated retry guide, `Ctrl+J` leads to composer editing, and empty results say `no matches · Backspace to edit`.

## Real offline TUI

The repository launcher ran the real executable against loopback-only `slow` and `human-steps` fixtures, with cleared environments and `--env-file /dev/null`. No live provider calls were made. Both 80×24 and 120×36 slow Survey runs opened F1 while collecting and stayed open through completion. Capture assertions checked the observed help, search and insertion surfaces.

- Healthy progress: [before, 80×24](before-progress-80x24.txt), [after, 80×24](after-progress-80x24.txt), [before, 120×36](before-progress-120x36.txt), [after, 120×36](after-progress-120x36.txt).
- Completion in the same open help: [before, 80×24](before-80x24.txt), [after, 80×24](after-80x24.txt), [before, 120×36](before-120x36.txt), [after, 120×36](after-120x36.txt).
- Human question/answer: [Readback help](after-human-80x24.txt); `/continue` then [complete with open items](after-open-items-80x24.txt).
- Search: [retry first](after-retry-search-80x24.txt), [retry guide](after-retry-topic-80x24.txt), [Ctrl+J first](after-key-search-120x36.txt), [no matches](after-no-matches-80x24.txt), [Backspace edits a command query](after-query-backspace-80x24.txt).
- Example: [Enter insert example](after-example-80x24.txt), [unsent draft](after-inserted-draft-80x24.txt), [Enter in global keys keeps help open](after-global-keys-enter-80x24.txt).

The first implementation counted only Running work. Real fixture progress reproduced the false accounting help because provider starts retain committed Queued state. The regression now covers that actual state plus missing-cost completion and later reconciliation. The final full gate includes this correction. Command-query filters also enter edit mode immediately; the command-entry regression failed before that fix and passed afterward.

## Regression tests and mutations

All 41 tests in `crates/squad-tui/tests/help_coverage.rs` pass. Added tests:

- `help_coverage_healthy_accounting_and_live_completion`
- `help_coverage_answer_first_compact_reader_and_index`
- `help_coverage_human_identifiers_follow_answer`
- `help_coverage_keyboard_audit_is_searchable_and_true`
- `help_coverage_every_lifecycle_has_a_real_next_action`
- `help_coverage_open_items_and_stale_human_refresh`
- `help_coverage_mode_reference_refreshes_without_resetting_reader`
- `help_coverage_search_ranks_exact_keys_and_commands`
- `help_coverage_current_validation_error_outranks_informational_notice`
- `help_coverage_human_examples_parse_and_metadata_is_last`
- `help_coverage_error_fix_precedes_diagnostic_and_requires_retry_target`
- `help_coverage_reader_enter_uses_visible_example_after_leaving_search`
- `help_coverage_queued_provider_work_is_healthy_but_final_unknown_cost_is_not`
- `help_coverage_command_query_edits_immediately_with_backspace`
- `help_coverage_help_controls_globals_never_insert_a_hidden_example`
- `help_coverage_help_controls_filter_footer_only_offers_working_keys`

[Twenty deliberate mutations plus four pre-fix regressions](mutations.md) each caused a running test failure, exit 101; sources were restored after every mutation. Final gate results are recorded below.

## Gate

Passed with exit 0 on dev3 for code commit `2206f0de2f4a3c75612ed771e8e5459b2b3ef674`:

```sh
CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=4 \
CARGO_TARGET_DIR="$PWD/target" RUST_TEST_THREADS=1 \
bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace'
```

Cargo's 331 summaries report **2,017 passes, zero failures and four ignored tests**. These are raw Cargo totals, including nested subprocess summaries. The full help-coverage binary reports **41 passed, zero failed**.

An earlier parallel run exceeded the existing two-second PTY startup assertion. Its isolated rerun passed in 1.84 seconds total, and the final serial workspace run passed the unchanged assertion. Serial fixture execution follows the documented Squad CI approach; no deadlines or assertions were relaxed.

The required `cargo test -p squad-tui -- help_coverage dead_end` check also passed: **34 matched tests**, zero failures (27 help-coverage matches and seven dead-end matches). The full workspace run includes all 41 tests in the help-coverage binary.

`cargo clean` removed **96,160 files / 34.5 GiB** from this worktree’s own target directory after validation. All owned fixture tmux sessions were closed.


## Scope and integration

Outside the brief's source/test territory: required `CHANGELOG.md` bullets and these evidence files under `docs/reports/ux-rounds/r3-b-evidence/`. `App::expire` is the direct caller added to refresh help; other app edits are in `help_context` and existing help callers. No Session, composition, layout, input-renderer, theme or palette file changed.

`help::task_context` is the single lifecycle accessor seam for worker A. The binding table in this worktree accurately describes the inherited Ctrl+L/Ctrl+Z and click no-ops. When integrating worker C, retain C's registered redraw/suspend/click/recipient rows and remove redundant pre-integration rows for those keys; `keyboard_reference()` consumes the canonical first row. The provider-target recovery hunk matches C's existing fix.

The durable wiki files `/data/wiki/wiki/projects/squad-command-teaching.md`, `/data/wiki/index.md` and `/data/wiki/log.md` were updated separately, linted with zero errors/warnings, committed and pushed.
