# v0.8.0 transcript render path

## Method and baseline

Host: mediabox, i7-14700K, Linux, 30 GB; shared media server, CI runner and another build worker. Build target `/data/cache/targets/perf-render`, eight Cargo jobs, one build at a time. No provider, credentials, terminal emulator or network is involved in the measured workload. Baseline application code: `b99d6bdd0da3acbd637a87127686e04f0628b18b` (`origin/integration/v0.8.0-rc1` at branch creation). Implementation: `6c986ad`, with the same benchmark harness for the paired comparison.

The `render_path` release bench extends the round-5 speed methodology: build once, then use `scripts/ux-speed.sh` for five prebuilt runs with host load/process counts in the raw log. Each table entry is the median of five runs of 200 measured frames. Final timings use paired original/optimized executables pinned to P-core CPU 8 (`taskset -c 8`), run before then after in each round. The original library source was rebuilt from baseline commit `3dc0d742` (identical application code to the branch start), then current source was restored byte-for-byte. Unpinned exploratory runs showed hybrid-core scheduling variance and are preserved as `before-unpinned.log` / `after-unpinned.log`; the table uses the controlled paired runs in `paired-pcore.log`, split into `before.log` and `after.log`. Times include buffer reset, transcript geometry and painting; streaming also includes cloning/upserting one appended message. The `stats_alloc` instrumented system allocator counts allocations, reallocations and bytes; its atomic instrumentation overhead is included equally before and after. These are widget/reducer frame costs, not terminal I/O or whole-app latency. Setup, initial Markdown parsing/highlighting, buffers, palettes and sample storage are outside the measurement region.

Fixtures use repeated tournament-plan Markdown with headings, links, bold, lists, Rust fences, quotes, CJK and combining Unicode: 5 messages / 50,750 bytes, 50 / 507,500 bytes, and 400 / 2,088,000 bytes. Both 80×24 and 140×42 viewports are measured. Scrolling moves back one row or one viewport per frame (clamped at the beginning); streams append rotating text/Markdown/blank-line tokens to one bottom message. Theme measurements alternate preconstructed Dracula and GitHub Light palettes on the post-stream room. Comparing different scenarios directly is inappropriate because the stream changes its tail. Parsing counters check every resident message, including off-screen messages.

Reproduce:

```bash
export CARGO_TARGET_DIR=/data/cache/targets/perf-render CARGO_BUILD_JOBS=8
CARGO_PROFILE_BENCH_DEBUG=1 cargo bench -p squad-tui --bench render_path --no-run
# Use the executable path printed by Cargo:
bash scripts/ux-speed.sh docs/reports/perf-v080/paired-pcore.log \
  python3 scripts/ux-render-paired.py <original executable> <optimized executable> --cpu 8
# Same matrix with hard budgets:
RENDER_ENFORCE=1 <render_path executable>
```

## Frame measurements

[Interactive comparison for the 400-message room](comparison.html).

Time is µs/frame; allocations exclude reallocations (both are in raw logs). Unchanged frames use four allocations plus six reallocations at 80×24, or four plus eight at 140×42; the enforced fixed budget is 32 combined allocation/reallocation operations. The 400-message unchanged means improved 29.6% / 27.1%; token-append means improved 40.8% / 37.1%. All unchanged, scroll and theme samples had zero parse passes. Streaming had exactly one parse pass per append.

