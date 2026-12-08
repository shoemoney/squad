"""Build the checked-in report from retained measurements, never substitute values."""
import json, pathlib
root = pathlib.Path(__file__).parent
s = json.loads((root/'summary.json').read_text())
rows = [
 ('Typing p99, alternating control begun in quieter window', 'quiet_paired_typing_p99_ms', 'median'),
 ('Typing p99, earlier alternating control during shared load', 'paired_typing_p99_ms', 'median'),
 ('12-stream synthetic key p99 (fixed 60 Hz driver)', 'composed/composed/key_p99_ms', 'median'),
 ('12-stream worst inclusive frame, worst of all runs', 'composed/composed/frame_max_ms', 'worst'),
 ('12-stream inclusive frame maximum, median of runs', 'composed/composed/frame_max_ms', 'median'),
 ('Cold complete startup frame, quieter control', 'quiet_start/cold/first_frame_upper_bound_ms', 'median'),
 ('Resume 500, quieter control', 'quiet_resume/resume/resume_history_visible_upper_bound_ms', 'median'),
 ('Cold complete startup frame, shared-load series', 'start/cold/first_frame_upper_bound_ms', 'median'),
 ('Resume 500, history visible, happy provider', 'resume/resume/resume_history_visible_upper_bound_ms', 'median'),
 ('Real PgUp p99, 500 messages', 'keys/PPage/p99_upper_bound_ms', 'median'),
 ('Real PgDn p99, 500 messages', 'keys/NPage/p99_upper_bound_ms', 'median'),
 ('Real End p99, 500 messages', 'keys/End/p99_upper_bound_ms', 'median'),
 ('Real search p99, 500 messages', 'keys/search_e/p99_upper_bound_ms', 'median'),
 ('Component PgUp p99', 'component/PgUp/p99_ms', 'median'),
 ('Component PgDn p99', 'component/PgDn/p99_ms', 'median'),
 ('Component End p99', 'component/End/p99_ms', 'median'),
 ('Warm component matching search p99', 'component/evidence/p99_ms', 'median'),
 ('Warm component absent search p99', 'component/absent/p99_ms', 'median'),
]
def pair(size,key,field):
 vals=[s[p][size].get(key) for p in ['before','after']]
 return ' → '.join('not measured' if v is None else f'{v[field]:.3f} (n={v["n"]})' for v in vals)
table='| Measure, milliseconds | 140×42 before → after | 80×24 before → after |\n|---|---:|---:|\n'
for name,key,field in rows:
 table += f'| {name} | {pair("140x42",key,field)} | {pair("80x24",key,field)} |\n'
idle='| Viewport | CPU, % of one core, before → after | Terminal bytes, before → after |\n|---|---:|---:|\n'
for size in ['140x42','80x24']:
 idle+=f'| {size} | '+ ' → '.join(str(s[p][size].get('idle_cpu_pct')) for p in ['before','after'])+' | '+' → '.join(str(s[p][size].get('idle_terminal_bytes')) for p in ['before','after'])+' |\n'
