# Round 4 speed worker H — dev3, 2026-11-29

One measured optimization reduces 500 transcript wraps by **24.6% at width 79** and **23.2% at width 139**, with unchanged lines and buffers. **End-to-end streaming targets are not certified:** composed input p99 and inclusive maximum frame times still exceed the requested limits. No feature or effect was removed and no gate was relaxed.

## Source, host and method

Baseline: v0.5.0 `2529c89` on branch `ux/r4-h-speed`. Measurement tooling is `3e984ca`; production optimization and equivalence tests are `4285bc3`, with oracle formatting in `eb365cb`. Four Cargo build jobs on dev3 (Ryzen 9 8945HX, 32 logical CPUs). Cold startup means a new process and fresh store; filesystem caches were not dropped. Initial `CARGO_BUILD_JOBS=4 cargo build --release` completed in 5m18s. Subsequent builds compile the fixture, release test helper and benchmark binaries, then rebuild the modified binary. Builds were sequential within this session. Other workers ran builds and tests on this host.

`scripts/ux-speed.sh OUTPUT COMMAND...` records the exact command, date, hostname, `pgrep -af "cargo|rustc" | wc -l`, `uptime`, and exit status for each of five runs. Reported latency numbers are medians of the five runs' p99s, rather than percentiles pooled across runs. The paired wrapper measurement alternates the retained original implementation and optimized implementation within one process. Criterion confidence intervals from independent runs are noisy and are not treated as proof of a causal improvement.

## Targets

All times below are milliseconds. The 500-message navigation figures measure key operation plus real transcript buffer rendering; they exclude event-loop scheduling and terminal flush. Search figures include sanitize/match/grapheme mapping but exclude the caller's document cloning and reveal/render work. Thus these component passes do **not** certify physical-terminal key-to-frame p99.

| Target | Baseline | After | Result / exact measurement | One-minute load before → after; cargo/rustc counts |
|---|---:|---:|---|---|
| 12 streams, 140×42, key-to-frame p99 <16 | 16.875 | 17.849 | FAIL; `scripts/ux-speed.sh … env COMPOSED_SECS=7 target/release/deps/composed_streams-0a6e884922dbda5f` | 30.06–38.00 → 31.66–40.15; 17–30 → 12–33 |
| 12 streams, 80×24, key-to-frame p99 <16 | 53.968 | 54.353 | FAIL; same command | same |
| 140×42, no frame >33 | 38.045 | 38.487 | FAIL; median per-run inclusive max; worst 420.248 → 114.174 | same |
| 80×24, no frame >33 | 111.330 | 103.102 | FAIL; median per-run inclusive max; worst 119.398 → 1247.767 | same |
| Cold complete startup frame <150, happy | 35.927 | 36.229 | PASS; `UX_SPEED_SCENARIO=happy scripts/ux-speed.sh --startup BINARY target/release/examples/mock_openrouter` | 4.11–4.34 → 3.31–3.73; 6 → 6 |
| Resume 500 messages, visible history <300, slow provider | 1124.027 | 1105.511 | Deliberate provider delay dominates; `UX_SPEED_SCENARIO=slow scripts/ux-speed.sh --startup target/release/squad target/release/examples/mock_openrouter SEED_DATA_ROOT` | 12.78–13.29 → 22.11–26.87; 5–13 → 6–28 |
| Resume 500 messages, happy provider | 108.115 | 103.717 | PASS; worst 116.780 → 108.520; same startup command with `UX_SPEED_SCENARIO=happy` and `SEED_DATA_ROOT` | 3.73–4.13 → 3.10–3.20; 6 → 6 |
| PgDn p99, 80×24 / 140×42 | 0.072 / 0.116 | 0.104 / 0.185 | Component PASS; `scripts/ux-speed.sh … target/release/deps/ux_r4_speed-4795061196029e33 --ignored --nocapture --test-threads=1 long_session_` | 13.97–15.58 → 35.05–38.30; 7–9 → 26–35 |
| PgUp p99, 80×24 / 140×42 | 0.067 / 0.115 | 0.131 / 0.179 | Component PASS; same command | same |
| End p99, 80×24 / 140×42 | 0.054 / 0.097 | 0.086 / 0.105 | Component PASS; same command | same |
| Literal search p99, matching / absent | 7.862 / 7.930 | 11.641 / 12.505 | Component PASS; same command. Already within target; search algorithm unchanged. | same |
| Real key-to-frame PgUp p99, 140×42 | 19.039 | 19.453 | Not certified (upper bound >16); `scripts/ux-speed.sh … python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py BINARY FIXTURE SEED_DATA_ROOT` | 2.91–3.11 → 3.00–3.23; 4–5 → 4 |
| Real key-to-frame PgDn p99, 140×42 | 19.055 | 18.786 | Not certified (upper bound >16); same command | same |
| Real key-to-frame End p99, 140×42 | 18.875 | 19.027 | Not certified (upper bound >16); same command | same |
| Real key-to-frame search p99, 140×42 | 19.194 | 19.141 | Not certified (upper bound >16); same command; inserts one `e`, including cloning/reveal and terminal flush | same |
| Real key-to-frame PgUp p99, 80×24 | 18.828 | 18.994 | Not certified (upper bound >16); same real-key command with `UX_SPEED_VIEWPORT=80x24` | 3.13–6.62 → 3.18–6.71; 4–4 → 4–6 |
| Real key-to-frame PgDn p99, 80×24 | 18.808 | 18.493 | Not certified (upper bound >16); same command | same |
| Real key-to-frame End p99, 80×24 | 18.705 | 18.803 | Not certified (upper bound >16); same command | same |
| Real key-to-frame search p99, 80×24 | 18.568 | 18.616 | Not certified (upper bound >16); same command | same |
| RSS fitted slope, KiB/min, after first 5 minutes | +139.651 | −73.760 | Five 30-minute bounded fixture runs each; **production target not certified** due retained timing vectors; `env COMPOSED_SECS=1800 COMPOSED_VIEWPORT=80x24 BINARY` | see ten RSS logs |

