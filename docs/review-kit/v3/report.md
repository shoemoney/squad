> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../../performance.md).

# Review kit v3 validation

## App defects for fixers

**Keyboard defect: `q` exits the empty setup credential field.** The
`key-setup-key-q` journey starts in `setup.key` with an empty text field; pressing
q exits with status 0 rather than entering the letter. The footer lists o,
Enter, Esc and F1, so this quit shortcut is also unlabelled. This violates the
requested K6 rule that q remains a plain letter in text fields.

Evidence: 80×24 before (unavailable original artifact: `/tmp/squad-kit3-final-native/80x24/key-setup-key-q/001-before-key.png`),
after (unavailable original artifact: `/tmp/squad-kit3-final-native/80x24/key-setup-key-q/003-after-key.png`),
state/exit receipt (unavailable original artifact: `/tmp/squad-kit3-final-native/80x24/key-setup-key-q/key-result.json`).
The same defect reproduced at 120×36:
before (unavailable original artifact: `/tmp/squad-kit3-final-native/120x36/key-setup-key-q/001-before-key.png`),
after (unavailable original artifact: `/tmp/squad-kit3-final-native/120x36/key-setup-key-q/003-after-key.png`),
state/exit receipt (unavailable original artifact: `/tmp/squad-kit3-final-native/120x36/key-setup-key-q/key-result.json`).
Both affected journeys are `80x24/key-setup-key-q` and `120x36/key-setup-key-q`.

**Concrete change (S):** let q use ordinary character input in the credential
field; retain Esc's labelled Quit setup choices and Ctrl+C's cancellation/quit
path. The special empty-field q branch is in `crates/squad-cli/src/wizard.rs`.
This was recorded for the keyboard fixer; app behavior was not changed.

This is a manual finding from a successfully executed matrix case. Automated
`app-defect` counts below include only explicit journey assertions, not a full
keyboard policy audit.

## What changed

All ten required recovery fixtures are executable state-driven journeys. Setup
has no-key, rejected-key and healthy-key paths to a persisted ready room. A
credential repair changes the synthetic credential against the same gated
endpoint and proves both HTTP 401 and 200. Save recovery writes to a chosen
path. Cost approval crosses an actual configured quote threshold. The chaos
chain uses Enter after its initial brief, saves a PRD and reads/leaves it, while
persisted work records prove a different participant failed in each step.

The key matrix isolates q, Esc, Ctrl+C, ?, and F1 across fourteen state kinds.
Lifecycle checks compare exact stty settings and require raw alternate-screen
entry/exit and cursor hide/show sequences, including SIGTERM and a real panic
after initialization. The transcript fixture is a real Squad session, created
through the CLI and populated with exactly 65,536 canonical body bytes and
1,024 unique scroll markers. Typing and paging use cursor/body acknowledgements.

On 2026-12-02, the wick run used native Terminal screenshots after permission and
geometry preflight. Windows are owned by a unique title and verified TTY;
Terminal and tmux geometry must match. Each run closes only its owned windows,
including a partially failed launch. The final cleanup audit detects leftovers.
Both native and explicitly labelled raster evidence include text and ANSI.

## Tool guide (three lines each)

**Recovery and setup:** all ten recovery fixtures and three setup paths are executable.  
Run `scripts/review-kit/v2/run-all.sh <binary> <new-out>`.  
Read the ordered recovery rows, captures, state trails and saved success proofs.

**Key matrix:** fourteen state kinds × five keys × two sizes run in isolation.  
Use the same command; no interactive selection is required.  
Read the single table in `index.md` or the full snapshots in `key-matrix.json`.

**Lifecycle:** all five exit/cancel paths run at both sizes, with a real post-init panic.  
Use the same command and open each lifecycle row.  
Each `restoration.json` must prove exact stty equality and raw cursor/alternate-screen restoration.

**Real transcript and latency:** the app opens the canonical 65,536-byte session.  
Use the transcript rows from the same run.  
Read `transcript-proof.json` and the cursor/body acknowledgement samples in `latency.json`.

**Native capture:** the 2026-12-02 wick run used native capture. The kit labels raster fallback.
Run `python3 scripts/review-kit/v2/mac_capture.py` for permission preflight, then run-all.  
Inspect per-case geometry/font metadata, PNG/text/ANSI frames and `window-cleanup.json`.

**One-command index:** the complete suite runs unattended and fails on any missing case.  
Build with `review-state` and a sibling `examples/mock_openrouter`, then invoke run-all.  
Start at `<out>/index.md`; `summary.json`, `results.json` and `manifest.json` retain machine-readable provenance.

## Permissions on wick

The successful native path required Screen Recording for the t3 runner binary
and Terminal.app, plus Automation **t3 → Terminal.app**. Grant these in System
Settings → Privacy & Security. The observed runner was
`/Users/shoemoney/.t3/runtime/versions/0.1.14-nightly.20261201.5564/t3`; a t3 update
may change that binary path and require a renewed grant. No TCC database edits
or service restarts were used. Native capture uses Menlo 12 so both sizes fit
the 1920×1080 display. A raster fallback is explicitly labelled and cannot
establish native font rendering or optical flicker.

