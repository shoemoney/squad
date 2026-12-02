# v0.9.0-beta.1 integration

Integration branch: `integration/v0.9.0-rc1`, based on stable `0fb2f5cb`.
This is a prerelease. Stable installation examples remain pinned to v0.8.0.

## Source provenance

| Lane | Integrated source | Verification |
|---|---|---|
| Round-seven UX review | `73ec28f3` | Documentation only; all 209 local report links resolve. |
| Chain E | `65054487` | 93 focused tests passed, including chaos PTY (11.85 s). |
| Review Kit v2 | `b98a5389` | An explicitly incomplete tooling checkpoint; native capture and scenario limits remain documented. |
| Keyboard contract | `94be241c` | 165 TUI and 38 PTY integration checks pass; worker gate receipt inspected. |
| Help everywhere | `b255eba4` | 78 help and 28 guided contracts pass after integration repairs; four physical setup/help contract checks pass. |
| Layout and hierarchy | `f711c297` | 211 focused TUI checks pass; all snapshot differences inspected. |
| README recordings | `ff3eead9` | Exact captions, all image paths/sizes, prefix scan and round-seven provenance checks pass. |

## Integration decisions

The report renderer retains stable's source-span styles and Chain E's separation
of semantic status rows. This preserves heading colours and eliminated/live row
boundaries together. Incoming result snapshots retain current-roster retry labels.

The keyboard merge retains both appended PTY and result-menu regression sets.
A focused check exposed selection restoration overriding Chain E after an
authoritative refusal. Back now restores a cost-dialog origin only when no
blocked action exists and the row is enabled. All 44 result-menu and 14
palette-safety checks pass with both intents retained. The failed first
run is preserved separately from the repair recheck.

No real provider calls, credential-file reads, main pushes, force pushes or tags
are part of this integration. All execution fixtures use synthetic local data.

The help merge retains keyboard dispatch, the shared setup HelpState, origin-aware
painting, telemetry and every appended contract. Theme close and palette F1
handoff tests now pass. The newly introduced draft-discard dialog has its own
help topic, safe-default/draft-preservation test and retained underlying reader.
Its two setup I/O errors have specific repairs. The reviewed inventory contains
737 source sites and 687 contracts. Initial integration failures and their
focused repairs remain in separate logs; no guard is ignored or removed.
Physical setup tests now explicitly close help, keep Esc safe, return from the
picker to retained key entry, then choose Quit setup. Exact input/selection,
no scan approval and no saved configuration assertions remain. All four
help/setup/scan PTY checks pass without changing deadlines.

Layout retains its recovery-first filtering, ellipses, wrapped selected details,
narrow roster and quiet background. Chain E's enabled-default selection runs
**after** filtering. Keyboard help/command hints and active-work stop labels
remain accurate. Regenerated snapshots differ only in those hints and the
retained current-roster Retry description; their full diff was inspected.
The latest affected suites pass 211 tests, with no failed or ignored tests.

## README recording swap

Hero and chain lead the Proof beat; guided-start and first-run accompany setup.
Themes, expert, failure and MCP have their own feature placements. Captions retain
the exact v0.8.0 offline-fixture provenance. Removed unused README clip references;
old media linked elsewhere remains. Historical evidence rounds and dry runs were
removed except **16 small round-six JSON baselines** required by the unchanged
round-seven verification assertions. That verifier passed after cleanup.
All 53 local README image references exist and are below 8 MB. The requested
recursive credential-prefix scan returns no matches; scanners construct the same
needle from hexadecimal bytes instead of embedding the scanned prefix literally.
No detection or provenance assertion was removed. Media Python syntax passes.

## Verification

The first Chain E integration batch passed 89 tests: debugging view 3,
result menus 42, result workflows 14, terminal states 30; zero failures.
The recovery property target passed both tests, including its 192 generated
configurations. Mocked setup, Homebrew updater and shellcheck exited zero.
The schema-driven single-seat test passed all 292 internal cases.
The chaos PTY passed (one test, 11.85 seconds). Review Kit v2 passed
10 Python tests and its feature-enabled privacy/structural-state test.
The interim exact workspace gate at `db5326ad` passed formatting, strict
all-target Clippy and tests: **2,948 raw passes, zero failures, 16 ignored**,
396 harness summaries. Evidence: [receipt](validation/interim-gate.json) and
[complete log](validation/interim-gate.log.gz). These totals include any
supervised child summaries and precede the final three UX lanes.
The real setup-doctor check also passed: missing-key setup exits zero,
and invalid data directories fail with both absent and synthetic keys.
The final six-lane release gate and branch CI are pending.

## Remaining work

All six requested lanes and the additional README recordings are integrated.
Finish the exact final workspace and shell gates, and explicit Linux/macOS
branch CI. Remove `/data/cache/targets/rc09` after
all checks finish. Native macOS review-kit capture remains limited by the
checkpoint's recorded Screen Recording permission failure.

unverified