The composed fixture retains **10,000 historical cards**, streams twelve members at 40 deltas/s, types at 12 keys/s, enables full effects, and includes actual width changes and visible verdict effects. Each short seven-second run includes one resize per viewport. This is a stricter history size than the requested 500-message navigation fixture. Resize stalls remain in inclusive p99/max statistics. The extra 200×60 viewport is retained in raw output; one final run stops at the unchanged 80×24 gate, so only four after samples exist at 200×60. No requested viewport's five samples were dropped.

The synchronized real-key driver waits for the preparation frame before injecting the measured key. A fixed preparation sleep initially allowed coalesced keys to cancel before rendering; those failed driver runs are retained separately and excluded from the synchronized series. Capture polling includes tmux IPC and observes changed pane contents, rather than an instrumented application draw-completion timestamp. Treat these numbers as end-to-end upper bounds.

The simple `twelve_streams` benchmark is a distinct effects-off fixture, not a controlled effects-off comparison of the composed renderer. It was run separately in the final version. The existing Criterion `fx_frame` target was attempted five times before and after, including the added long-session functions, with `--bench --sample-size 10 --measurement-time 1 --warm-up-time 1`. The added long-session Criterion functions ran before the unchanged full-catalogue warm-frame assertion. That 6-ms assertion failed in four baseline and all five after attempts, aborting the catalogue Criterion sampling in those attempts; those failures remain in the logs. No threshold was bypassed, including under shared-host contention.

## RSS interpretation

All ten bounded-history twelve-stream runs completed at least 1800 seconds. Median ending RSS was **174,900 → 177,236 KiB**. Fitting minute samples after the first five minutes gives a baseline median slope of **+139.651 KiB/min** (range +33.604 to +219.870) and after median **−73.760 KiB/min** (range −215.733 to −11.970). The after observations have no positive fitted slopes, but ending RSS is slightly higher; this is not a memory-saving claim.

The existing composed fixture retains all draw/work/key timing samples in growing vectors. Their capacities and resident pages contribute to the observed whole-process drift. The baseline's small positive slope cannot therefore be called a proven application leak, nor can the after decline alone certify production memory. A future production-process soak or a harness with bounded/prefaulted measurement storage is needed for that target. The two original runs started separately; the remaining four baseline/after pairs overlapped on the same host. These runs assess memory, not isolated latency.

The full-effects soak also retains severe inclusive resize tails: the first baseline/after windows observed 4128.201 / 3957.152 ms maximum frames. The fixture's legacy gate passes those windows because it checks draw p99 and key p95, not the new strict per-frame maximum or key p99 target. Those passing legacy gates are not acceptance of this round's stronger targets.

## Profile and optimization

The real release binary ran in private tmux server `r4h` against the local slow provider, with typing and PgUp/PgDn. Exact driver: `python3 docs/reports/ux-rounds/round-4-speed/real-profile.py`. It starts its own isolated fixture/data directory and uses `sudo -n perf record -F 199 -g -p PID -o /tmp/r4h-real.data -- sleep 20`. This fixture has six seats, so its real-binary run is supplemental evidence, **not** a twelve-seat production certification. It measured 160 typing samples, p99 upper bound 19.042 ms before and 40.575 ms after; tmux IPC, polling and profiling are included. These single-run observations are not five-run acceptance results.

