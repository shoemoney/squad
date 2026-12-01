# Long-session memory investigation

Baseline: `8705ad62`, on `perf/r6-memory-growth`, released v0.6.0 plus the existing setup fixes. Linux dev2, Rust 1.99.1. Only the offline `soak` provider was used. No real environment file or provider credentials were read.

## Reproduction

Read `scripts/ux-soak.sh` first. Its midpoint quit/resume replaces the process, so this investigation uses its same provider and twelve-member roster in a continuous process instead. `scripts/ux-memory.py` submits 90 questions at three-second intervals, samples `/proc/PID/status` and the read-only session store every two seconds, waits 15 seconds for final replies, idles for five minutes, then pages in both directions, searches an old marker, and cycles 80×24, 200×60, 120×36 and 140×42 three times. The initial viewport is 140×42, status bar off, effects enabled. Every run checks exactly 1,080 completed replies and no failed work. The text of all replies is 1,828,140 bytes.

This compresses the original 90-question load into about 4.5 minutes of message traffic. RSS slope per minute is consequently higher than a question every twenty seconds; the report distinguishes measured slopes from rate-normalized estimates. Five idle minutes and the action phase bring the normal run to about eleven minutes. Counted messages are durable `message.final` events, not streamed chunks.

Heaptrack 1.5.0 and GDB 17.1 (including libc debug symbols and their Ubuntu dependencies) were installed locally on dev2. Ruff was fetched through `uvx` to format the Python measurement driver. Release builds use `CARGO_BUILD_JOBS=8 CARGO_PROFILE_RELEASE_DEBUG=1`. Heaptrack is a separate repetition, with a short idle, terminated with SIGTERM before Rust destructors run. Thus Heaptrack's “leaked” bytes here mean allocations retained by the live session, not leaks after ordinary shutdown. RSS measurements are from uninstrumented processes; Heaptrack overhead is excluded.

The before run's active phase had no competing build. A speed-test compilation overlapped its idle phase, but RSS held constant. An intermediate implementation was discarded: its full-app RSS guard failed and another worker's build contaminated its idle phase. The final measurements below use a quiet-host repetition, excluding that checkpoint. Those measurements used the original fail-on-build guard. The follow-up harness below waits through compiler/linker activity or host pressure, records excluded pauses, restarts interrupted idle windows, and rejects any swapped room pages.

## Baseline

`before.tsv` contains all samples. Ordinary least-squares RSS slope over the active phase: **51.852 MiB/min**, from 39.23 to 280.01 MiB. At the original twenty-second question cadence the equivalent message-proportional slope is **7.778 MiB/min**; this is a normalization, not another thirty-minute measurement. After 600 replies, the next 480 added **106,900 KiB / 480 = 222.7 KiB per reply**. This exceeds the regression budget of 64 KiB/reply by 3.48×.

Five idle minutes: **280.01 → 279.82 MiB**, slope −0.050 MiB/min. Paging held at 279.82 MiB. Search moved RSS to 281.93 MiB. Resizes peaked around 303 MiB, then the final level was 285.07 MiB. Memory grows with new messages and retained presentation; there was no continuing idle/frame leak in this reproduction.

Event counts were 90 user messages, 1,080 final messages, 1,080 work-state events, 4,320 usage records and 4,320 budget-state events. The earlier per-chunk store defect is already absent on this base: streaming deltas remain ephemeral. The observed memory growth therefore survives that fix.

## Result after the presentation fix (32 default workers)

The same 90-question run ended traffic at **125.36 MiB**, versus **280.01 MiB** before. Its active-phase fitted slope is **18.052 MiB/min** at the dense three-second cadence, versus **51.852 MiB/min** before. The rate-normalized equivalents at twenty-second cadence are approximately **2.708 versus 7.778 MiB/min**. These are not claims of flat RSS while adding history.

![RSS against completed replies](rss.svg)

