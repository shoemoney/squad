# Final TUI expected-failure gate and macOS focus investigation

## Scope and tested source

Tested source head: `83e8a65b891eea50640c4c37e76a0b7154e5d4b5` on `fix/v1.0.0-tui-expected-failures`. This round changes only the canonical PTY navigation bound and this report. Inventory locks, other outstanding TUI defects and journey definitions remain owned by their assigned workers.

## macOS comparison

All runs were on hueb with `CARGO_BUILD_JOBS=8`, `CARGO_TARGET_DIR=$HOME/squad-targets/tui-xfail` and the four theme/color environment variables unset. Requested immutable SHAs were used even though the first-run remote advanced during this investigation.

| Source | SHA | Exact test result | Test execution time |
|---|---|---|---|
| First-run lane | `2380d62ae` | PASS | 6.32 s |
| Release trunk | `2475c5981` | PASS | 5.35 s |
| This branch before correction | `838be23c8` | PASS | 6.36 s |

Compilation-inclusive command times: first-run 63.66 s; release 48.00 s. The prior full-gate failure timed out after 30 s at “ordinary member reply focused before quoting”; it does not reproduce in isolated runs. These observations do not establish a first-run-only macOS product regression.

### Cause and correction

The test tried to clamp focus to the newest reply by queuing Down once per `user.message`, `message.final` or `verdict` event. That assumes those three event kinds bound every selectable transcript record, but Case headers, rulings and generic reports now receive focus too. The test therefore had a bound that could be smaller than the navigation set as committed feed records arrived. It now uses the count of all committed events, a conservative upper bound for durable focus records, and still requires the exact latest ordinary reply plus its `r Regen` action before quoting. Queued navigation, content/recipient assertions and the unchanged 30-second deadline remain. The corrected isolated test passes; the full-gate receipt below determines whether the correction also holds under workspace load. No Mac-specific defect is claimed from the isolated results.

Reproduction command (run from an archive of each stated SHA, or from the tested worktree):

```sh
export CARGO_TARGET_DIR="$HOME/squad-targets/tui-xfail" CARGO_BUILD_JOBS=8
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG \
  cargo test -j 8 -p squad-cli --test pty \
  canonical_pty_audit::canonical_flow_commands_quotes_recall_search_regeneration_export_stop_and_recovery -- --exact
```

## Final gate

```sh
export CARGO_TARGET_DIR="$HOME/squad-targets/tui-xfail" CARGO_BUILD_JOBS=8
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c \
  'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Final source receipt: **4,069 passed, 2 failed, 15 ignored across 435 targets**, gate exit **101**, with **formatting and workspace/all-target Clippy PASS**. Tested head: `83e8a65b8`. The canonical PTY target and all five earlier admission/correlation corrections passed in this full run. The earlier 4064-pass/seven-failure run is not used as this receipt.

Durable receipts: [full gate log](tui-expected-failures-final-gate/final-gate.log), [structured summary](tui-expected-failures-final-gate/final-gate-summary.json), [macOS comparison commands/timings](tui-expected-failures-final-gate/macos-comparisons.json), and isolated focus logs for [first-run](tui-expected-failures-final-gate/first-run-focus.log), [release](tui-expected-failures-final-gate/release-focus.log), [current before correction](tui-expected-failures-final-gate/current-focus-before.log), and [corrected source](tui-expected-failures-final-gate/current-focus-fixed.log).

Remaining failures:

- `squad-tui::e2e_inventory::every_interactive_source_change_requires_an_inventory_review`: expected stale source-lock hash; coverage owner must regenerate it at merge after reviewing sources. This is the integrator's inventory action, not an unrelated pre-existing failure.
- `squad-core::tournament_workflows::peer_tied_judge_unavailable_uses_roster_and_records_rule`: unchanged **15-second** committed-progress deadline, fixture line 130; target aggregate 30 passed/1 failed in **23.03 seconds**. This recurs from the earlier run and belongs to the existing flake-hunt lane. This round modifies no core production source or test limits. Its isolated comparisons are appended below; the full gate is not claimed green.

`context_fit::every_round_replay_with_maximum_entries_stays_within_bounds_and_shares`, the other earlier timeout, passed this full run. No timing limit was relaxed.

## Inventory handoff

The integrator must have the coverage owner regenerate `docs/e2e/tui-source-lock.json` after reviewing the merged interactive sources. This is an expected consequence of source changes, not a pre-existing failure; the lock is deliberately untouched here. Exact entries requiring review:

- `crates/squad-cli/src/main.rs`
- `crates/squad-cli/src/onboarding.rs`
- `crates/squad-cli/src/wizard.rs`
- `crates/squad-tui/src/app.rs`
- `crates/squad-tui/src/app/prd_retirement.rs`
- `crates/squad-tui/src/composed.rs`
- `crates/squad-tui/src/followup_recovery.rs`
- `crates/squad-tui/src/followup_sources.rs`
- `crates/squad-tui/src/guided.rs`
- `crates/squad-tui/src/guided_chain_review.rs`
- `crates/squad-tui/src/help/content/guided.rs`
- `crates/squad-tui/src/help/content/panels.rs`
- `crates/squad-tui/src/help/content/room.rs`
- `crates/squad-tui/src/help/menus.rs`
- `crates/squad-tui/src/help/mod.rs`
- `crates/squad-tui/src/help/setup.rs`
- `crates/squad-tui/src/lib.rs`
- `crates/squad-tui/src/now_what.rs`
- `crates/squad-tui/src/plan_chain.rs`
- `crates/squad-tui/src/readiness_admission.rs`
- `crates/squad-tui/src/recovery.rs`
- `crates/squad-tui/src/review_state.rs`
- `crates/squad-tui/src/room_adapter.rs`
- `crates/squad-tui/src/session.rs`
- `crates/squad-tui/src/session/prd_retirement.rs`
- `crates/squad-tui/src/stage_failure_progress.rs`
- `crates/squad-tui/src/startup.rs`
- `crates/squad-tui/src/theme/data.rs`
- `crates/squad-tui/src/ui.rs`
- `crates/squad-tui/src/widgets/crosscheck.rs`
- `crates/squad-tui/src/widgets/debugging.rs`
- `crates/squad-tui/src/widgets/help.rs`
- `crates/squad-tui/src/widgets/preflight.rs`
- `crates/squad-tui/src/widgets/survey.rs`
- `crates/squad-tui/src/wizard.rs`

## Isolated Tournament timeout follow-up

The exact failing test passes alone on final source in **2.94 s** and on first-run `2380d62ae` in **4.00 s**, using its unchanged deadline. Compilation-inclusive times were 58.22 s and 29.94 s respectively. This supports a load-sensitive/non-deterministic test observation, not proof of a new product defect. The final full-gate failure remains in the count above and is routed to the already assigned flake-hunt lane. Receipts: [final isolated log](tui-expected-failures-final-gate/core-final-isolated.log), [first-run isolated log](tui-expected-failures-final-gate/core-first-run-isolated.log), [timings](tui-expected-failures-final-gate/core-isolated-comparisons.json).

Command: `cargo test -j 8 -p squad-core --test tournament_workflows peer_tied_judge_unavailable_uses_roster_and_records_rule -- --exact` with the same dedicated target and environment.

The report/receipt commit after the tested source head changes documentation only. No product/test corrections were made after the full gate. The temporary Cargo target is removed after verification.