## Limits and interpretation

A passing matrix case proves execution and records behavior; it does not certify
every key's UX. Only explicit help contracts are asserted. A refusal can be the
correct success outcome for an impossible no-judge or one-member debate. State
telemetry emits structural metadata, never prompts or credentials. The feature
is compiled out of ordinary builds. `input_origin` describes the surface before
key dispatch, not an authoritative consumer trace; journeys use post-state IDs
and process receipts. Capture events bound asynchronous redraws;
PNG and PTY frames are not claimed to be atomically simultaneous. Latency is
software dispatch-to-observation, not physical keyboard or display latency.

The prior raster development run's two chaos coverage failures were kit errors:
blind plan labels, differing ordinary/round answer forms and ranking order made
the selected failure targets unstable.
The fixture now orders a semantic synthetic marker first, assigns fixed
participant failure targets,
and asserts a distinct-participant assignment without counting the judge. Stale
candidate test expectations for help wording, fixture inventory and palette
count were refreshed. The existing chaos PTY fixture now includes its required
fourth member; the color test waits for both work records to commit before
asserting idle Ctrl+C. These are not application defects. No UX behavior was
fixed. A native development run also exposed a key-table
race: graceful exits completed after the immediate snapshot. The final matrix
uses a bounded one-second observation window and an actual process exit receipt;
a regression test covers that delay. The interrupted run left no owned windows.

The full workspace gate was not run. Affected CLI/TUI gates and final release
execution are recorded below. The pre-existing egress validator still requires
an external destination collector; these journeys use private loopback fixtures
but do not claim a complete kernel-level network audit.

## Final validation

The release binary was built with `--features review-state`, alongside the
native fixture example. The final command was:

```sh
scripts/review-kit/v2/run-all.sh /tmp/squad-kit3-candidate-9d2dcd5f/squad /tmp/squad-kit3-final-native
```

It exited **0**: **178/178 journeys passed in 882.24 seconds (14m42s)** at 80×24
and 120×36. This includes 28 scenario/setup/transcript cases, 10 lifecycle cases
and 140 isolated key cases. All ten required scenario declarations are
implemented. Automated counts were zero app-assertion defects and zero kit
errors; the manual keyboard finding above is separate.

The output audit verified **1,301 native journey PNGs**, each with text and ANSI,
**180 raw PTY cast segments**, 140 before/after key rows, both Terminal/pane
geometries, both exact-size session proofs, both distinct-participant chaos
proofs, and **12 successful restoration proofs** (the ten lifecycle cases plus
two standalone post-init-panic scenarios). All **179 owned Terminal windows**,
including native preflight, were closed; the final owned-window intersection
was empty. No raster fallback was used. A sample native frame is 597×409 pixels
at 80×24; the 120×36 window is 877×589 pixels, both using Menlo 12.

| Geometry | Cursor ack median / max (ms), n=20 | Body scroll ack median / max (ms), n=10 |
|---|---|---|
| 80×24 | 10.56 / 11.72 | 10.86 / 11.43 |
| 120×36 | 12.23 / 12.94 | 12.39 / 13.05 |

Started UTC: `2026-12-02T18:53:57Z`. Source revision:
`a02354d3b8739ba330b49ba3e8f9b1f71af64196` (the application/fixture source is
unchanged from the release build at `9d2dcd5f`; subsequent commits improve the
Python exit observation and its test). Binary SHA-256:
`c7d7302ea489c42b02bf2bd301fe549c2def53be1f566401d8be0b785ecb7abf`.

Full evidence is outside Git at
/tmp/squad-kit3-final-native/index.md (unavailable original artifact: `/tmp/squad-kit3-final-native/index.md`),
with audit (unavailable original artifact: `/tmp/squad-kit3-final-native/audit.json`),
manifest (unavailable original artifact: `/tmp/squad-kit3-final-native/manifest.json`),
key matrix (unavailable original artifact: `/tmp/squad-kit3-final-native/key-matrix.json`) and
window cleanup (unavailable original artifact: `/tmp/squad-kit3-final-native/window-cleanup.json`).
The small [sample index](sample-index.md) is committed for orientation;
regenerate evidence on another host using the README command. The preserved
binary and sibling fixture were recorded under `/tmp/squad-kit3-candidate-9d2dcd5f/` on 2026-12-02.

Checks already passed: `cargo fmt --all --check`; clippy for CLI/TUI, all targets,
with `--features squad-cli/review-state -- -D warnings`; all 44 PTY tests;
all three fixture-example tests; all 14 Python kit self-tests; and the final
release build. The complete affected gate also exited **0**:

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/kit3" CARGO_BUILD_JOBS=4 cargo test --no-fail-fast -p squad-tui -p squad-cli --features squad-cli/review-state
```

Gate logs, Python self-test results, evidence audit and cleanup receipt are under
`/tmp/squad-kit3-validation/` in the 2026-12-02 run. The dedicated
`/Users/shoemoney/squad-targets/kit3` build directory was removed after the gate;
the verified binary snapshot and full native evidence remain outside Git.
The full workspace gate was **not run**.

verified
