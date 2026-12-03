# Verification results

The first-pass sections below are historical. The current second-pass outcome and merged gate receipt are at the end of this file; see also [the current audit summary](README.md).

Host: wick, Apple Silicon macOS. Rust and Cargo: 1.100.1 (Homebrew).
Base: `b99d6bdd0da3acbd637a87127686e04f0628b18b` (`origin/integration/v0.8.0-rc1`).
Feature branch: `feat/v0.9.0-help-everywhere`.

All builds used `CARGO_TARGET_DIR="$HOME/squad-targets/help-everywhere"` and `CARGO_BUILD_JOBS=2`. Build commands ran sequentially. No service was stopped. Mode execution tests used the existing loopback provider fixture; no real provider generation was requested.

| Check | Exit | Result |
|---|---:|---|
| Required full gate chain | 101 | Formatting passed; workspace Clippy stopped on the unchanged core test lint below. The chained test stage was therefore not reached. |
| Separate `cargo test --workspace --no-fail-fast` | 101 | Aggregate harness summaries: **2,814 passed, 9 failed, 13 ignored**, across 385 summaries; seven failed targets. |
| Final `cargo clippy -p squad-tui --all-targets -- -D warnings` | 0 | Passed. |
| Final affected TUI suites | 0 | **186 passed, 0 failed, 0 ignored**. Includes all four repaired integration failures. |
| Final `cargo fmt --all --check` | 0 | Passed. |
| `git diff --check` | 0 | Passed. |

The required chain was run once, with the requested environment cleanup:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

## Unchanged failures outside the help edits

- Workspace Clippy: `crates/squad-core/tests/bass_ackwards_prd_tallies.rs:158`, `clippy::needless_range_loop`. The file has no diff from the integration base. No suppression or test change was made.
- CLI library: `mcp::backend::modes::tests::paths_confine_symlinks_traversal_allow_roots_and_reject_environment`, at `crates/squad-cli/src/mcp/backend/modes.rs:843`; a supposedly allowed path was refused.
- MCP integration: `modes_stdio_nancy_progress_report_chain_and_refusals`, `modes_tasks_extension_completes_and_cancels`, and `modes_http_nancy_progress_and_chain`; all fail `path.starts_with(root)` at `crates/squad-cli/tests/mcp.rs:1402`.
- Core library: `resolution::tests::refused_connection_is_proven_unsent_and_releases_hold`, at `crates/squad-core/src/resolution_tests.rs:437`; observed `Deadline`, expected `RequestNotSent`.

These five test failures and the core lint remain outside the changed files. Their causes were not resolved or assumed from the failure text. A green full workspace gate is not claimed.

## Help integration failures repaired after the workspace run

- Preserve the public broad guided context while rendering a precise captured step through `display_context()`. The original result-menu assertion remains unchanged.
- Keep the existing conditional provider retry instruction when an ordinary reply is actually retryable. The original failed-work assertion remains unchanged.
- Keep the correct preselected cancellation behavior while naming estimated cost and the existing `n (or q)` alternative. The original authorization assertion remains unchanged.
- Update only the palette snapshot's topic count, 157 to 164, because seven help topics were added. Palette widgets and palette test source were not edited.

Final affected suites:

| Suite | Passed |
|---|---:|
| dead_end | 26 |
| failed_work | 22 |
| help_coverage | 56 |
| now_what | 35 |
| palette | 22 |
| palette_safety | 15 |
| ux_r4_help | 10 |
| **Total** | **186** |

The original three owned suites account for **97** passing tests. The help fixture test completes all nineteen starters plus the Nancy alias, including participant selection, Census continuation and human review. The dead-end checks exercise 204 phase projections and 152 mode/end-status/guided-or-expert menu combinations. The index test checks a visible preselected context answer and exit for each registered context.