text='''# Round 5: input scheduling and prepared search

Production changes remove the frame-tick wait after terminal input and reuse search source preparation. **This pass does not certify every requested target.** Synchronous full-history resize still exceeds 33 ms, and default UI/effect timers still repaint an otherwise inactive room. Shared dev2 load also prevents an isolated-host latency claim.

## Source and method

Baseline production source: `a7134115`, integration/v0.6.0, compiled before production edits. Optimized production source: `32ec91a9` (search `66694ec`, scheduler `34d4249`, deterministic deadline tests `32ec91a9`). Later commits change measurement tooling, tests or evidence. The final branch head and required gate result are reported in the handback; the required gate runs after this report is committed.

Both frozen CLIs use `CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter`, rustc 1.99.1, dev2, 32 logical CPUs and 30 GiB RAM. Memory was checked before release builds (16–19 GiB available). Builds in this session were sequential and queued behind other Cargo work. Other sessions sometimes began builds/tests after ours started. No measurement starts a build. Fixture only, cleared child environment, `--env-file /dev/null`, private tmux servers. No provider calls or credential-file reads.

Frozen executable SHA-256:

- before: `81ddc1dbcff096f00650ac79e9f4c4c6306123d3a2eac0e3d4a92589405d7c86`
- after: `ebad16a664f6eedee4df079d35345f4b93c977b97d12a0c4b4a9547e69e3e714`

The primary series uses the same corrected harness for both executables, `run-series.sh /var/tmp/squad-r5-speed`. The fixture database contains exactly 500 displayed messages and passes SQLite integrity checks (`seed.log`). Each real-key and typing run measures 100 samples; each entry below reports the median of per-run p99s, **not** a pooled percentile. Startup/resume entries are medians of five launches. Worst-frame rows explicitly distinguish worst observed from median per-run maximum. `summary.json` is generated from raw logs by `summarize.py`; no missing number receives a fallback.

Cold first frame uses the original Resolving-screen plus bottom Ctrl+C-footer condition; resume separately waits for historical content. Real terminal typing/paging/startup measurements retain the fixture's `SQUAD_FX=off` export identically before/after; they do not certify full-effects streaming input latency. The composed streaming fixture uses full effects, and settled-idle probes explicitly override to full effects. Real terminal measurements include tmux injection, capture polling and IPC, so they are upper bounds, not instrumented draw-completion or physical-display timestamps. `real-long-session.py` acknowledges each navigation preparation with an editor marker and its full erase (so End need not change an already-bottom viewport), observes transcript-body changes for paging and literal query status for search; typing waits for the erase frame. Search repeats insertion/removal of `e`; warm component searches reuse a query and index. The first query still pays source preparation, and per-run real-key maxima remain in the logs. Sub-8-ms p99 does not promise every search operation takes under 8 ms.

The unchanged composed benchmark retains 10,000 historical cards, twelve streams at 40 deltas/s, typing at 12 keys/s, full effects, a visible verdict and a resize in every seven-second run. Each requested size runs separately so failure at one size cannot prevent measuring the other. Its own fixed 60 Hz loop inserts keys and renders: **it cannot measure a production event-loop scheduling improvement.** It remains useful for inclusive rendering/resize tails. Its legacy PASS line does not certify the stricter 33-ms maximum or 8-ms input target. No threshold, history, effect, sample count or scenario was reduced.

## Before and after

'''+table+'''
An additional fixed five-pair control began with no active Cargo/compiler process and one-minute load below 6 (the existing soak runner threshold). All its runs remain, regardless of their latency; loaded controls are retained as separate rows. Startup/resume were also repeated in that window because those paths are unchanged. The quieter alternating typing control is also plotted in [typing.html](typing.html). All rows retain their actual successful-run counts. The earlier pre-acknowledgement navigation series had one baseline preparation failure at each size and is retained in `pre-navigation-ack-fix/`. Both executables were rerun with the same acknowledgement fix. Pre-readiness typing attempts remain in raw logs and are not accepted as latency samples.

## What changed and what it moved

1. `event_loop.rs`: pending terminal input bypasses the previous-draw cap; queued input still coalesces before painting. Feed/effect frames retain the 16.67-ms cap and bounded feed batches. Already-due deadlines return immediately instead of registering a Tokio sleep. This moves real typing, paging, End and search latency; it cannot move the synthetic benchmark's independent frame clock. Tests verify immediate input deadlines, paced background work, disarmed idle and no timer-resolution delay.
2. `search.rs` and the search path in `App`: borrow the loaded card/report text instead of cloning all documents per edit. Cache the raw source, sanitized source and grapheme boundaries, rebuilding only when the source changes. Prune documents no longer present or durable on refresh; compute collapsed/reveal state from current documents. Reuse preparation across query changes and close/reopen. This moves warm search preparation; navigation components were already cheap. Tradeoff: retained source and offset memory for the last searched loaded window. The cache is not a persistent search database.

No production optimization was tried and reverted. Palette and composition changes were considered and left untouched after profiling; no claim is made that they got faster. A first scheduler integration test mixed Tokio's paused clock with the app's wall clock, failed before the initial draw, and was replaced with deterministic deadline tests. The retained failed targeted-test log is not a failed final gate or a timing sample.

## Idle, 30 seconds per executable and viewport

One pidstat window per cell, full effects explicitly enabled and default tips retained, after three initial seconds plus 25 extra warmup seconds. The four independent before/after rooms run concurrently, each with its own copied 500-message store and private server. This gets past startup ambience without disabling effects or tips. Earlier fixture-off settled windows remain in `fixture-fx-off-settled/`, and post-startup windows remain in the raw logs; this table uses the settled windows.

'''+idle+'''
The no-repaint goal is **not met**. `App::expire` at `app.rs:1075` and `ui_deadline` at `app.rs:1094` rotate tips every eight seconds. `fx/manager.rs:505` also permits startup ambience wakeups for 20 seconds after a cue. Changing those presentation policies is outside this pass's search-only App scope. Effects and tips were not disabled to obtain a zero. The existing five-second idle scheduler test does not cover the eight-second tip deadline. These low CPU values are observations, not evidence of zero wakeups.

## Profiles and costs outside this pass

- `perf-real-before.txt`: 2,802 samples, zero lost. Search-driven run: grapheme iteration 68.27% self CPU, sanitize 10.94%, grapheme-boundary vector collection 3.74%. The source cache removes repeated preparation, rather than only optimizing document clones. Sample percentages locate work and are not wall-clock savings.
- `perf-resize-before.txt`: 500-message real resize drag, zero lost samples. Two grapheme iterators account for about 25.5% self CPU, wrapping 12.19%, `CachedMessage::prepare` 2.24%; allocator and word-boundary traversal are also prominent.
- `perf-composed-before.txt`: delayed collection excludes initial 10,000-card preparation; 253 samples, zero lost. Grapheme traversal, wrapping, allocator work and span rendering dominate. Small sample, hot-path locator only. `Palette::finish_buffer` is below the 0.5% reporting threshold in these profiles; the composed fixture uses truecolor/dark, whose finishing path already returns immediately.
- `composed.rs:307` calls `TranscriptView::resize`. The full-history work is in **`widgets/transcript.rs:292`**, which calls **`CachedMessage::prepare` at line 104** for every retained message; **`markdown.rs:546`** does the wrapping. Correct heights and canonical anchors depend on that synchronous work. Those files are outside the authorized set. Removing that call, dropping history, or using guessed heights would change behavior. A coordinated height-index/reflow design is needed to address the resize maximum.
- Terminal teardown can leave an input reader spinning after TTY hangup. `perf-leftover.txt` has 987 samples, zero lost: 41.09% in kernel syscall return and 5.61% in Crossterm's Unix event reader, with `hung_up_tty_read` present. The production reader is installed at **`room_adapter.rs:256–258`** and joined at **line 273**; Crossterm 0.29's `event/source/unix/mio.rs:96` reads the TTY. The dependency's `Ok(0)` branch loops without reporting EOF. That path is outside this pass and remains unchanged. It is a teardown finding, not connected-room idle CPU.

## Harness repairs and rejected measurements

Four independent measurement repairs are separate commits:

- `54c6ce88`: `pgrep` returns 1 when no Cargo process exists. With `set -e -o pipefail`, the original wrapper aborted a run before measurement. Count exact process names and tolerate zero matches. `pre-count-fix/` retains partial series; they are not the primary table.
- `fc7d645d`: killing a tmux pane did not reliably terminate the hung-up input reader. Eight orphaned probes from earlier runs consumed about one core each and invalidated those timings. A retained-lock hypothesis was not established; the later first-key captures separately exposed the readiness error. They were profiled and terminated by exact PID. Cleanup now checks the executable path **and** disposable data root and reaps any survivor after the timed portion. `test-ux-probe-cleanup.py` proves an identical executable in a sibling root survives. `pre-cleanup-fix/` retains all contaminated series and failures. Primary numbers rerun both executables on the corrected harness, with no scenario shortened. This repairs probe lifecycle; it does not hide or fix the production hangup defect.

- `b14b27c7`: fixed-sleep typing could inject the very first key before the actual editor was ready. The loaded startup loop (`startup.rs:156–163`) handles cancel/help and drops ordinary keys. Failed captures show `key000` missing, not slow painting of an accepted key. The alternating control waits for visible historical content and the editor footer before starting timing; both executables use the same check, sample count and two-second key visibility deadline. All earlier attempts and failures remain. Settled idle adds warmup, not disabled presentation features.

- `21f552f3`: the old navigation driver could wait for End to change a viewport already at the bottom, based on a stale whole-pane comparison. Both observed baseline failures are at that preparation wait. A marker/erase handshake now acknowledges navigation preparation even when it is a no-op. Measured keys and 100 samples are unchanged; setup adds work rather than removing it. Paging watches transcript-body changes; search waits for the actual query status. Both executables are rerun with this same harness.

Shared-host load and concurrent Cargo/rustc counts are recorded per run. Absolute startup/resume or unchanged renderer differences under that load must not be attributed to these source changes. `paired-typing.sh`, when run through the five-run wrapper, alternates before/after closely as an additional control; its raw output is retained separately.

## Validation and reproduction

Targeted release checks pass: five event-loop tests, two search tests and three independent wrapping/search oracle tests. Existing snapshots are not updated. Search regression covers Unicode/combining characters, control sanitization, edits, query changes, durability, collapsed reports and removal from the loaded window.

The final uninterrupted gate, run **after the report/evidence commit**, is:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG CARGO_BUILD_JOBS=8 bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Its exact final head, exit code, totals and local log path are in the handback. No tracked edits follow that gate; cleanup is `cargo clean`, followed by a branch push. Gate output and cleanup output are retained under `/var/tmp/squad-r5-speed/` so recording their results does not change the tested head.

Build the CLI/fixture, composed benchmark and release helper sequentially, freeze baseline/after executables, generate a disposable seed with `real-room.py … seed` and `round-4-speed/seed-session.py`, then run `run-series.sh`. The report directory contains the scripts, raw runs, CPU windows, profiles and `summary.json`. No live provider, `.env`, snapshot acceptance or loosened gate is required.
'''
(root/'report.md').write_text(text)
