# Event loop performance on hueb

Baseline source: `b99d6bdd`, `perf/v0.8.0-event-loop`, from
`origin/integration/v0.8.0-rc1`. Apple Silicon M3 Ultra, macOS, shared host;
no services stopped. Release build, eight build jobs, dedicated
`$HOME/squad-targets/perf-event-loop`. No live providers or credential files.

## Baseline (first completed run; repeated series in progress)

| Measure | Before |
|---|---:|
| Idle frames/s, 60 seconds | 1.400 (84 frames) |
| Idle process CPU, % of one core | 0.750 |
| Idle terminal bytes/s | 44.796 (2,688 bytes) |
| Typing 80×24 p50 / p99, ms | 5.348 / 6.638 |
| Typing 140×42 p50 / p99, ms | 4.068 / 12.630 |
| Resize 80×24 → 140×42 → 80×24, ms | 18.865 / 6.854 |
| Streaming typing 80×24 p50 / p99, ms | 5.202 / 6.481 |
| Streaming typing 140×42 p50 / p99, ms | 3.724 / 10.223 |
| Streaming resize out / back, ms | 16.864 / 6.281 |
| Streaming frames/s, 60 seconds | 25.479 |
| Streaming process CPU, % of one core | 4.283 |
| Streaming terminal bytes/s | 1,250.073 |

## Method and limits

Read the prior [round-five report](../ux-rounds/round-5-speed/report.md) and
`scripts/ux-speed.sh`. That harness wraps five independent launches and records
host load and compiler count. Its old `pidstat`/`perf` measurements are Linux
specific; `scripts/perf-event-loop.py` supplies macOS process CPU time via `ps`
and reads raw PTY bytes. A temporary Python environment supplies `pyte` for screen
capture. Cursor visibility commands count frames: locked Ratatui emits exactly
one per draw, even when its cell diff is empty. CPU windows are 60 seconds;
typing has 100 insertion/erase samples per viewport. Reported latency includes
PTY transport and emulator capture, not a physical display. The separate Python
relay/emulator processes are excluded from process CPU measurements.

The real release CLI uses an isolated HOME/data directory, cleared environment,
`--env-file /dev/null`, explicit dark theme and full effects. The loopback-only
`mock_openrouter --scenario soak` fixture supplies all data. A loopback HTTP relay
passes the same SSE bytes in 32-byte pieces at 500 ms intervals during streaming;
the first run delivered 778 aggregate pieces in its streaming CPU window.
Idle follows a completed answer and 25 seconds of settling, with a draft in the
editor. Tips and effects remain enabled. The draft and transcript hide the
welcome tip; this is the quiet-room contract, not a disabled feature.

A discarded tmux smoke probe showed ~250 ms resize delays; direct `TIOCSWINSZ`
removes that multiplexer delay. Resize starts at 80×24 before each out/back pair.
This small fixture room does **not** certify the earlier 500-message/10,000-card
full-history reflow target. Transcript/Markdown rendering is another worker's
territory and remains unchanged in this branch.

## Research checked against the lockfile

The repo locks Ratatui **0.30.2**, ratatui-core **0.1.2**, and
ratatui-crossterm **0.1.2**. All five owner-supplied sources were opened.

- [Rendering internals](https://ratatui.rs/concepts/rendering/under-the-hood/):
  confirmed double buffers and changed-cell diff in the locked core's
  `terminal/buffers.rs`. A no-change draw still emits cursor/backend commands;
  diffing alone does not give zero terminal bytes.
- [FAQ](https://ratatui.rs/faq/): stdout buffering and intersecting widget areas
  with the buffer remain sound. Existing stdout is line buffered, but
  `TerminalOutput` locks it for each small write. Widget clipping is outside this
  pass's scope; no rendering bounds were changed.
- [0.30.1 highlights](https://ratatui.rs/highlights/v0301/): lazy `diff_iter`,
  `CellDiffOption` and `apply_buffer` already exist in the locked sources.
  There is no missing upgrade to apply. The highlighted layout-cache change is
  about **no_std** support, not a new cache this std application needs to add.
  `Terminal::draw` already finishes with one backend flush; calling a second
  flush or manually diffing would add work.
- [Discussion 579](https://github.com/ratatui/ratatui/discussions/579): terminal
  writes and widget allocations are useful profiling leads, not proof of this
  application's bottleneck. The discussion also corrects a misleading example
  whose low frame rate came from input polling. No blanket syscall-dominance
  claim is made for this app.
- [Clear-widget discussion](https://forum.ratatui.rs/t/clear-widget-does-not-clear-area/217):
  stray stdout/stderr can desynchronize buffers; release/debug differences are
  relevant. Production logging already uses the file layer; clipboard children
  capture stdout and discard stderr; the panic hook restores before diagnostics.

## Profile status

Installed Samply 0.13.1 and ran `samply setup` to sign its debugger entitlement.
Attach did not complete; macOS reports developer mode disabled. `xctrace` is
absent. A launch-mode attempt is being checked. No global developer-security
setting has been changed. No top-cost shares will be invented if sampling cannot
complete.

## Validation and cleanup

Baseline recorded before production changes. Focused scheduling/byte-count tests,
after measurements, full workspace gate, final head and disk reclamation follow
in subsequent commits. No snapshots have been accepted or updated.