Unprivileged perf failed because `perf_event_paranoid=4`. `sudo -n perf` worked; host settings were not changed. Real-binary `perf report --stdio --no-children --percent-limit 1` found 4.90% in `Palette::finish_buffer`, 4.47% in Ratatui cell comparison, and 3.90% in Crossterm input polling. See `perf-real.txt`.

For resize work: `sudo -n perf record -D 2000 -F 999 --call-graph dwarf,8192 -o /tmp/r4h-resize.data -- env COMPOSED_SECS=12 COMPOSED_VIEWPORT=80x24 target/release/deps/composed_streams-0a6e884922dbda5f`. Delaying collection excludes initial 10,000-card preparation. `perf-resize-before.txt` attributes 5.82% self CPU to `markdown::wrap_lines_policy`, 3.15% to cached-message preparation, and prominent costs to grapheme iteration and allocator/free routines. It has 518 samples and zero lost samples; treat this short sample as a hot-path locator, not precise attribution of wall-clock stalls.

Commit `4285bc3` removes two costs in that confirmed wrapping path:

- A temporary vector per grapheme (and temporary expanded-tab string) becomes borrowed grapheme text with a bounded tab-space loop.
- The word-boundary hash map becomes a monotonic peekable iterator. Word boundaries inside a grapheme are skipped exactly as in the original lookup policy.

| 500 wraps | Before median | After median | Reduction |
|---|---:|---:|---:|
| Width 79 | 3.665 | 2.765 | 24.6% |
| Width 139 | 3.498 | 2.687 | 23.2% |

Exact paired command: `scripts/ux-speed.sh docs/reports/ux-rounds/round-4-speed/wrapping-paired.log target/release/deps/ux_r4_speed-4795061196029e33 --ignored --nocapture wrapping_paired_samples`. Five processes each collect 100 pairs of 500 wraps. These are medians of each process's medians. See `wrapping.html` for the comparison. The product path, widths, styles, effects, word policy and tab policy are unchanged.

Correctness in `crates/squad-tui/tests/ux_r4_speed.rs`:

- `wrapping_buffers_equal_original_after_resize_theme_and_edit` compares exact styled lines and final buffers against the retained original wrapper for narrow widths and 80/140/81/80 resizing, Dark/Light/Mono palettes, styled grapheme boundaries, emoji, tabs, newlines, and an earlier-source edit.
- `wrapping_matches_original_for_arbitrary_styled_unicode` checks the original algorithm across randomized styled Unicode spans and widths 0–159.
- `search_matches_and_rendered_anchors_equal_eager_reference` preserves the original eager search oracle, compares match offsets, and compares cached/fresh transcript buffers at returned anchors across resize, theme and earlier-message changes. Search itself was not optimized because its component target already passed.

## Findings outside this worker's territory

1. `event_loop.rs::frame_deadline` caps redraw at one per 16,666,667 ns. Under continuous streaming, a key immediately after a draw can wait almost 16.67 ms **before** rendering/flush. That policy conflicts with a strict sub-16-ms p99. Integration should consider an immediate input-triggered frame while retaining coalesced stream/effects redraws; verify fairness, typing and CPU with the actual event loop. No scheduler code was edited here.
2. `fx/palette.rs::finish_buffer` and Ratatui full-buffer cell comparison lead the small real-binary CPU profile. Profile dirty-cell finishing and terminal diff work before adding another cache; preserve theme changes and effect protection. The palette file belongs to another worker.
3. `App::refresh_search` clones all loaded card/report text before calling the search component. The component result excludes that cost. If integrated search key latency misses 16 ms, profile cloning plus reveal/layout in `app.rs` before expanding the search index API.
4. Width changes in `composed.rs::prepare` synchronously call `TranscriptView::resize(width)` before painting. The view prepares every retained message. The delayed profile and 10,000-card resize maxima show why a faster local wrapper alone cannot guarantee a 33-ms frame. Integration could budget/incrementally prepare resized messages while preserving canonical source anchors, measured prefix heights and scroll correctness; this requires coordination with composition rather than dropping history or effects.
5. The slow fixture delays **all** requests, including `/models`, by its default 1000 ms (`squad-agents/tests/support/offline/mod.rs`). Its resume wall time therefore includes deliberate provider latency. `happy` must be reported alongside it. Do not call an immediate startup checklist a completed resume.

## Reproduction and limitations

Build helpers sequentially before timing:

```sh
CARGO_BUILD_JOBS=4 cargo build --release
CARGO_BUILD_JOBS=4 cargo build --release -p squad-cli --example mock_openrouter
CARGO_BUILD_JOBS=4 cargo test --release -p squad-tui --test ux_r4_speed --no-run
CARGO_BUILD_JOBS=4 cargo bench -p squad-tui --bench fx_frame --bench composed_streams --bench twelve_streams --no-run
```

