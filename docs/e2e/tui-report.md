# TUI 1.0 release verification

## Open product defects

The release bar is **not met**. Four feature rows retain executable expected failures at both terminal sizes:

| Defect | Observable failure | Rows |
|---|---|---:|
| TUI-D-001 | Debug, Trace and Census save partial failure reports, but Retry still says “Wait for the saved result” instead of dispatching recovery. | 3 |
| TUI-D-002 | PRD human review saves its result but never releases awaiting_ack, so the result menu does not return. | 1 |

Unexpected assertions are not accepted as these defects. All original assertions remain.

## Remaining coverage gaps

| Feature | Reason |
|---|---|
| tui-recovery-missingkey | The retained screen has no live caller; missing configuration enters the tested setup.key wizard. |
| tui-result-action-usesummary | The enum and handler remain, but no menu constructor emits this action. Current small-context chain recovery is tested separately. |
| tui-result-action-withoutsmallest | The enum and handler remain, but no menu constructor emits this action. Current roster/budget recovery is tested separately. |

These three rows require reachable product behavior or removal of dormant surfaces. They are not counted as passes or waived for release.

## Final feature table

| Item | Result |
|---|---:|
| Inventoried rows | 765 |
| Proven by passing end-to-end evidence | 758 |
| Expected-failure feature rows | 4 |
| GAP | 3 |
| Unexpected failures / unrun mapped rows in collected evidence | 0 / 0 |
| Passing / expected-failing journeys | 392 / 8 |
| Complete frozen run | 1004.458 seconds (16 minutes 44 seconds) |
| Complete run plus empty-picker proof | 1014.604 seconds (16 minutes 55 seconds) |
| Fast CI subset | 13 PASS journeys, 84.511 seconds, exit 0 |

The complete runner and collector exit **1** for remaining XFAIL/GAP. Fast CI is explicitly incomplete and leaves other rows NOT_RUN. [features-tui.md](features-tui.md) lists every stable ID, source and candidate journey. [tui-results.json](tui-results.json) retains exact errors, manifests and diagnostic attempts, including earlier full-run and correction diagnostics at their own source revisions.

## Frozen candidate and merges

Product source: `7caf0a0c3`. Binary SHA-256: `79224a4cf12b79f2f2e684eb9a584ce506ce77f83e7f4cc99b7d231c87fc8f66`.
Branch: `test/v1.0.0-e2e-tui`.

Merged A through `b6e6b875c`, B through `4d6e34d18`, C through `8e37c389f`, session rename/delete through `6c073cf96`, product TUI fixes through `b2ad40400`, and release-1.0.0 through `2475c5981`. Integration/v0.9.0-rc1 at `a8dfd6316` is an ancestor. Per-slice mapping support was pushed early as `38abab897`.

The coordinator reports that further single paid-follow-up approval work remains open upstream. This receipt pins the tested product at `b2ad40400`.

The real binary ran in real private tmux PTYs with synthetic credentials and loopback offline fixtures. The existing review-kit driver and Rust PTY support were reused. The final complete run and fast subset use identical candidate, fixture and PTY-harness hashes. The source is pinned at the recorded upstream checkpoint. Earlier diagnostic kit hashes are retained separately. Six independent sessions keep the release suite below 25 minutes; Cargo builds are serialized.

Raw final evidence: `/tmp/squad-tui-latest-release-complete`, `/tmp/squad-tui-round2-final-frozen`, `/tmp/squad-tui-empty-picker-proof` and `/tmp/squad-tui-latest-release-fast`. Earlier full runs are preserved. A bounded rendered-state wait replaces a fixed 150 ms reader screenshot assumption; a separate delayed probe first showed the actual technical-details view and exact return to the result. The native navigation clamp now includes newly focusable case/report events while retaining its exact reply assertion. The shaky fixture uses a current unproven catalog model and checks actual readiness rows. A final use-ready correction requires exactly one ready model rather than an unrelated shaky model; include-shaky still requires an actual shaky result. The proxy accepts the concurrent reachability burst. The current-session delete attempt is explicitly refused by the qualified branch. The empty-picker state is reached by temporarily moving only the run’s private data directory aside; help and Esc/q/Enter work, then the original events/files are restored and a healthy reply proves continued use. The final frozen run reexecutes all mapped journeys after merging the newer help/approval fixes. The new reader/debug overlay-help tests first failed on the older binary at both sizes and passed on the current one. No product assertion was removed.

## Proven scope

