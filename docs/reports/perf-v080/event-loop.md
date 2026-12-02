# Event loop performance on hueb

Baseline source: `b99d6bdd`, `perf/v0.8.0-event-loop`, from
`origin/integration/v0.8.0-rc1`. Apple Silicon M3 Ultra, macOS, shared host;
no services stopped. Release build, eight build jobs, dedicated
`$HOME/squad-targets/perf-event-loop`. No live providers or credential files.

**The long-history resize target remains unmet.** Scheduling and terminal output
guards pass, but the unchanged 10,000-card rendering benchmark still exceeds
33 ms. Overall performance certification remains **unverified** pending the
other worker's transcript/Markdown reflow changes.

## Before and after

Five independent release runs per executable; all idle and streaming CPU windows
last 60 seconds. Rows use medians across runs; p99 rows are medians of per-run
p99s, not pooled percentiles. Worst rows retain every observed outlier.

| Measure (five runs) | Before | After |
|---|---:|---:|
| idle frames/s, median | 1.400 | 0.000 |
| idle CPU % of one core, median | 0.767 | 0.433 |
| idle terminal bytes/s, median | 44.796 | 0.000 |
| streaming-output frames/s, median | 25.546 | 2.800 |
| streaming-output CPU % of one core, median | 4.149 | 2.300 |
| streaming-output terminal bytes/s, median | 1248.474 | 533.793 |
| typing 80x24 p50, ms | 5.483 | 5.505 |
| typing 80x24 p99, ms | 6.498 | 6.384 |
| typing 80x24 worst sample, ms | 7.055 | 7.496 |
| typing 140x42 p50, ms | 3.984 | 3.674 |
| typing 140x42 p99, ms | 10.376 | 10.369 |
| typing 140x42 worst sample, ms | 17.011 | 98.489 |
| early-stream typing 80x24 p50, ms | 5.246 | 5.230 |
| early-stream typing 80x24 p99, ms | 6.360 | 6.451 |
| early-stream typing 80x24 worst sample, ms | 11.746 | 7.100 |
| early-stream typing 140x42 p50, ms | 4.651 | 4.225 |
| early-stream typing 140x42 p99, ms | 10.244 | 10.045 |
| early-stream typing 140x42 worst sample, ms | 17.194 | 15.978 |
| resize 80×24 → 140×42 median, ms | 22.817 | 26.051 |
| resize 80×24 → 140×42 worst, ms | 25.649 | 30.255 |
| resize 140×42 → 80×24 median, ms | 6.913 | 8.280 |
| resize 140×42 → 80×24 worst, ms | 8.576 | 8.667 |
| early-stream resize 80×24 → 140×42 median, ms | 25.249 | 26.810 |
| early-stream resize 80×24 → 140×42 worst, ms | 26.593 | 33.632 |
| early-stream resize 140×42 → 80×24 median, ms | 6.624 | 7.182 |
| early-stream resize 140×42 → 80×24 worst, ms | 8.216 | 8.076 |

Visible-stream paired control (five alternating pairs):

| Measure | Before | After |
|---|---:|---:|
| Active stream 80x24 p50, ms | 4.877 | 4.445 |
| Active stream 80x24 p99, ms | 6.091 | 6.162 |
| Active stream 80x24 worst sample, ms | 7.934 | 13.029 |
| Active stream 140x42 p50, ms | 5.228 | 3.878 |
| Active stream 140x42 p99, ms | 9.002 | 9.500 |
| Active stream 140x42 worst sample, ms | 16.267 | 13.385 |
| Active stream resize 80×24 → 140×42 worst, ms | 30.823 | 25.691 |
| Active stream resize 140×42 → 80×24 worst, ms | 7.883 | 9.004 |

All five after idle windows had **zero frames and zero bytes**, versus 84 frames
and 2,688 bytes per baseline window. Median process CPU fell about 43% at idle
and 45% during streaming. Streaming frames fell about 89%; terminal bytes fell
about 57%. Full effects and visible provider clocks remain enabled.

Typing p99 is essentially unchanged. The 98.489 ms after typing outlier remains
in the table. Resize did not improve: medians rose and one small-room streaming
resize reached **33.632 ms**. These measurements include Python PTY/emulator
work on a shared host; they do not establish an isolated app-only latency bound.
Neither the small-room end-to-end 33 ms target nor the heavy renderer target is
certified. No result is dropped to make a target pass.