| Completed replies | Baseline RSS, MiB | Presentation fix RSS, MiB |
|---:|---:|---:|
| 0 | 39.23 | 39.34 |
| 120 | 72.57 | 54.56 |
| 240 | 99.16 | 66.55 |
| 480 | 151.02 | 87.47 |
| 600 | 175.61 | 95.36 |
| 840 | 229.47 | 110.91 |
| 1,080 | 280.01 | 125.36 |

Five idle minutes held **125.36 → 125.36 MiB**, fitted slope zero. Paging ended at 125.37 MiB; search at 125.78 MiB; resize and the final level at 126.34 MiB. No additional width-keyed cache accumulated. `after.tsv` contains the samples and `environment-after.json` identifies the exact executable and host conditions.

The extended default-allocator run doubled the traffic to **180 questions / 2,160 replies**. Active slope was **14.983 MiB/min** overall; from reply 600 onward it was **13.971 MiB/min** and **59.964 KiB/reply** by endpoint growth. After reply 1,080 it remained about 59.77 KiB/reply: it did not flatten with continuing traffic. The subsequent five idle minutes held **187.80 MiB**. It passed the final full-app growth guard and exact completion/failed-work checks. `extended.tsv` retains the whole run. Its later action/final RSS includes the explicit allocator diagnostic below; those lower values are not automatic idle recovery.

The initial 1,080-reply repetition ran the earlier zero-allowance guard and exited 1 because 480 replies grew 30,724 KiB, just **one 4 KiB page** above `480 × 64 = 30,720 KiB`. The final guard preserves 64 KiB/reply and adds a fixed 1 MiB allowance for page/sampling variation. The archived baseline fails that same final budget (106,900 KiB versus 31,744 KiB allowed); the 1,080-reply data passes it; the extended run actually executed the final guard and exited zero. No per-reply budget was increased to hide a result.

The final retained Heaptrack result is **39.94 MB**, down **72.5%** from 145.44 MB. Peak live heap fell **158.71 → 54.82 MB**. Allocation calls were **123,696,996 → 100,012,600** in the separate instrumented repetitions; asynchronous frame scheduling can affect the call total. `heap-after.txt.gz` and `sites-after.json` preserve the final stacks and caller totals.

| Retained caller group | Before, bytes | After, bytes |
|---|---:|---:|
| `wrap_lines_policy` | 96,246,162 | 3,822,928 |
| `MarkdownRenderer::update` | 7,860,102 | 3,455,714 |
| `CachedMessage::prepare` | 4,131,762 | 555,840 |
| `padded` | 2,809,320 | 1,264,012 |
| `Session::reduce` | 13,566,958 | 13,570,206 |

The largest remaining group is the existing canonical session/event projection, including accounting envelopes. Its policy and accounting production were left unchanged. The stored accounting envelopes are part of the named residual footprint, not a new per-chunk leak.

## Why RSS exceeds live heap

After the extended five-minute idle, GDB captured `malloc_info` before calling a **diagnostic-only** `malloc_trim(0)`. The process had **37 threads**, including **32 Tokio workers**, and **37 glibc arenas**. Arena system space was 170,647,552 bytes; its free chunks totaled **122,724,491 bytes**. Arena in-use space plus direct mmap allocations was 68,353,989 bytes; this includes allocator overhead and is not directly the same metric as Heaptrack's requested live bytes. Zero bytes were swapped.

The trim returned 1 and reduced RSS **192,312 → 133,412 KiB**, releasing **58,900 KiB (57.52 MiB)** to the OS without dropping session text or layouts. The second allocator dump still reports free virtual arena space: trimming can discard physical pages while leaving arena address space reserved. XML dumps and before/after process status are archived beside the TSVs. This proves that part of the residual resident footprint is unused allocator capacity; it is not an unreachable Rust object collection. No automatic trim was added to production.

A separate identical 1,080-reply control set only `MALLOC_ARENA_MAX=2` in the child's cleared environment. It ended traffic and five idle minutes at **98.37 MiB**, compared with **125.36 MiB** under defaults. Dense active slope was **11.527 MiB/min**, compared with 18.052 under defaults. Its allocator dump confirms **two arenas**. All 1,080 replies and the growth guard passed. The control's input/paint contention behavior was not benchmarked; this setting is diagnostic, not a production recommendation.