| Messages | Viewport | Operation | Before mean / p95 µs | After mean / p95 µs | Allocations before → after |
|---:|:---:|:---|---:|---:|---:|
| 5 | 80x24 | unchanged | 44.02 / 45.15 | 29.85 / 30.12 | 437.0 → 4.0 |
| 5 | 80x24 | line | 46.47 / 47.72 | 30.56 / 30.96 | 448.0 → 4.0 |
| 5 | 80x24 | page | 46.51 / 48.27 | 29.67 / 31.23 | 438.8 → 4.8 |
| 5 | 80x24 | stream | 69.30 / 78.45 | 32.97 / 39.78 | 375.2 → 37.0 |
| 5 | 80x24 | theme | 29.03 / 29.89 | 19.29 / 19.44 | 327.0 → 5.0 |
| 5 | 140x42 | unchanged | 85.97 / 88.43 | 61.33 / 63.66 | 815.0 → 4.0 |
| 5 | 140x42 | line | 86.34 / 88.86 | 61.98 / 64.14 | 826.0 → 4.0 |
| 5 | 140x42 | page | 84.53 / 86.86 | 60.88 / 63.55 | 814.9 → 4.9 |
| 5 | 140x42 | stream | 97.08 / 113.47 | 56.22 / 69.89 | 678.7 → 37.0 |
| 5 | 140x42 | theme | 53.27 / 54.79 | 37.29 / 37.83 | 579.0 → 5.0 |
| 50 | 80x24 | unchanged | 44.03 / 44.80 | 29.84 / 30.93 | 437.0 → 4.0 |
| 50 | 80x24 | line | 44.62 / 45.68 | 30.61 / 31.12 | 448.0 → 4.0 |
| 50 | 80x24 | page | 44.38 / 45.75 | 31.19 / 31.83 | 445.3 → 4.2 |
| 50 | 80x24 | stream | 63.10 / 69.28 | 32.39 / 38.62 | 375.2 → 37.0 |
| 50 | 80x24 | theme | 27.02 / 27.16 | 19.28 / 19.41 | 327.0 → 5.0 |
| 50 | 140x42 | unchanged | 83.00 / 85.98 | 61.76 / 64.08 | 815.0 → 4.0 |
| 50 | 140x42 | line | 84.09 / 86.64 | 62.31 / 64.63 | 826.0 → 4.0 |
| 50 | 140x42 | page | 84.21 / 87.63 | 62.45 / 65.38 | 820.3 → 4.3 |
| 50 | 140x42 | stream | 95.85 / 110.52 | 60.49 / 74.15 | 678.7 → 37.0 |
| 50 | 140x42 | theme | 52.88 / 54.79 | 41.72 / 42.54 | 579.0 → 5.0 |
| 400 | 80x24 | unchanged | 41.26 / 42.71 | 29.04 / 29.27 | 437.0 → 4.0 |
| 400 | 80x24 | line | 41.55 / 42.98 | 29.54 / 30.10 | 444.3 → 4.2 |
| 400 | 80x24 | page | 42.84 / 44.89 | 30.38 / 31.20 | 442.8 → 4.3 |
| 400 | 80x24 | stream | 50.30 / 57.44 | 29.79 / 36.01 | 375.2 → 37.0 |
| 400 | 80x24 | theme | 27.11 / 27.45 | 19.23 / 19.44 | 327.0 → 5.0 |
| 400 | 140x42 | unchanged | 82.95 / 85.83 | 60.50 / 62.33 | 815.0 → 4.0 |
| 400 | 140x42 | line | 84.50 / 87.10 | 61.08 / 62.78 | 819.0 → 4.4 |
| 400 | 140x42 | page | 84.82 / 87.81 | 62.33 / 64.45 | 815.2 → 4.6 |
| 400 | 140x42 | stream | 83.23 / 98.28 | 52.34 / 67.15 | 678.7 → 37.0 |
| 400 | 140x42 | theme | 52.17 / 53.87 | 36.31 / 36.74 | 579.0 → 5.0 |

## Research checked against the locked dependencies