Ten 80×24 text framebuffer captures were inspected; the updated confirmation frame was inspected again after its wording repair. No clipped horizontal controls were found. Longer content has a visible scroll indicator. Native-terminal PNG verification was not performed: the existing native harness requires Linux X11. This limitation and the remaining F1/return hooks keep the release assessment **unverified**.

See [gate-failures.txt](gate-failures.txt) for the original failure excerpts, [states.md](states.md) for coverage gaps, and [needs-widget-change.md](needs-widget-change.md) for exact owner handoffs.

## Cleanup

The dedicated target folder is removed after the final checks. Its removal is verified before handback. No service is stopped for cleanup.

## Second pass: integration and focused evidence

Integration was fetched and merged through `origin/integration/v0.8.0-rc1` at `991a3a27`; merge commit `bc749ce9`. A second fetch/merge immediately before the requested gate reported already up to date. The sole conflict was the same iterator-based Clippy repair applied independently to the PRD tally test.

The last fully passing focused checkpoint is `9b67393d`: 66 help, 28 dead-end, 35 result-menu and 22 palette tests. The 15 palette-safety tests passed in the preceding focused sweep. Both physical PTY help tests passed after integration: key/picker return at 80×24 and 140×42, and delayed key rejection retaining help until close. No model service was stopped; the provider traffic used loopback fixtures and synthetic credentials.

Ten refreshed 80×24 frames were captured with the existing Ratatui harness and read individually in `pass2-captures/`. Answers, wrapped lines, exit/index/search controls and scroll indicators are visible. `pass2-pty/` contains real terminal text captures; these are not Linux X11 screenshots.

The final audited inventory has 668 source sites and 634 semantic contracts. Its one known generic F1 route is the explicitly excluded theme picker. Commit `762f0a63` adds its dedicated searchable topic and makes the mandatory audit test fail on the existing owner implementation (`Commands != ThemePicker`); returning from help must also retain its picker. This guard is neither ignored nor waived. The required owner changes and exact footer text are in `needs-widget-change.md`.

Final gate and cleanup receipts will be appended below.

## Second pass: repaired gate failures and final integration

The first requested gate at `762f0a63` reached all workspace tests: format and Clippy passed; **2,894 passed, 10 failed, 14 ignored**, from 390 root harness summaries. [pass2-gate.json](pass2-gate.json) records the command and exact failures. Nine were repaired in focused checks; the mandatory theme route remains failing.

Repairs retained the assertions' intent: wrap all setup controls, close help before quitting setup, select both transcript messages explicitly, keep guided selection across F1, preserve export editing, and match settled replay labels. Reviewed snapshots change only the intended recovery/footer text, help-topic count and settled replay wording. No test was ignored or weakened to hide a failure.

The final pre-merge focused sweep passed 237 tests with one theme failure across twelve TUI targets (`/tmp/help-pass2-last-suite.log`). CLI library/onramp/physical PTY checks passed 69/44/34 (`/tmp/help-final-focused-cli.log`). The generalized example guard also passed: pending choices never receive a hidden replacement draft.

A late fetch found the expected integration changes after the earlier gate. Merged `aea48401` in `d53c32e2`; the only conflict was narrow wizard hints. Kept wrapped complete key/label pairs instead of dropping controls. Reconciled the restored F6 behavior in help and tests: F6 changes keyboard focus; with no selected message, Down starts at the first and Up at the latest. Both original two-message quote/copy assertions remain. The final focused check passed 10 app-shell, 4 copy/search and one capture test before pushing `7683c781`.

The final gate uses `7683c781`, the same environment cleanup, two build jobs and the dedicated target directory. It is a fresh gate because integration changed after the previous run, not a retry that hides failed evidence. The completed receipt is [pass2-merged-gate.json](pass2-merged-gate.json).