The matched CLI commands used these literal paths (the seed was produced by the recorded real-profile driver and UUIDv7 generator):

```sh
UX_SPEED_SCENARIO=happy scripts/ux-speed.sh --startup /tmp/r4h-baseline-squad target/release/examples/mock_openrouter
UX_SPEED_SCENARIO=happy scripts/ux-speed.sh --startup /tmp/r4h-after-squad target/release/examples/mock_openrouter
UX_SPEED_SCENARIO=happy scripts/ux-speed.sh --startup /tmp/r4h-baseline-squad target/release/examples/mock_openrouter /tmp/r4h-profile-vzr4zq19/data
UX_SPEED_SCENARIO=happy scripts/ux-speed.sh --startup /tmp/r4h-after-squad target/release/examples/mock_openrouter /tmp/r4h-profile-vzr4zq19/data
UX_SPEED_VIEWPORT=140x42 python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py /tmp/r4h-baseline-squad target/release/examples/mock_openrouter /tmp/r4h-profile-vzr4zq19/data
UX_SPEED_VIEWPORT=140x42 python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py /tmp/r4h-after-squad target/release/examples/mock_openrouter /tmp/r4h-profile-vzr4zq19/data
UX_SPEED_VIEWPORT=80x24 python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py /tmp/r4h-baseline-squad target/release/examples/mock_openrouter /tmp/r4h-profile-vzr4zq19/data
UX_SPEED_VIEWPORT=80x24 python3 docs/reports/ux-rounds/round-4-speed/real-long-session.py /tmp/r4h-after-squad target/release/examples/mock_openrouter /tmp/r4h-profile-vzr4zq19/data
```

Each real-key command ran five times, baseline and after interleaved within each viewport; immediately preceding uptime/process counts are in its `real-keys500-matched-*` log. The raw logs record actual binary paths and commands. The baseline CLI was rebuilt after the successful workspace gate by temporarily restoring only the owned Markdown file to `2529c89`, preserving the tested optimized executable first, then restoring the optimized file byte-for-byte. `git diff --exit-code -- crates/squad-tui/src/markdown.rs` confirmed exact restoration. No Rust code changed after the successful gate. Matched complete-frame and real-key measurements alternate the preserved executables under the same driver.

Before benchmark binaries were copied to `/tmp/r4h-baseline-{composed,fx,speed}` before recompiling; these are local measurement artifacts and are removed by neither Git nor Cargo. To recreate them, build source `2529c89` with the measurement-only commit applied before the optimization.

The initial startup logs only waited for the visible “Resolving” content. The final `*-full-happy-*` series additionally waits for the bottom-of-screen startup footer, and is used for the complete-frame target. Earlier logs remain supplemental.

The startup helper creates temporary isolated homes/data roots and only fixture-owned provider exports. `SEED_DATA_ROOT` is a completed disposable real-room store extended using `python3 docs/reports/ux-rounds/round-4-speed/seed-session.py SEED_DATA_ROOT`; the script asserts exactly 500 displayed events and SQLite integrity. Use only a disposable fixture root. IDs must be UUIDv7; a discarded UUIDv4 seed passed SQLite integrity but failed protocol decoding, producing an empty transcript. Failed generator investigation is not included as a successful baseline.

No live OpenRouter calls, `.env` reads, real API keys, feature removals, or assertion changes. Real twelve-seat terminal latency, physical display timing, a 30-minute production-process terminal soak, isolated-host behavior, and macOS were not measured. The 30-minute memory run uses the actual composed reducer/widgets/effects fixture, bounds its twelve live tails, and retains its 10,000-card history; it does not prove flat RSS when retaining unbounded new messages. Absolute differences between separate samples are heavily confounded by load, and some final component p99/max values are worse even where production code is unchanged.

## Validation

The final uninterrupted gate exited **0: 2,118 passed, 0 failed, 7 ignored**, across 339 Cargo test-result harnesses. Formatting and workspace/all-target Clippy with `-D warnings` passed in the same chained run. The seven ignores include the four existing manual/child-entry tests and three explicitly manual release timing helpers. Full output is retained compressed in `gate-output.log.gz`; totals are in `gate-summary.json`.

Required gate command:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG CARGO_BUILD_JOBS=4 bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The first attempt failed formatting of the retained test oracle; `gate-first-format-failure.log` preserves it. Formatting was corrected in `eb365cb` and the gate restarted from the beginning. No assertions were weakened. `bash -n scripts/ux-speed.sh` passes; shellcheck is unavailable on this box.

Final cleanup: `cargo clean` exited 0 and removed 58,963 files (134.3 GiB). No build followed cleanup. `cleanup.log` retains the output.