The initially protected startup location was **`crates/squad-cli/src/main.rs:401`**, where `tokio::runtime::Runtime::new()` created the runtime. The initial presentation commit left runtime concurrency unchanged. The owner subsequently authorized permanent changes; the follow-up below bounds the default runtime pool. Allocator selection and glibc startup policy remain unchanged. Accounting-related residual retention is named precisely at **`crates/squad-tui/src/session.rs:2270`**, `snapshot.events.push(e)`: the event vector subsite is 8.78 MB at 1,080 replies, with its broader reducer group 13.57 MB. Pruning accounting history would require checking all replay/export consumers, so that policy is also unchanged.

## Permanent runtime follow-up (2026-12-01)

With authorization to make permanent changes, `crates/squad-cli/src/async_runtime.rs` now builds the frontend runtime with at most four workers (or fewer when CPU availability is smaller). CLI room/send, MCP and online diagnostics use the same helper. An explicit `TOKIO_WORKER_THREADS` still uses Tokio’s own override. Provider calls remain asynchronous: four workers do not limit the roster to four members. No allocator library, unsafe code, forced trimming, billing policy or accounting-history pruning was introduced.

The complete 90-question follow-up is archived in `runtime/samples.tsv`, with its executable hash, host metadata, phase summary and recorded pauses. It completed **1,080 replies** with no failed work. Active OLS growth was **13.090 MiB/min** after excluding three compilation pauses (89.12 seconds total); at the original twenty-second cadence the message-rate normalization is **1.963 MiB/min**. Traffic settled at **109.09 MiB**, compared with presentation-only 125.36 and base 280.01 MiB. From reply 600 to 1,080, growth was **22,700 KiB / 480 = 47.292 KiB/reply**, below the whole-app budget. CPU load during active samples ranged from 5.79 to 22.54, with no compiler/linker at sampled points, at least 40% available RAM and no swapped room pages; the first quiet four-worker traffic/idle repetition independently measured 13.456 MiB/min and held 105.80 MiB, but its later paging was interrupted by another build and it is not used as the complete final run. The plotted permanent-fix curve uses the complete follow-up, not that lower partial result.

The final uninterrupted **five-minute idle window held 84.18 → 84.18 MiB** (298.02 seconds between the first and last two-second samples of the 300-second wait). The whole idle phase lasted 22.2 wall minutes because short compilations restarted the quiet-window timer; primary RSS declined 109.09 → 84.18 MiB across that longer period. This is not a claim that the app automatically returns 25 MiB in exactly five minutes: host compilation and physical-page reclamation occurred during the excluded periods. No forced trim was called. The earlier quiet repetition’s ordinary five idle minutes held 105.80 MiB. A supplementary five-minute `pidstat` series recorded 82.36 → 82.10 MiB, no major faults and nine minor faults; it uses its own RSS field and is not stitched into the primary `/proc/status` curve. `idle-window.json` identifies the final quiet window.

Paging ended at **84.25 MiB**, search at **85.17 MiB**, and repeated resize/final at **85.96 MiB**. Nine threads and zero swapped room pages held throughout sampled phases. All completion and growth assertions ran to completion, as shown by the original log’s final next-action guidance. The execution tool nevertheless returned status **143** after completion; that unexplained status is preserved rather than described as a zero-exit soak. The exact post-run assertion block was independently re-executed read-only against the saved samples/store and exited **0**; `validation.json`, `validation.txt` and `soak.txt` retain the distinction. All recorded app, fixture and private tmux PIDs were gone afterward.

The paired terminal runs show **37 → 9 total threads** on dev2: 32 → 4 Tokio workers, plus the existing other threads. The private-child unit test verifies the bound and an explicit three-worker override. The complete-app soak additionally asserts no more than twelve threads in its active phase; reverting the CLI call sites on this host fails that guard.