The expanded inventory is **717 source sites / 683 reviewed semantic contracts**. Source regeneration passes without accepting new contracts. The expanded known-generic count is **one**, compared with 569 before and 185 after the first pass. That route is `surface/ThemePicker`, whose implementation is explicitly excluded. Its dedicated answer exists, but the hook still discards the picker and opens Commands. The mandatory audit checks actual F1 routing, visible help and exact preview/selection return; it is not waived.

Eleven refreshed 80×24 text framebuffer captures (the required ten plus readiness) were read after integration. Purpose/action and close/navigation controls are visible; longer content has a scroll indicator. Physical setup PTY evidence remains in `pass2-pty/`. Native Linux X11 PNG capture was not run on this Mac. All provider exercises use offline/loopback fixtures; no service was stopped.

### Final merged gate

At `7683c781`, format and workspace Clippy passed. The workspace test stage completed with exit 101: **2,928 passed, 3 failed, 14 ignored**, across **391 root harness summaries**. The [receipt](pass2-merged-gate.json) includes the exact command, commit, full log location and SHA-256. The failures were:

- `default_picker_caps_answering_models_and_keeps_distinctive_id_suffixes`: a wrapped footer used a list row expected by the integrated assertion.
- `model_picker_footer_is_one_row_with_help_and_exit_at_every_supported_width`: the integrated contract requires the primary decision controls on one row.
- `checked_in_audit_covers_the_runtime_help_inventory`: excluded theme F1 opens Commands instead of its dedicated answer and discards the picker.

The picker repair groups Tick, Save, Retry, Back, Quit and `?` Help on one row. Movement, expert, all-free and F1 shortcuts remain visible in the title. No key is dropped and no model row is lost. Both original assertions remain unchanged; the model-ID test additionally requires every secondary shortcut to be visible. Generic wizard frames still wrap complete key/label pairs instead of silently dropping them.

The theme implementation remains outside this pass's permission scope. Its route/dispatch/render handoff is documented and its mandatory failing audit remains enabled.

### Final focused repair checks

Committed and pushed the picker repair as `80215e5c`:

| Check | Result |
|---|---|
| CLI onramp | **44 passed**, including the unchanged full-ID/visible-row assertion and added secondary-key checks. |
| Affected TUI targets | **173 passed, 1 failed**: context recovery 10, dead end 28, help 70 plus the theme failure, result menus 38, palette safety 15, polish-d 8, proven models 4. |
| Physical PTY, concurrent | **28 passed, 6 failed before app launch** because the host returned `openpty -6`. Log: `/tmp/help-pass2-picker-final-cli.log`. |
| Physical PTY, serial | **34 passed, 0 failed** with `--test-threads=1`; all assertions and deadlines unchanged. Log: `/tmp/help-pass2-picker-serial-pty.log`. |
| Final format | `cargo fmt --all --check` passed. |
| Final affected-package Clippy | `cargo clippy -p squad-tui -p squad-cli --all-targets -- -D warnings` passed. |
| Inventory and whitespace | `python3 docs/help/audit.py --check` and `git diff --check` passed. |

Focused TUI log: `/tmp/help-pass2-picker-final-tui.log`; final lint log: `/tmp/help-pass2-final-lint.log`. Physical picker frames at 80×24 and 140×42 were refreshed and inspected after regrouping the controls. The eleven help frames were captured again by the final focused suite; their answers and navigation remain visible.

The full merged workspace gate remains recorded as **2,928/3/14** (passed/failed/ignored); the two picker failures were repaired and verified afterward. No green full-workspace gate is claimed. The one remaining specific-help gap and mandatory failure is the excluded theme-picker hook, dispatch and render layering listed in [the handoff](needs-widget-change.md).

### Cleanup and handback

After all builds and tests ended, removed `/Users/shoemoney/squad-targets/help-everywhere` (60 GB). A filesystem check confirmed the directory no longer exists. No service was stopped. All code, captures and receipts are on `feat/v0.9.0-help-everywhere`; no main push, force push or tag was used. The release outcome remains **blocked** by the explicitly excluded theme F1/return/render handoff.
