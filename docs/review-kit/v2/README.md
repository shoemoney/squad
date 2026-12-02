# Review kit v2 — development checkpoint

This branch is **not a completed replacement for the review kit**. The following
status is deliberately explicit: a fresh reviewer must not treat primitives or
manifest entries as verified journeys. Application behavior is unchanged except
for compile-time opt-in structural telemetry.

## 1. Structural state driver and recorder

Use: build with `--features squad-tui/review-state`; set `SQUAD_REVIEW_STATE` to a private JSONL file, or run `python3 scripts/review-kit/v2/drive.py --binary PATH --provider PATH --output NEW_DIR`.
Works: room guided stages, decision readiness, selection/action, help topic/index/filter length; state waits avoid screen prose; journal timestamps/writes are locked, and `Segments.attach` creates a new cast segment after each respawn.
Partial: startup/setup stages, detailed contest phases, and actual consumer routing are absent (`input_origin` means the surface before dispatch, NOT proof that it consumed the key); respawn callers must explicitly attach, and real respawn continuity remains unverified. The native binary smoke runner reached `wizard.start` by state ID and exited cleanly, with an allowed-loopback-only interposer log.

Default builds compile telemetry out entirely. Feature-enabled builds do not open
a channel unless the environment variable is present. JSON excludes prompt,
notice, editor, search text and actual key input; mode IDs come from the guided
inventory. IDs/schema are version 1. Existing log files are appended; reviewers
must create a private output directory. Logging failure currently disables the
channel; state waits then time out. This needs a visible diagnostic before using
it as a production review gate. Enabled telemetry performs synchronous writes;
use a regular file, never a blocking FIFO. Help filter *length* is included, not
its contents. Do not compare PID-relative elapsed clocks across app restarts;
the driver's journal/segments share the run origin.

Self-test: `python3 -m unittest discover -s scripts/review-kit/v2 -v` tests concurrent journal ordering, structural waits/timeouts and repeated attachment. Rust feature tests check the real snapshot excludes private material.

## 2. Help contract checker

Use: import `help_contract(send, snapshot, controls, reopen)` and `table` from `scripts/review-kit/v2/core.py`; supply controls from the actual visible footer and a callback that reopens that exact origin.
Works: `visible_controls(footer)` inventories printed help-footer keys; records before/after snapshots per control, detects inert controls and failed origin restoration, and produces a pasteable Markdown result table.
Partial: the footer parser is a utility, not a complete live app adapter yet; the utility cannot claim help compliance without those callbacks and a real run. Close controls need separate expectations rather than the current generic changed-plus-restored assertion.

Self-test: the inert-key fake must produce FAIL; this tests the checker, not Squad.

## 3. Broader fixture matrix

Use: inspect `scripts/review-kit/v2/scenarios.json` for ten named required scenarios and prerequisites.
Works: a machine-readable inventory names no judge, one-member, malformed, setup failure, paid scan, save repair, credential repair, cost confirmation, post-init panic and chaos chain.
Partial: these entries explicitly have `implemented: false`; executable scenario journeys, fault injection and success assertions are NOT implemented. The matrix self-test only prevents accidentally claiming execution.

The existing kit/provider is reused by the smoke runner. No fixture is allowed to
fall back to a real provider. The new matrix is a planning artifact, not delivery
of the requested first-class scenario runner.

## 4. Native macOS capture

Use: `python3 scripts/review-kit/v2/mac_capture.py` checks Screen Recording permission; the driver `--native` opens Terminal.app and calls native `screencapture -l`.
Works: permission preflight fails loudly, captures never substitute a rasterizer, and the code path can request Terminal cell geometry; `metadata()` queries terminal version/font/colors and display metadata.
Partial: wick denied capture permission. AppleScript launch, native window geometry agreement, actual PNG/PTY synchronization, scale extraction and unattended capture have not been verified; metadata is wired into the native driver, but permission denial prevented exercising it.

Grant **Screen & System Audio Recording / Screen Recording** to the application
hosting the runner in System Settings → Privacy & Security, then restart it.
Terminal automation may also require Automation permission for controlling
Terminal.app. The preflight does not request or grant these permissions itself.
See `validation/native-permission.log`. No fallback PNG was generated.

Self-test: mocked permission denial asserts that `screencapture` is never invoked.

## 5. Exact transcript and acknowledgement latency

Use: `python3 scripts/review-kit/v2/transcript.py NEW.sqlite`; use `acknowledge(send, body_or_cursor_snapshot, key)` to measure only a relevant change.
Works: a persisted BLOB is exactly 65,536 UTF-8 bytes, with 1,024 unique scroll markers; acknowledgement ignores unrelated text when the callback excludes it.
Partial: this is a fixture database, NOT a Squad session database. Import through Squad's actual event schema and a real body/cursor adapter remain unimplemented; no application latency number is claimed.

Self-test: reopens SQLite, verifies exact bytes and all markers; acknowledgement tests cover both change and timeout. No model calls occur.

## 6. macOS egress audit

Use: `egress.py:validate(records, allowed_destinations)` fails without a collector handshake or on any non-allowed destination; `egress_connect.c` is a macOS connect-interposer prototype.
Works: validation is fail closed and never reads payloads or authorization; the prototype logs connect destinations and blocks unmatched endpoints before calling connect.
Partial: the prototype can be loaded with the driver’s `--egress-library PATH`, but is not comprehensive for connectx/direct syscalls/child processes. It does NOT establish an auditable log of every connection. Do not claim isolation from this branch.

Self-test: Python tests accept an exact loopback socket, reject external addresses
and reject a missing collector. The dylib and canary compile with Clang `-Wall -Wextra -Werror`. Native canaries
proved an allowed loopback connect succeeds and an external TEST-NET destination
is denied with EPERM before connecting; see `validation/egress-canary.json`. Hardened/SIP executables may strip DYLD variables; a real audit must
prove injection with a handshake and a denied external canary first.

## Gates and remaining work

See `validation/` for actual logs. `cargo fmt --all --check` passed. Clippy
with `-D warnings` passed for squad-tui with both feature configurations. The
feature-enabled affected-crate suite passed 1,022 tests. Ten Python utility
tests passed. The CLI and mock provider built and the native state/egress smoke
run passed. The full workspace gate has NOT been run.
The app change is limited to telemetry in squad-tui; no usability fixes are part
of this branch. Remaining work is material, especially items 2, 3 and 6. The next
review must not use this checkpoint to claim completion of the requested tooling.

unverified
