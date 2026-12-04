# TUI hint slice B

## Open defect

**TUI-B001 — a streaming reply cannot be selected for `x` stop.** The owned offline journey starts an ordinary reply, waits for `FIRST_TOKEN`, presses F6, Up and x, and requires that reply to be cancelled. Instead, navigation selects a durable record and the screen says “Stop — only for running replies”. `App::selectable_records` indexes durable records; the live card is absent until its final or terminal event. The assertion remains an expected failure at both release sizes. This needs a consistent live-message focus identity across navigation, selection and actions; this slice does not guess at that larger change.

Sources: `crates/squad-tui/src/app.rs` (`selectable_records`, `focused_reply`, `stop_focused`), `crates/squad-tui/src/session.rs` (`can_stop`). Row: `tui-hint-transcript-stop`.

## Scope and evidence

The original slice contains **74 GAP rows** matching `^tui-hint-[n-z]`. Executable journeys and explicit feature mappings live in `scripts/e2e/tui_slice_b.py` and `scripts/e2e/tui_slice_b.json`. The shared runner has one registration hook. The inventory reads flat per-slice JSON objects mapping feature IDs to journey prefixes. A documented `not-feature:` value retires an unused row.

The selected end-to-end evidence proves **72 rows**, including three duplicate shared-transcript hints. **One row remains XFAIL** and **one non-feature row is retired**. There are 56 passing and two expected-failing journey/geometry pairs, covering both 80x24 and 120x36 for every retained row. No omitted journey is counted as a pass.

The complete post-merge run took **379.075 seconds**. It had 55 PASS, two XFAIL, and one status-details setup failure at 120x36: without an ambient status notice, F7 correctly toggled scores instead. The journey now creates Squad's harmless suspend-unavailable notice explicitly. Both geometries passed the targeted rerun in **21.465 seconds**. Total measured verification was **400.540 seconds (6.7 minutes)**. The public results retain the original failure receipt and identify the latest executed evidence for each journey; this is not a relabeling of the failed run.

Candidate and fixture source: `8d0c5094c78bfb4091207d5965fa73e1ca9ced98`. The status-details driver correction is `6aff5a04a`. Both runs used identical candidate and fixture binary hashes. The branch merged release trunk `2ba7d61870950151927dd6108ac7de76f586b9fc` in `babc49247` before rebuilding and rerunning.

The complete pre-merge run took 384.925 seconds. Its three journey failures were test assumptions (retry notice matching at 120x36 and generic Reports focus at both sizes); the corrected retry, Probe/report, and tournament journeys all passed scoped reruns at both sizes before the merge. Original receipts remain in the public results.

Per-row statuses, binary/driver hashes, original failures, and selected journey receipts are in [tui-slice-b-results.json](tui-slice-b-results.json). Raw screens, casts, private stores and setup files remain outside Git at `/tmp/squad-e2e-b-final2/` and `/tmp/squad-e2e-b-final-details/`.

The required workspace gate **completed with exit 101**. Formatting and Clippy with warnings denied passed. Workspace tests had 18 failures: 17 existing completion-deadline failures and one accounting-help literal assertion. All 18 were rerun individually with `--exact`, without editing the failing tests or their deadlines. **16 passed alone; two still failed:**

- `squad-core --test provider_rejections hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection`: still timed out after 15 seconds with the seed reply running. Isolated log (local evidence, not committed): `/tmp/squad-e2e-b-isolated/provider_rejections--hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection.log`.
- `squad-tui --test ux_r5_findings finding_5_accounting_routes_to_actual_budget_help`: the existing assertion requires `reserved money` in the Participants summary; merged trunk says `pending reserves money`. The wording assertion still fails. Sources: `crates/squad-tui/tests/ux_r5_findings.rs:100` and `crates/squad-tui/src/help/content/panels.rs:6`. Isolated log (local evidence, not committed): `/tmp/squad-e2e-b-isolated/ux_r5_findings--finding_5_accounting_routes_to_actual_budget_help.log`.

The full gate's original failures are retained; isolated passes do not turn its exit code into a pass. All 56 existing CLI PTY tests passed. Full gate log: `/tmp/squad-e2e-b-gate.log`; isolated run summaries and commands are in the public JSON.

Removed only `$HOME/squad-targets/e2e-tui-b` after the gate and isolated reruns, and verified it no longer exists. Raw evidence remains outside Git. No shared service was stopped.

The journeys use owned tmux PTYs and the offline fixture, private settings and stores, both 80x24 and 120x36, structural or rendered-marker waits, rendered key effects, durable retry/cancellation checks, report integrity and actual OSC 52 payload checks for copy. Readiness uses a private synthetic negative-check cache as its initial condition. The three Reports hints duplicate the shared transcript controls (`help/content/panels.rs`, Reports; `App::page`, `App::search_key`). They are backed by the real Probe report pager/search journey, rather than an invented second report screen. The Trace fixture supplies two distinct supported claims, and F9 must visibly move C1 → C2 → C1. All nine mode paging journeys use bounded mode inputs and real saved results, with a long ordinary message supplying scrollable history.

## Product corrections

- Status details now route F1 to their own help even when a guided menu remains underneath.
- Running Patch help uses the admitted follow-up identity while ordinary work has no durable WorkState yet. This makes its contextual Enter, Esc, F1 and Ctrl+C controls reachable during the real live reply.
- Patch's Esc hint now says “Stop active work”: ordinary replies stop on the first Esc.
- Patch's Ctrl+C hint now says “Cancel active work”, matching its actual cancellation behavior.

The Patch journeys assert cancellation in the database and unchanged hashes for the already completed tournament and attack reports.

## Non-feature removed

`tui-hint-roomlocked-quit` is not an interactive feature. `RoomLocked` occurs only in the help registry (`crates/squad-tui/src/help/mod.rs`) and the static topic (`crates/squad-tui/src/help/content/startup.rs:42`); there is no producer or terminal screen for that context. The actual room-lock error is a CLI failure. The slice mapping records this classification and the inventory omits that one hint row; it is never counted as a passing journey.

## Reproduction

```sh
export CARGO_TARGET_DIR="$HOME/squad-targets/e2e-tui-b"
export CARGO_BUILD_JOBS=6
cargo build -p squad-cli --features review-state --bin squad --example mock_openrouter
scripts/e2e/run-tui.sh "$CARGO_TARGET_DIR/debug/squad" --only slice-b --output /tmp/squad-tui-slice-b-new
```

The scoped runner intentionally exits nonzero while TUI-B001 remains XFAIL. Rows outside this slice are not executed by `--only slice-b` and receive no passing evidence from it.

unverified
