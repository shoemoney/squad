# v0.8.0 transcript render path

## Method and baseline

Host: mediabox, i7-14700K, Linux, 30 GB; shared media server, CI runner and another build worker. Build target `/data/cache/targets/perf-render`, eight Cargo jobs, one build at a time. No provider, credentials, terminal emulator or network is involved in the measured workload. Baseline application code: `origin/integration/v0.8.0-rc1` (branch starting commit recorded by Git).

The `render_path` release bench extends the round-5 speed methodology: build once, then use `scripts/ux-speed.sh` for five prebuilt runs with host load/process counts in the raw log. Each table entry is the median of five runs of 200 measured frames. Times include buffer reset, transcript geometry and painting; streaming also includes cloning/upserting one appended message. The safe `stats_alloc` instrumented system allocator counts allocations, reallocations and bytes; its atomic instrumentation overhead is included equally before and after. These are widget/reducer frame costs, not terminal I/O or whole-app latency. Setup, initial Markdown parsing/highlighting, buffers, palettes and sample storage are outside the measurement region.

Fixtures use repeated tournament-plan Markdown with headings, links, bold, lists, Rust fences, quotes, CJK and combining Unicode: 5 messages / 50,750 bytes, 50 / 507,500 bytes, and 400 / 2,088,000 bytes. Both 80×24 and 140×42 viewports are measured. Scrolling moves back one row or one viewport per frame (clamped at the beginning); streams append rotating text/Markdown/blank-line tokens to one bottom message. Theme measurements alternate preconstructed Dracula and GitHub Light palettes on the post-stream room. Comparing different scenarios directly is inappropriate because the stream changes its tail. Parsing counters check every resident message, including off-screen messages.

Reproduce:

```bash
export CARGO_TARGET_DIR=/data/cache/targets/perf-render CARGO_BUILD_JOBS=8
CARGO_PROFILE_BENCH_DEBUG=1 cargo bench -p squad-tui --bench render_path --no-run
# Use the executable path printed by Cargo:
bash scripts/ux-speed.sh docs/reports/perf-v080/after.log <render_path executable>
# Same matrix with hard budgets:
RENDER_ENFORCE=1 <render_path executable>
```

## Frame measurements

Time is µs/frame; allocations exclude reallocations (both are in raw logs). All unchanged, scroll and theme samples had zero parse passes. Streaming had exactly one parse pass per append.

| Messages | Viewport | Operation | Baseline mean µs | Baseline p95 µs | Allocations/frame |
|---:|:---:|:---|---:|---:|---:|
| 5 | 80x24 | unchanged | 38.53 | 39.56 | 437.0 |
| 5 | 80x24 | line | 41.00 | 42.75 | 448.0 |
| 5 | 80x24 | page | 41.80 | 44.09 | 438.8 |
| 5 | 80x24 | stream | 62.04 | 68.77 | 375.2 |
| 5 | 80x24 | theme | 28.73 | 29.03 | 327.0 |
| 5 | 140x42 | unchanged | 88.09 | 92.46 | 815.0 |
| 5 | 140x42 | line | 88.38 | 90.70 | 826.0 |
| 5 | 140x42 | page | 87.05 | 89.98 | 814.9 |
| 5 | 140x42 | stream | 100.72 | 119.50 | 678.7 |
| 5 | 140x42 | theme | 54.25 | 55.78 | 579.0 |
| 50 | 80x24 | unchanged | 44.78 | 46.21 | 437.0 |
| 50 | 80x24 | line | 46.24 | 48.73 | 448.0 |
| 50 | 80x24 | page | 47.20 | 48.98 | 445.3 |
| 50 | 80x24 | stream | 66.86 | 75.12 | 375.2 |
| 50 | 80x24 | theme | 28.67 | 29.04 | 327.0 |
| 50 | 140x42 | unchanged | 88.32 | 91.52 | 815.0 |
| 50 | 140x42 | line | 89.01 | 91.70 | 826.0 |
| 50 | 140x42 | page | 89.34 | 93.32 | 820.3 |
| 50 | 140x42 | stream | 101.50 | 120.08 | 678.7 |
| 50 | 140x42 | theme | 55.42 | 56.96 | 579.0 |
| 400 | 80x24 | unchanged | 40.38 | 42.45 | 437.0 |
| 400 | 80x24 | line | 41.65 | 43.14 | 444.3 |
| 400 | 80x24 | page | 43.13 | 45.16 | 442.8 |
| 400 | 80x24 | stream | 51.71 | 59.82 | 375.2 |
| 400 | 80x24 | theme | 27.66 | 28.40 | 327.0 |
| 400 | 140x42 | unchanged | 79.76 | 85.17 | 815.0 |
| 400 | 140x42 | line | 76.32 | 78.31 | 819.0 |
| 400 | 140x42 | page | 78.58 | 81.22 | 815.2 |
| 400 | 140x42 | stream | 79.12 | 95.51 | 678.7 |
| 400 | 140x42 | theme | 52.12 | 53.77 | 579.0 |