The generated [chart](measurement-chart.html) and its generator (`chart.py`) use
the same raw logs. `scripts/perf-event-loop-summary.py` rejects missing or
incomplete five-run groups rather than substituting a value.

## Streaming readiness control

The original typing/resize stream probe waited for SSE bytes. Its early-stream
rows can include time before the first decoded delta and are retained under that
label. CPU/output windows still cover continuous SSE delivery for 60 seconds.
A stricter supplemental control waits until the roster visibly says `streaming`,
which the executor sets on its first decoded delta. Five alternating before/after
pairs use the exact same frozen binary hashes listed below, fixture, seed,
viewports and 100-marker samples. They skip the already-measured 60-second idle
and CPU windows; no compiler runs during the control.

Raw results: `active-stream-paired.log`; reproduction uses
`scripts/ux-speed.sh … bash scripts/perf-active-stream-pair.sh BEFORE AFTER FIXTURE PYTHON`.
The local HTTP relay now bypasses an unnecessary reverse-DNS lookup that took
about 35 seconds before app startup. That wait was outside every measurement
window; it is not a claimed application speedup. No loopback request needs DNS.

The stricter control also shows essentially unchanged typing p99. It does not
change the resize conclusion: all earlier outliers and the heavy benchmark
failures remain in the report.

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
Typing uses six-character markers, matching the prior harness: each measurement
runs from injection until the whole marker is visible. It is a burst-paint upper
bound; the single-key/one-frame contract is tested separately.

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
  `Terminal::draw` finishes with one explicit backend flush. Inspection and the
  counted-writer tests found that the locked Crossterm backend also flushes
  inside cursor visibility and cursor-position operations (`execute!`), making
  **three writer flushes per ordinary frame**. A small backend adapter queues
  those operations and resize clears, preserving the ANSI bytes and committing
  everything at the final backend flush. Manually diffing would add work.
