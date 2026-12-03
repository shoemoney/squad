# TUI 1.0 release verification

## Open product defects

- **TUI-001:** The session picker has no rename control. `tui-session-rename` retains an assertion as XFAIL.
- **TUI-002:** The session picker has no delete control. `tui-session-delete` retains an assertion as XFAIL.

The 1.0 release bar is **not met**. There are 302 recorded coverage gaps. Per-mode terminal failure handling, three human-pause variations, context-specific key hints, several overlay/recovery edges, and early chain-stage quit/resume paths still need executable assertions. Dynamic palette entries and some per-mode phase combinations also need finer inventory rows; the inventory is not yet an exhaustive enumeration of the entire interactive surface.

## Integration correction

The historical results below and `tui-results.json` retain the worker's original receipt. Integration found that substring matching assigned the left-click binding to a keyboard-only editor journey. That journey does not assert a mouse click. Current source mapping now leaves left-click as GAP and tests the distinction: the corrected historical classification is **372 PASS, 303 GAP, two XFAIL** out of 677 rows. This does not create fresh candidate execution evidence or change the original recorded source/binary hashes.

## Measured candidate run (original receipt)

| Item | Result |
|---|---:|
| Inventoried feature rows | 677 |
| Features with passing end-to-end evidence | 373 |
| Known missing features with expected failures | 2 |
| Recorded GAP rows | 302 |
| Unexpected failures | 0 |
| Passing executable journeys | 96 |
| Expected-failing executable journeys | 2 |
| Full candidate suite | 756.065 seconds (12.6 minutes) |

During final evidence review, 78 previously unmapped rows were matched to already executed assertions (mode help/back keys, structural states, setup help and recovery routes). Five setup state IDs were also added from CLI instrumentation; four have executed assertions and the scan-progress state remains GAP. These mapping updates are recorded in the public JSON; the executed journeys are unchanged.

The free-roster row was corrected after the run to point to the executed `chaos-chain` journeys; the happy fixture used by the ordinary chain test has nonzero prices. The catalog rows of all five fixture models were checked for zero prompt/completion prices at both sizes: [free-roster proof](tui-free-roster-proof.json). The public results record this mapping correction and retain the original run hashes.

The full release runner exits **1** because GAP and XFAIL remain. No failure or omitted feature is converted into a pass.

Candidate source: `154ba6881`. Branch: `test/v1.0.0-e2e-tui`, based on `origin/integration/v0.9.0-rc1`. The final pre-gate fetch/merge reported that integration was already current. Exact binary, fixture, driver, inventory and harness hashes are in [the machine-readable results](tui-results.json). The harness candidate override was separately verified by routing five actual app launches through a recording wrapper.

The real binary ran in private tmux PTYs against the offline Rust fixture provider and review-kit adapters. HOME, configuration, stores and output paths were isolated; `--env-file /dev/null` or private synthetic setup settings were used. No real provider account was used. Raw evidence remains at `/tmp/squad-e2e-tui-final/`; private synthetic settings and SQLite databases are not committed.

## Passing critical journeys

- All 19 modes, from the start menu through input, participants, work, saved Markdown, reader end/home controls, explicit save, export, quit and resume, at **80x24 and 120x36**. Rendered reader end markers and saved filenames were asserted. All 38 durable stores were separately checked for the selected contest kind, zero active contests, and SQLite integrity: [durable proof](tui-durable-proof.json).
- Large-document reader controls at both sizes: arrows, PgUp/PgDn, Home/End, g/G, and technical-details open/close.
- Every registered slash command has passing candidate evidence. Typed `/answer` and `/continue` were additionally verified in the rendered input frames for Debug, Readback and Census at both sizes: [human-command proof](tui-human-command-proof.json).
- Every one of the 19 built-in themes was applied, persisted and rendered at both sizes. NO_COLOR, size-guard recovery, guided/expert persistence, palette-to-theme dispatch, and session listing passed.
- Rate limits, dropped connections and mid-stream cancellation recovered to saved results at both sizes. Setup variants, malformed-output retry, save repair, credential repair, cost approval and the rotating-failure chain passed at both sizes.
- Reused real-binary PTY contracts passed for the free Enter-only chain, paid small-context chain, resumed PRD-budget recovery, session switching, help roundtrips, interruption, hangup recovery, and the canonical transcript journey.

These journeys do not prove every key hint on every screen. Remaining unproved behaviors are marked GAP in [the feature table](features-tui.md).

## Product fix

The composer advertised Shift+End selection, but the global End handler intercepted it. The handler now lets Shift+End reach the editor while preserving plain End's return-live behavior. The PTY editor journey failed before the fix and passed at both sizes after rebuilding; it also passed in the final full candidate run. Before/after evidence is in `/tmp/squad-e2e-tui-editor-before/` and `/tmp/squad-e2e-tui-editor-after/`.

## Staleness and runner

`cargo test -p squad-tui --test e2e_inventory` checks the generated registry table and a conservative source lock. Negative checks exercise the actual failure path for a new structural screen ID, binding, slash command and theme without updated rows. The lock also detects newly added TUI Rust modules and changes to interactive handlers.

Run instructions and fast/diagnostic options are in [tui-runner.md](tui-runner.md). The one-argument entry point is `scripts/e2e/run-tui.sh BINARY`; a compatible prebuilt PTY harness is discovered beside the binary or in its Cargo build directory, or selected explicitly.

## Final workspace gate

**PASS (exit 0).** Formatting, Clippy with warnings denied, and all workspace tests passed in the required final gate without competing journeys. Both staleness tests passed. The earlier overlapping run hit a five-second timeout in `dead_end_direct_mcp_tools_offer_recovery_without_provider_calls` (`squad-cli --test mcp`); that test passed in the isolated final gate. All 54 existing PTY tests passed in both gates. The final command was:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

`CARGO_TARGET_DIR=$HOME/squad-targets/e2e-tui` and `CARGO_BUILD_JOBS=8` were used, with one build at a time. Final gate log: `/tmp/squad-e2e-tui-final-gate.log`.

## Cleanup

Removed `$HOME/squad-targets/e2e-tui` after the final gate and verified that it no longer exists. Review evidence stays outside Git. No shared service was stopped.

unverified