## Research checked against the locked dependencies

- [Rendering under the hood](https://ratatui.rs/concepts/rendering/under-the-hood/): double-buffer diffing is confirmed in locked `ratatui-core 0.1.2` (`terminal/buffers.rs`). The next buffer is reset, so every visible widget must still paint; skipping unchanged widgets inside a draw would lose content.
- [0.30.1 highlights](https://ratatui.rs/highlights/v0301/): this workspace already locks `ratatui 0.30.2`. `Terminal::flush` already uses `diff_iter`, `apply_buffer` exists, and `layout-cache` is in Ratatui's default features. The no_std cache addition is irrelevant to this std application. No dependency upgrade or flush rewrite is warranted.
- [Discussion 579](https://github.com/ratatui/ratatui/discussions/579): profiling and reducing widget allocations apply. Its terminal-write result concerned a different, high-diff animation workload; it does not establish the bottleneck of this offline painter benchmark, which has no terminal writes.
- [Community notes](https://github.com/madebyaris/native-cli-ai/blob/main/docs/research/rust-ratatui-optimization.md): prebuilt state and allocation measurement are useful leads. The quoted CPU percentages and width-caching gains are not measurements of this app/version. Locked `CellWidth` has an ASCII fast path but otherwise computes Unicode width; the suggested `unicode-width::Cached` API is not present in the locked crate. Event scheduling and channels are outside this change's territory.

## Profile

Baseline P-core self costs (1,155 samples; the separate 21 E-core samples are too few for reliable shares): `Span::render` 23.94%, `sanitize` 11.58%, `__rust_alloc` 10.70%, `__rust_dealloc` 8.23%, `Cell::set_symbol` 7.81%, grapheme iterator 6.61%, `Buffer::set_style` 4.85%, `Buffer::reset` 4.07%, span width 2.88%, `CachedMessage::prepare` 1.64%, `visible_rows_with_palette` 1.44%. Allocation functions include counting-allocator instrumentation. The SVG uses the P-core event explicitly (hybrid CPU events must not be conflated). The highest actionable app costs are repeated owned-span cloning and whole-source sanitization on streaming appends. Static drawing already parses nothing and visits only visible messages; incremental Markdown parsing already retains finalized blocks. Idle effects already iterate an empty active list and need no change. The committed SVG is generated from perf cycles samples, at 499 Hz with DWARF call stacks; collection is enabled only around warm measured loops through a control FIFO. The profile uses 400 messages, both viewports, all five operations, 4,000 frames each. Sampling and counting-allocator overhead affect these diagnostic runs; timings above come from separate unprofiled runs. `kernel.perf_event_paranoid` is restored by an EXIT trap after collection.

## Changes and validation

Baseline committed before application changes. Optimization, regression guards, final measurements and full gate results follow in subsequent commits.