A new Heaptrack repetition retained **39,746,820 bytes** (39.75 MB), with a **54.55 MB** peak and 100,158,553 allocation calls. `runtime/heap.txt.gz` preserves allocation stacks, and `runtime/sites.json` groups bytes by the nearest frame whose defining crate is a Squad crate (generic allocator frames are skipped). Its largest group is `Session::reduce`, 13,821,254 bytes; renderer update is 4,323,298; wrapping is 3,822,928; fixed feed creation is 2,315,965; composed prepare is 1,850,262; completion cloning is 1,844,520; row padding is 1,264,012. The retained heap is close to the presentation-only 39.94 MB: fewer workers address spare resident allocator capacity, not canonical history. Instrumented RSS and timings are excluded from the uninstrumented comparison.

`scripts/ux-speed.sh` ran five pairs of the prebuilt presentation-only executable and the four-worker executable at each size. `scripts/ux-runtime-keys.py` resumes a disposable, settled 500-message fixture room with effects enabled and records 100 input acknowledgements and 100 each of Page Up, Page Down and End. Preparation keys are acknowledged before timing; navigation waits for transcript-body changes rather than rotating tips or the editor. Times include tmux process/capture overhead and are upper bounds on terminal-frame acknowledgement, not physical display latency. All ten pairs completed with zero Cargo/rustc processes. Raw logs and median per-run p99 are under `runtime/keys-*`.

| Real-terminal acknowledgement | Before runtime bound p99, ms | After runtime bound p99, ms |
|---|---:|---:|
| Input echo, 140×42 | 19.951 | 19.803 |
| Page Up, 140×42 | 18.203 | 18.523 |
| Page Down, 140×42 | 18.169 | 18.143 |
| End, 140×42 | 18.215 | 18.145 |
| Input echo, 80×24 | 19.838 | 19.697 |
| Page Up, 80×24 | 17.790 | 17.966 |
| Page Down, 80×24 | 18.019 | 17.940 |
| End, 80×24 | 17.819 | 17.988 |

These runs show no meaningful interaction regression from the smaller pool. The pre-existing approximately 20 ms input acknowledgement remains above the requested 8 ms target; the change does not claim to fix that scheduler cadence. The TUI component and cold-layout paint measurements below remain the evidence for reconstruction cost.

## Speed and rendering

`scripts/ux-speed.sh` ran five successful repetitions before and after with prebuilt release binaries and zero actual Cargo/rustc processes. The table uses the median of each run's p99; all raw runs and host load are archived. A 32-layout candidate's logs are retained separately and are not the final comparison.

| Component, 500 messages | Before p99, ms | Final p99, ms |
|---|---:|---:|
| Page Down, 80×24 | 0.066 | 0.036 |
| Page Up, 80×24 | 0.063 | 0.034 |
| End, 80×24 | 0.055 | 0.030 |
| Page Down, 140×42 | 0.114 | 0.060 |
| Page Up, 140×42 | 0.113 | 0.060 |
| End, 140×42 | 0.096 | 0.054 |
| Search, matching | 7.895 | 8.121 |
| Search, absent | 7.898 | 7.739 |

The **600-card cold reconstruction plus paint** test measured median run p99 **1.067 ms**, worst run p99 **1.107 ms**, passing the 8 ms budget in all five runs. Hot 500-message paging improves; an evicted layout is cheap enough to reconstruct. Search was unchanged by this fix, and matching search remains slightly over 8 ms in some samples. These are component measurements, not physical-display input-to-paint certification; no claim is made that every existing interaction on this base meets 8 ms.

## Allocation attribution

The baseline live heap ended at **145.44 MB** (decimal), with a 158.71 MB peak and 123,696,996 allocation calls. `heap-before.txt.gz` preserves Heaptrack's retained stacks; `sites-before.json` groups retained bytes by the nearest project caller (Rust v0 symbols are kept verbatim). Caller groups include multiple allocation sites; do not add them to the separately quoted subsite sizes.