- [Discussion 579](https://github.com/ratatui/ratatui/discussions/579): terminal
  writes and widget allocations are useful profiling leads, not proof of this
  application's bottleneck. The discussion also corrects a misleading example
  whose low frame rate came from input polling. No blanket syscall-dominance
  claim is made for this app.
- [Clear-widget discussion](https://forum.ratatui.rs/t/clear-widget-does-not-clear-area/217):
  stray stdout/stderr can desynchronize buffers; release/debug differences are
  relevant. Production logging already uses the file layer; clipboard children
  capture stdout and discard stderr; the panic hook restores before diagnostics.

## Profile

Installed Samply 0.13.1 and ran `samply setup` to sign its debugger entitlement.
Attach did not complete; macOS reports developer mode disabled. `xctrace` is
absent. Launch-mode profiling of our locally built binary succeeded, without
changing global developer-security settings. Raw capture and symbols are
`baseline-profile.json.gz` and `baseline-profile.syms.json`; regenerate the text
summary with `scripts/perf-profile-summary.py`.

The final six seconds exercise repeated 80×24/140×42 resizes while fixture
streams are active. There are 3,002 samples with nonzero thread CPU delta,
599,588 µs total measured thread CPU. Shares below weight leaf samples by
Samply's `threadCPUDelta`, excluding sleeping sample weight. They are statistical
locations of CPU intervals, not wall-time savings or exclusive application-only
shares. Samples attributed to blocking calls can include work immediately before
sleep; they should not be interpreted as busy-wait CPU.

| Leaf cost | CPU-delta-weighted share |
|---|---:|
| Terminal `write` | 28.65% |
| `semaphore_wait_trap` | 10.77% |
| `kevent` | 9.31% |
| `__psynch_cvwait` | 6.16% |
| Unicode grapheme iteration | 4.04% |
| Ratatui Span rendering | 3.01% |
| Markdown `wrap_lines_policy` | 1.55% |
| Buffer diff iteration | 1.01% |

The syscall lead holds for this resize-heavy capture: terminal output is the
largest leaf cost. Grapheme/Markdown work remains in the other worker's scope.
The event-loop patch therefore batches backend writes, suppresses unchanged
maintenance frames and hidden-tip deadlines, and leaves rendering algorithms
alone.

## Validation and cleanup

Baseline recorded before production changes; the complete five-run series is
`baseline.log`. Focused release tests passed: 137 outer tests, with seven
pre-existing/manual ignored tests (the new resize threshold was then run
explicitly and passed). Logs are `focused.log` and `resize-budget.log`.
The final six-reply release resize budget measured 0.939 ms out and 0.737 ms
back, both below the unchanged 33 ms threshold (`final-resize.log`). This app-only
guard does not replace the end-to-end measurements or failing heavy benchmark.

The first counted-backend run failed because stock Crossterm flushes three
times per frame. The adapter resolves that behavior; the tests retain their
one-flush expectations. The adapter's emitted bytes match stock Crossterm
exactly through normal draw and the resize round trip. No snapshots have been
accepted or updated. Final workspace results and disk reclamation are recorded
below.

## Implementation

- UI maintenance deadlines wake the reducer without unconditionally drawing.
  Storage polls only paint an actual error/change. Provider clocks retain their
  one-second cadence. Animation deadlines remain absolute across other wakes.
- Unchanged five-second worker presence heartbeats update the session's latest
  observation time without invalidating the frame. Status, queue, work and error
  changes still paint; visible diagnostics keep their feed counters current.
  The regression test checks both fresh timestamps and a queue-change repaint.
- Welcome tips keep their eight-second rotation while visible, and stop arming
  timers behind an existing transcript, a draft, a guided screen, completion,
  search or an undersized terminal. No authored tip or rendering is changed.
- The actual stream caret/tail is time invariant between deltas. It no longer
  arms the generic continuous-stream animation timer. Static pending picks no
  longer arm a periodic timer; registered candidate effects still animate.
- Input and resize bursts coalesce before rendering; an input batch is bounded
  at 256 events so a due frame cannot starve. Resize keeps the existing one
  layout/render path; no transcript or Markdown algorithm is changed.
- `FrameBackend` queues cursor/clear operations; `TerminalOutput` reuses a byte
  buffer and commits under stdout's lock once per frame, retaining exit-signal
  suppression. Native clipboard/capability control sequences remain explicit
  terminal operations outside frame painting.
- Idle input and independent hangup fallback polls use 250 ms rather than
  30 ms. Input and OS signals still wake immediately. Obsolete guards' signal
  watcher threads exit after restoration; the existing hard exit deadlines
  remain. Panic, clipboard, signal and startup-restoration tests passed.

Compiler: rustc 1.100.1, Darwin 27.2.0 arm64. Baseline executable SHA-256:
`9fb4cf3c21e0b8ccfe6d937d58b1e82a3dd94235a362a814d3daad5355852534`.

## Remaining long-history failure

Ran the existing `composed_streams` optimized benchmark unchanged, seven seconds
per viewport, 10,000 historical cards, twelve streams and full effects, with its
normal enforcement enabled. Both runs exited 101; `long-history-after.log`
retains the failures. No threshold or assertion was relaxed.

| After-only heavy benchmark | 140×42 | 80×24 |
|---|---:|---:|
| Resize handler/backend size call, ms | 0.074 | 0.291 |
| Inclusive resize frame, ms | **526.255** | **514.529** |
| Key p99 during fixed-rate drive, ms | 471.991 | 478.195 |
| Ordinary draw p99, ms | 4.153 | 2.582 |
| Process CPU, % of one core | 17.412 | 13.272 |

This benchmark calls the renderer from its own fixed 60 Hz driver and cannot
measure production-loop scheduling improvements. Its inclusive resize still
calls the synchronous full-history transcript reflow identified by the earlier
speed report. Making that work asynchronous, approximating heights, dropping
history or painting stale wrapping would change behavior; changing the text/
Markdown widgets belongs to the other worker. This branch does not claim to
meet the overall 33 ms resize target. The small-room release guard is a separate
regression check, not a replacement for this failing heavy scenario.

Heavy-benchmark/first-after-attempt source: `040a926615d54552d696b5a25fe12225ec8f9f22`.
That executable's SHA-256:
`2f38e31e172abc78ce3c0d83ad99d2440a39bb518afd04e09b7891cd8c0790c0`.

The first after attempt (`after-maintenance-only.log`) is retained separately and
is **not** the final comparison. It still drew 24 unchanged frames/60 seconds.
A temporary file trace showed two staggered batches of idle presence heartbeats
every five seconds, with zero active effects and no input pending. The initial
FakeRoom test did not emit those heartbeats. A stronger production-loop test now
does. The trace code was removed before the final release build.

Final measurement source: `9df83f95ebba54a30162fde8522e2d5a97ea4daa`.
Final release executable SHA-256:
`2a087bcb196afad62daa0c11062a8db0bdeaa0a06fb7b4b381fd129123613b29`.
Final focused suite: 138 outer tests passed, seven ignored; the strengthened
eight-test scheduling suite was rerun separately and passed (`focused-final.log`,
`heartbeat-final.log`).

The first full gate stopped at a pre-existing `needless_range_loop` error in
`squad-core/tests/bass_ackwards_prd_tallies.rs:158` under this Mac's Clippy.
The equivalent `iter_mut().enumerate().take(2)` loop preserves the fixture and
every assertion. All 18 tests in that target passed. The initial failure and
focused result are retained; the complete gate is rerun after that test-only
compatibility fix. No TUI production code changed after performance sampling.

The subsequent full inventory exposed macOS-only fixture assumptions in three
targets: `/var` versus canonical `/private/var` in CLI path tests, and a bound
non-listening TCP port that times out on Darwin instead of refusing immediately.
Production already supplies a canonical cwd; test roots/expected roots now do
the same. The connection test uses the unconnectable port zero on macOS and
retains its old reserved-port fixture elsewhere. Its `RequestNotSent` and exact
reservation-release assertions are unchanged, as are all path-confinement,
symlink, traversal and credential-file assertions. Focused validation passed:
62 CLI library tests, 26 MCP integration tests and the core connection test.
The failed inventory is retained as `gate-macos-fixture-failure.log.gz`.

A later default-parallel gate passed every target except two CLI PTY cases:
native `openpty` failed with OS error -6 before either app started. The complete
32-case PTY target then passed unchanged with `RUST_TEST_THREADS=8` (42.50 s).
The allocation-failure run and focused pass are retained. Final verification
bounds test parallelism at eight to reduce host resource competition; it does
not remove tests, assertions or deadlines. No service or kernel limit was changed.

## Integration artifact names

The combined release tree retains the render-path worker’s `after.log`. This worker’s raw final five-run output is preserved byte-for-byte as `event-loop-after.log`; `chart.py` reads that distinct name. No measurement was discarded or changed. Startup keeps setup’s live terminal handoff using the buffered frame backend.

## Final gate and disk reclamation

Tested head: `a19c5636e5434badde4fffe29c5497dbb7801d4e`.
The final gate exited **0**: formatting and Clippy with `-D warnings` passed;
**2,817 tests passed, zero failed, 14 manual tests ignored, zero filtered out**
across 384 Cargo test/doc-test targets. Counts use the last result per Cargo
target section so nested subprocess result records are not counted twice.
The ignored release resize guard was run explicitly and passed. Existing
snapshot files are byte-identical to the baseline; none were accepted or edited.

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/perf-event-loop" \
CARGO_BUILD_JOBS=8 RUST_TEST_THREADS=8 \
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c \
  'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Full output: `gate.log.gz`; target-level counts and tested head:
`gate-summary.json`. Only documentation/evidence changes follow the tested head;
the TUI production source remains identical to the measured `9df83f95` source.

Deleted `/Users/shoemoney/squad-targets/perf-event-loop` and verified it no longer
exists. `du` measured **49,021,419,520 allocated bytes (45.65 GiB)** removed.
Available volume space increased by **48,648,306,688 bytes (45.31 GiB)** during
the 10.75-second deletion. These are distinct measurements on the shared APFS
volume; `cleanup.json` retains both. No model server or CI service was stopped.

The idle repaint/write goal is met in every measured quiet window. CPU is lower;
typing latency is broadly unchanged. The overall resize goal remains unmet,
including the 33.632 ms small-room outlier and the 514–526 ms heavy frames.

Overall result: **unverified**.