- [Rendering under the hood](https://ratatui.rs/concepts/rendering/under-the-hood/): double-buffer diffing is confirmed in locked `ratatui-core 0.1.2` (`terminal/buffers.rs`). The next buffer is reset, so every visible widget must still paint; skipping unchanged widgets inside a draw would lose content.
- [0.30.1 highlights](https://ratatui.rs/highlights/v0301/): this workspace already locks `ratatui 0.30.2`. `Terminal::flush` already uses `diff_iter`, `apply_buffer` exists, and `layout-cache` is in Ratatui's default features. The no_std cache addition is irrelevant to this std application. No dependency upgrade or flush rewrite is warranted.
- [Discussion 579](https://github.com/ratatui/ratatui/discussions/579): profiling and reducing widget allocations apply. Its terminal-write result concerned a different, high-diff animation workload; it does not establish the bottleneck of this offline painter benchmark, which has no terminal writes.
- [Community notes](https://github.com/madebyaris/native-cli-ai/blob/main/docs/research/rust-ratatui-optimization.md): prebuilt state and allocation measurement are useful leads. The quoted CPU percentages and width-caching gains are not measurements of this app/version. Locked `CellWidth` has an ASCII fast path but otherwise computes Unicode width; the suggested `unicode-width::Cached` API is not present in the locked crate. Event scheduling and channels are outside this change's territory.

## Profile

Baseline P-core self costs (1,155 samples, 9.87 billion weighted cycles; the separate 21 E-core samples are too few for reliable shares):

| Function | Baseline self share |
|---|---:|
| Ratatui `Span::render` | 23.94% |
| `markdown::sanitize` | 11.58% |
| `__rust_alloc` | 10.70% |
| `__rust_dealloc` | 8.23% |
| `Cell::set_symbol` | 7.81% |
| Grapheme iterator | 6.61% |
| `Buffer::set_style` | 4.85% |
| `Buffer::reset` | 4.07% |
| Span width | 2.88% |
| `CachedMessage::prepare` | 1.64% |
| `visible_rows_with_palette` | 1.44% |

These self shares include counting-allocator instrumentation and inlining; they are not additive inclusive costs. The [baseline SVG](flamegraph-before.svg) explicitly selects P-core events on this hybrid processor. The [after SVG](profile-after.svg) and `profile-after.txt` show 823 P-core samples: `Span::render` 34.43%, `Cell::set_symbol` 12.89%, grapheme iteration 9.27%, `Buffer::set_style` 7.16%, reset 5.81%, span width 3.39%. Allocation/deallocation and sanitization each fall below the 0.8% reporting threshold. The remaining work is mainly Ratatui's glyph painting; larger relative shares reflect removal of other costs.

The highest actionable app costs were repeated owned-span cloning and whole-source sanitization on appends. Static drawing already parsed nothing, used an O(log messages) row lookup and visited only visible messages. Incremental Markdown parsing already retained finalized blocks. Idle effects already iterate an empty active list; the existing effects tests verify settlement and an inert off hook. No evidence justified changing effects, width policy or the existing message-layout cache. The committed SVG is generated from perf cycles samples, at 499 Hz with DWARF call stacks; collection is enabled only around warm measured loops through a control FIFO. The profile uses 400 messages, both viewports, all five operations, 4,000 frames each. Sampling and counting-allocator overhead affect these diagnostic runs; timings above come from separate unprofiled runs. `kernel.perf_event_paranoid` was restored from 1 to its original value 4 after both profiles, with an EXIT trap. Reproduce the after profile with `bash scripts/ux-render-profile.sh <optimized executable> docs/reports/perf-v080/profile-after`; it fetches the standard FlameGraph Perl helpers before sampling. `perf` was already installed. Baseline used both hybrid cycle events, then explicitly selected P-core stacks; the helper selects P-core events directly.

## Changes and validation

- Paint existing cached Markdown through Ratatui's line renderer using borrowed span strings and one scratch vector per visible message. This removes the two application-owned row clones and makes Ratatui's internal span clones borrow their contents as well. Cached prefix/suffix lines are passed by reference. Semantic diff roles inspect borrowed characters without building a temporary string.
- Prepare sanitized author/version/status headers with message presentation rather than on every draw. Existing model equality invalidates edits and presentation/collapse changes; width changes rewrap existing styled blocks. Theme colors are applied at paint time, so a theme switch needs no parse or wrapping invalidation.
- On append with a matching sanitized prefix, copy that clean prefix and sanitize only the suffix. Raw prefixes with controls or CRLF fall back to complete sanitization; an unchanged clean source is borrowed. The existing incremental parser appends only the revisable tail. Model/source ownership still entails copying the source string on updates; the finalized Markdown cache is reused.
- Add a dedicated 400-message / approximately 2 MB process-isolated allocation test: 100 unchanged frames at each viewport stay within 32 combined allocation/reallocation operations per frame and leave every message's parse/highlight/wrap counters unchanged. Edits, resize, theme, collapse and new tokens are compared to fresh views; resize/collapse/theme preserve parse counts and token append causes exactly one parse pass.
- Compare painted buffers cell-for-cell (including styles) against the owned-line path across all 19 themes, six widths (1–140), clipped row ranges, Unicode, tables, quotes, code and diff blocks. Test every prefix of split escape/control sequences and CRLF against fresh sanitization/parsing. Existing snapshots are unchanged.
- The release matrix enforces p95 < 8 ms, the 32-operation unchanged-frame budget, zero parses for static/scroll/theme operations and exactly one parse per streaming append. All 150 post-change matrix entries (five runs × 30 combinations) passed.

Focused verification: 53 tests passed, then five transcript tests passed after header preparation changed. Focused Clippy passed with warnings denied. The completed workspace gate is recorded below.


## Full gate and cleanup

The required command completed with exit code **0**:

```bash
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c \
  'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

- Formatting: passed. Workspace Clippy, all targets, warnings denied: passed.
- Tests: **2,814 passed, 0 failed, 15 existing ignored**, across 386 result groups, including doc tests. No test or snapshot was weakened or updated.
- Completed gate wall time: **1,003.16 s** (16 min 43 s). GNU time maximum RSS: **2,659,224 KB**. See `gate.log`, `gate-time.txt` and `gate-status.json`.
- The initial command session received SIGTERM during the release-fixture build, with no reported assertion failure. `gate-interrupted.log` preserves it. The exact full command was restarted in an independent process session and completed successfully; no suite was skipped.
- All 150 enforced release matrix entries / **30,000 measured frames** passed. Highest individual run p95: **122.117 µs**, below the 8,000 µs limit. Maximum unchanged-frame combined allocation/reallocation count: **12**, below the fixed budget of 32. Every static/scroll/theme frame reparsed zero messages; each streaming append parsed once.
- `kernel.perf_event_paranoid` is back to **4**. `cargo clean` completed and `/data/cache/targets/perf-render` is absent. The root-owned parent required passwordless sudo for the final directory removal (`clean-user.log` / `clean.log`).
- The inline comparison was checked at desktop and mobile widths. The browser tool's documented host setup installed `/etc/apparmor.d/t3-chrome-headless-shell` to permit Chrome's sandbox; this did not participate in measurements.

verified