| Baseline retained caller / allocation | Bytes | Judgment |
|---|---:|---|
| `markdown.rs:629`, `wrap_lines_policy`, per-grapheme spans and strings | 96,246,162 | Unjustified representation overhead; 82.33 MB is the span-vector growth subsite alone. |
| `session.rs:2270`, `Session::reduce` and its retained envelope/payload state | 13,566,958 | Canonical session/event state. The event vector subsite is 8.78 MB. Retained intentionally for replay/export; unchanged. |
| `markdown.rs:103–168`, `MarkdownRenderer::update` | 7,860,102 | Parsed/style/source state was kept for every message. Now bounded by the layout LRU. |
| `widgets/transcript.rs:105–174`, `CachedMessage::prepare` | 4,131,762 | Includes row anchors, anchor-source duplicates and presentation data. Canonical row anchors remain; finished incremental anchor copies are released. |
| `markdown.rs:639–645`, `padded` | 2,809,320 | Row-vector padding allocations, also retained per historical layout; now bounded. |
| `bus/in_process.rs:21`, feed channel storage (subsite) | 2,293,760 | Fixed-capacity channel, not an undrained unbounded queue. |
| `composed.rs:308`, `TranscriptView::resize` source sanitization subsite | 1,820,000 approx. | Sanitized source copy for all layouts, now bounded. |

The feed and input queues are bounded, and effects deduplication retains 256 IDs. No profiler evidence made SQLite page/statement caching, undo, effects, or animations the cause. Width reflow replaces each layout rather than keeping a map of every width; resize amplifies allocation churn but does not accumulate one permanent layout per width. Shared syntax assets and runtime/channel infrastructure account for some fixed allocations. The above named Markdown/transcript allocations are the actionable dominant sites.

## Change and correctness

The wrapper constructs ASCII style runs directly, avoiding both permanent per-grapheme spans and temporary per-grapheme allocations. It trims trailing wrap delimiters within a run. Unicode spans stay separate: joining them can change Ratatui clipping or contextual width. A cell-level oracle caught the standalone zero-width case during development; the corrected implementation preserves those boundaries.

Transcript layouts use an LRU capped at **512 messages**. Insert/update, history painting and resize touch the LRU; the least recently used Markdown renderer is dropped at the cap. Source text, exact measured height and source-row anchors remain. Visiting an evicted message rebuilds its Markdown layout once and puts it back into the LRU. Reindexing reconstructs LRU membership after prepend/removal. Completed replies release their incremental anchor-source copies.

A 32-layout candidate reduced heap but made cold paging p99 around 1 ms instead of around 0.1 ms. It was rejected. The 512 bound keeps a 500-message session hot while bounding long-session derived state. All glyphs, styles, row counts, canonical source anchors and wrap policies are compared against the original implementation. The Unicode property test now compares full rendered cells instead of internal span segmentation; resize/theme/edit tests retain their cell-level assertions. The eviction test paints old messages against fresh layouts at several widths and checks the cap after every visit.

The presentation fix edited no wizard, startup, picker, tournament-widget or accounting source. The subsequently authorized runtime change edits the three runtime construction calls in CLI main; the wizard, picker, tournament widgets and accounting remain unchanged. Retained accounting envelopes contribute to canonical event state, but this investigation does not change their production or retention policy. The fixed feed allocation is reached through startup stacks; it is bounded and is not a startup leak needing an edit.

## Regression guards

- An ordinary Linux test starts a private child process, warms 600 realistic rich-text messages beyond the cache cap, then adds 1,000 messages and paints the tail. RSS growth must stay at or below **24 KiB/message**. Isolation avoids another test's allocator high-water state contaminating the result.
- The real offline soak asserts **64 KiB/reply plus a fixed 1 MiB sampling allowance** after 600 replies, covering the complete app, its events/work/context and allocator behavior. Baseline data fails this budget at 222.7 KiB/reply. It also checks exact completion count and absence of failed work.
- The runtime’s private-child test checks the default worker bound and explicit override; the whole-app soak also rejects more than twelve active threads on its normal fixture path.
- The private layout test verifies a maximum of 512 retained renderers while traversing more than 512 cards, including resize and source anchors.
- The manual release cold-navigation helper cycles 600 cards with a coprime stride beyond the cache capacity, measures reconstruction plus paint, and requires p99 below **8 ms**. Ordinary CI does not impose a shared-host timing threshold.