- All 19 modes at 80x24 and 120x36: start menu, material, participants, running, saved Markdown, reader end/home, save/export, quit/resume and durable SQLite checks. All 38 stores have the expected contest kind, no active contests, and integrity ok: [durable proof](tui-durable-proof.json).
- Every slash command, all 19 themes, NO_COLOR, size guard, expert/guided persistence, dynamic palette actions and mouse focus. Human responses are checked in rendered frames: [human-command proof](tui-human-command-proof.json).
- Free Enter-only chain, paid small-context chain, insufficient PRD budget recovery, early-stage quit/resume, corrupt-chain recovery, rate/network/bad-format/context/budget recovery, cancellation and confirmation, save and credential repair. [Free-roster proof](tui-free-roster-proof.json) checks stored zero prices.
- Probe and Negotiate small-roster repair: fewer than four participants, preserved material on Back, model picker, save, return to the same mode, completion and reader end at both sizes.
- Session browse/resume, Unicode rename editing, empty-name refusal, cancellation, both delete choices, current-session protection, saved-file handling and retained spend-ledger rows.
- Actual standalone judge failures expose OfflineMember and CancelledReply help. Provider/key repair leads to a healthy ruling, a follow-up on the same sealed case, and a saved/read result. Startup-invalid-model refusal has a separate no-work, help, clean-quit and repaired-result journey. Earlier TUI-D-004 was a wrong coverage assumption, not a product defect; previous attempts remain in history.
- Case and report focus/help/paging, completed-grid F5, Patch help and focused-stream x now pass after the product worker's fixes. Streaming Enter opens Actions, then Enter Stop cancels work. Palette x/Enter have independent visible and persisted-cancellation proof. [The nine reported product-fix rows](tui-product-fixes-proof.json) retain original assertions and pass at both sizes.

## Product and harness corrections

Small product fixes cover Shift+End selection, admission-wait Ctrl+C help, Actions Space/Ctrl+Y routing, expert-offer selection preservation, and palette availability for a live focused reply. The palette tests first failed with “Focus or select a reply first” at both sizes and passed after the focused-reply check was shared. The worker's fixes preserve help origins, live Actions, result breadcrumbs, readable theme selection and follow-up cost approval.

Drivers wait for rendered origins and semantic transitions, preserve exit receipts without a second interrupt, and assert actual page movement. Copy tests use the private OSC52 path. Offline fixtures recognize real singleton and standalone/follow-up prompt templates and model IDs selected by catalog repair. Per-mode failures wait for terminal Failed rather than cancelling a transient failure into Stopped. Tournament exhausts entry/replay/judge attempts before recovery.

## Installed public beta

| Installed public v0.9.0-beta.1 | PASS | FAIL | Needs dev build | GAP | Total |
|---|---:|---:|---:|---:|---:|
| Journeys | 10 | 6 | 384 | 0 | 400 |
| Feature rows | 21 | 40 | 701 | 3 | 765 |

The installed check completed in 46.474 seconds and exited 1. All registered journeys are accounted for.

SQUAD_BIN selects the exact installed artifact; no development binary is substituted. Hook-dependent journeys are explicitly NEEDS_DEV_BUILD, counted and release-blocking. Older-beta behavior differences remain FAIL with their visible contract mismatch. [Installed-beta report](tui-installed-beta-report.md) and [JSON receipt](tui-installed-beta-results.json) record the public installer, checksum, candidate hash and every result. This host proves macOS execution; the Unix PTY runner supports a platform-native kit on Linux, which was not executed here.

## Staleness, gate and cleanup

`cargo test -p squad-tui --test e2e_inventory` checks the generated table and conservative interactive-source lock. Negative checks for a new screen, binding, slash command and theme all reject the unregistered additions. [Runner instructions](tui-runner.md) cover fast/full/installed invocations; [slice contract](../../scripts/e2e/SLICE-CONTRACT.md) keeps mappings independently owned.

The required clean-environment gate **passed** at `60f0d00f7`: formatting, `cargo clippy --workspace --all-targets -- -D warnings`, then `cargo test --workspace --no-fail-fast`. Exit 0; 1508.025 seconds (25 minutes 8 seconds); 429 test-result summaries and zero failed groups. The product Rust/Cargo tree exactly matches the frozen candidate source `7caf0a0c3`.

[tui-workspace-gate.json](tui-workspace-gate.json) records the exact command, environment, revision, timing and log SHA-256. It preserves the first gate's seven failures across six TUI targets; the merged `b2ad40400` fixes and fixtures pass those original requirements in the final gate.

The dedicated `~/squad-targets/e2e-tui` cache was removed after verification. Its parent external-SSD symlink remains. Frozen executables and raw PTY/store evidence remain in their recorded `/tmp` directories.

The coordinator moved the dedicated target to the external SSD through the same `~/squad-targets/e2e-tui` path. New runs and builds paused for the requested ten minutes; the existing run used preserved `/tmp` executables.

unverified
