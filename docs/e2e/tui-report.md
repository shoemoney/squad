> Integration scope: the retained768-row/416-journey observations below belong
> to the owner's named frozen source. The merged release tree adds strict full
> helper/mapping/registry manifests, session-safety repairs and completed-frame
> telemetry. Its full gate and fresh source-bound journey run are separate
> required receipts; historical PASS rows are not silently promoted to this tree.

# TUI release evidence — final gate blocked

## Release blocker

The external SSD disappeared at the start of the final workspace gate. `/Volumes/storage` is absent; `~/squad-targets` is a broken symlink to `/Volumes/storage/squad/targets`. `diskutil list external` lists no device. Cargo exited 101 before Clippy could start: “failed to create directory /Users/shoemoney/squad-targets: File exists”. No service was stopped, internal rebuild attempted, or shared symlink changed.

The required final gate and deletion of the dedicated cache are unfinished. This is **not a qualified release**. Reattach the SSD, run the exact command below on this product tree, then remove only `~/squad-targets/e2e-tui`. The report recorded frozen binaries and raw proof under `/tmp` on 2026-12-04, outside that cache.

## Final table

| Table | Rows | Proven | Expected failures | GAP |
|---|---:|---:|---:|---:|
| Features | 768 | 768 | 0 | 0 |
| Real-binary PTY journeys | 416 | 416 | 0 | 0 |

The complete suite passed at both 80×24 and 120×36 in **881.374 seconds (14m41s)**, exit 0. The fast CI subset passed all 13 journeys in 74.753 seconds; its other rows are explicitly NOT_RUN. No journey was skipped in the complete run. [Inventory](features-tui.md), [full results](tui-results.json), [durable database proof](tui-durable-proof.json), [human controls](tui-human-command-proof.json), [free roster](tui-free-roster-proof.json) and [former defect proof](tui-product-fixes-proof.json) retain the evidence.

The immutable candidate is source **625400a2fd2438285f990592b08754896d934ba2**, binary SHA-256 **ac3ebad02f15b8fed068d8a4ea71bf532c8d97780c785c9dc3065789c1224c8c**. The 2026-12-04 run recorded the application, fixture provider and PTY kit in `/tmp/squad-tui-final-release-candidate-r2` and the raw proof in `/tmp/squad-tui-final-release-complete-r2`. The run used isolated loopback fixtures and synthetic credentials. Six independent sessions kept the run below 25 minutes. The report recorded one Cargo build at a time with eight jobs.

## Last gaps closed

- Debug, Trace and Census failures now resolve their committed native setup and preselect Retry. Both-size journeys verify labelled alternatives, unchanged original task fields across the two setups, completion, saved Markdown and reader end. Ordinary authoritative admission still applies.
- PRD human review retains request ownership through stage retirement, clearing awaiting_ack. Completion, an edited `/answer` note followed by `/continue`, and `/stop` cancellation each reach saved readable results at both sizes. The displayed answer hint is no longer swallowed as Markdown HTML.
- Failed-result ChangeJudge and EditPlan actions have real journeys. They retain the original result and selected price class; the edited request runs to a new saved result.
- The missing-key renderer had no live caller and was removed with `tui-recovery-missingkey`. Live setup.key coverage remains. `UseSummary` and `WithoutSmallest` were never emitted; those enum variants, dead handlers and help entries were removed with `tui-result-action-usesummary` and `tui-result-action-withoutsmallest`. Core recovery and backward-compatible override reading remain. Isolated renderer tests were retargeted to the actual setup renderer. No test was deleted.
- Early brief/Enter during held room opening is visibly refused: “Room is still opening. Wait, then press p or b to choose a task.” The blind startup sleep was removed and queued input is drained before handoff. No contest or user request starts; a later chosen task completes. Both sizes prove it.
- Setup shows the exact key destination, using `~` only for home. Both home-relative and absolute destinations outside the fake home are proved at both sizes; showing the screen does not save a key.
- Context help and the key reference show each active chord once with its actual action. Context overrides preserve panel-close versus transcript-quit behavior. The final gate caught composer-only Ctrl+J leaking into Global keys; the product filter was repaired and the original negative assertion is unchanged. That assertion passed independently and fresh complete PTY key-reference journeys passed at both sizes.
- Capped cost review states likely cost, uncapped maximum, the hard remaining-budget cap and its daily-budget reason, partial-result risk and unchanged limit once, in three lines. Back remains selected; Enter starts no work when the uncapped maximum exceeds the confirmation limit. The original unchanged-limit assertion is retained.

Three unreachable rows were removed; two real failed-result actions, early input and three copy/reference checks account for the final 768 rows. Spending limits and price classes were not loosened.

## Full coverage and merges

All 19 modes run from the start menu through input and participants to a saved file opened in the reader and scrolled to its end at both sizes. The 38 stores have the expected contest kind, no active contest and SQLite integrity ok. The full suite covers free Enter-only, paid small-context and insufficient-PRD-budget chains; stage quit/resume; failure classes and recovery; cancellation; help, hints, bindings, slash commands and palette actions; all 19 themes, NO_COLOR, size guard and guided/expert persistence.

Session proof includes rename editing, delete confirmation and cancellation, current-session protection, empty picker, saved-file handling and retained spend rows. The original qualified native session test was restored after an incoming merge dropped it and passes in the complete suite.

The branch includes expected-failure fixes through **89b6ca4af** and release-1.0.0 through **39e923cf2**. integration/v0.9.0-rc1 is an ancestor. A final fetch found release-1.0.0 advanced to c09afb3f1 with verifier integration and release records; that newer batch has not been merged or qualified here while the build volume is unavailable. Diagnostic attempts remain in the receipts: original failing product assertions, driver/readiness failures, and the complete gate that caught the global-reference regression. Assertions were not loosened, ignored or deleted to obtain passing proof. The code-derived inventory staleness check passes with 768 rows and zero gaps; it rejects unreviewed screen, binding, slash command and theme additions.

## Installed public beta

| v0.9.0-beta.1 | PASS | FAIL | Needs dev build | GAP | Total |
|---|---:|---:|---:|---:|---:|
| Journeys | 9 | 7 | 400 | 0 | 416 |
| Features | 20 | 41 | 707 | 0 | 768 |

The public installer downloaded and checksum-verified the beta into a temporary directory. The exact installed file was selected with SQUAD_BIN; no development binary was substituted. The latest complete installed check took **54.848 seconds**, exit 1. Hook-dependent journeys are explicitly counted.

Seven beta differences remain visible: four older guided/PRD quote flows, malformed-writer startup cleanup, the picker predating rename/delete, and a missing rendered idle-exit hint after resumed replies. In the last case both replies recover; the readiness assertion times out before attempting exit, so this is not evidence that recovery itself fails. [Installed report](tui-installed-beta-report.md) and [receipt](tui-installed-beta-results.json) retain the installer/artifact hashes and each failure. macOS was executed; the portable Unix runner's Linux path was not executed here.

## Required gate

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Use CARGO_TARGET_DIR="$HOME/squad-targets/e2e-tui", CARGO_BUILD_JOBS=8 and CARGO_INCREMENTAL=0. No Cargo/E2E process remains. The latest [gate receipt](tui-workspace-gate.json) records the blocked command, source revision, duration, log hash and nine attempts. The preceding full gate completed with exactly one failed target, the unchanged help-reference assertion now repaired. A final complete green gate remains mandatory. The dedicated cache cannot be deleted while its external volume is unavailable; its shared parent symlink remains intact.

The coordinator notification could not be delivered through T3: this environment currently has no linked environments. The final report therefore carries the blocker directly.

blocked