## Reproduce the commands

Build once on a quiet dev2, then measure without compilation:

```sh
CARGO_BUILD_JOBS=8 CARGO_PROFILE_RELEASE_DEBUG=1 cargo build --release -p squad-cli --bin squad --example mock_openrouter
python3 scripts/ux-memory.py "$PWD/target/release/squad" "$PWD/target/release/examples/mock_openrouter" /tmp/squad-memory-run
python3 scripts/ux-memory.py "$PWD/target/release/squad" "$PWD/target/release/examples/mock_openrouter" /tmp/squad-memory-profile profile
heaptrack_print /tmp/squad-memory-profile/heap.zst -a 0 -p 0 -T 0 -l 1 -n 15 -s 2 --flamegraph-cost-type leaked -F /tmp/retained.stacks
CARGO_BUILD_JOBS=8 CARGO_PROFILE_RELEASE_DEBUG=1 cargo test --release -p squad-tui --test ux_r4_speed --no-run
scripts/ux-speed.sh /tmp/speed.txt target/release/deps/ux_r4_speed-HASH --ignored --nocapture --test-threads=1
```

The runtime follow-up’s paired terminal comparison is repeatable with two prebuilt executables and a disposable settled seed containing exactly 500 user/final messages (and no pending work):

```sh
scripts/ux-speed.sh /tmp/runtime-keys-140.txt python3 scripts/ux-runtime-keys.py /absolute/before-squad /absolute/after-squad /absolute/mock_openrouter /absolute/seed-data
UX_SPEED_VIEWPORT=80x24 scripts/ux-speed.sh /tmp/runtime-keys-80.txt python3 scripts/ux-runtime-keys.py /absolute/before-squad /absolute/after-squad /absolute/mock_openrouter /absolute/seed-data
```

The measured seed contained 216 completed fixture replies, 18 questions and 266 historical entries added with `scripts/seed-session.py`. Neither comparison submits a new provider question; both resume the same copied store. The new tools print review/repeat/help/exit commands on completion or failure. The memory driver’s default `--busy wait` records pauses for compiler/linker activity or available RAM below 40%; `--busy fail` retains the abort behavior. A pause during idle restarts the entire five-minute window. `measured_seconds` excludes paused time; raw wall time remains in `seconds`. `VmSwap` must remain zero. Mere Cargo parents waiting on tests are not treated as compilation, but the RAM check still applies. CPU load is recorded with each RSS sample rather than used as a cutoff: completion counts, retained bytes and unswapped residency remain measurable during test CPU work. Timing comparisons use the stricter zero-Cargo quiet-host metadata.

The speed wrapper previously exited under `set -o pipefail` when `pgrep` found no compiler—the desired quiet-host condition. Its count now handles that case. No measurement command builds while sampling speed. Private tmux servers and fixture processes are cleaned up by their own PIDs. Fixture stores/raw heap recordings remain outside Git under `/tmp/r6-*`; the report retains sampled TSVs and compressed profiler text rather than large binary profiles.

## Validation and cleanup

Targeted release checks passed the Markdown, transcript, layout eviction/source-anchor, growth and cell-oracle tests, plus all five final speed repetitions. No snapshot golden was accepted or changed. Shellcheck passes `scripts/ux-speed.sh`; Python compilation checks the new driver. The presentation commit passed the uninterrupted command below. The permanent runtime follow-up is gated once again on its final head, with eight Cargo jobs and serial test execution. Debug information and incremental output are disabled for this gate to keep disk use below the shared host’s available capacity; no test is skipped. Its actual result/head are recorded in `/tmp/r6-runtime-gate.log` and `/tmp/r6-runtime-gate-head` and reported with the branch handoff, so no post-gate source edit is needed.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Only the task's own PIDs/private tmux servers were terminated. `cargo clean` follows the successful final gate. The branch is pushed without a release tag or main update.
