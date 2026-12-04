# Squad 1.0 speed versus beta

The person-visible regression is opening a large session catalog. The local fix shares one read-only SQLite connection across each session summary: **57 → 9 opens for eight sessions**, with all field fallbacks retained. Twenty interleaved original-trunk/fixed pairs improved the 200-session catalog from **1,495.491 [1,405.438–1,783.763] ms to 631.382 [580.248–787.305] ms**, a **57.8% reduction**. It is still **21.9% slower than beta** in a separate paired comparison (533.954 → 650.982 ms); the remaining retirement scans need a broader change. Room readiness is 81–86% faster than beta. Scrolling, typing, streaming CPU/FPS, peak memory and executable size show no >10% regression.

Measured sources: beta `6cfa5104e16fdc398dfa0933a2a0c598848d369a` (`v0.9.0-beta.1`), release trunk **`0dd4b95f5daa056b899ea27b00b6c35d39b1383c`**, and fixed source `74ae6c56a6fce4b715beca3787121562515f71b5`. Beta used a second detached worktree. Both application builds used `cargo build --locked --release -j 8`, identical flags, no optional application features, and Homebrew **Rust 1.100.1**, aarch64-apple-darwin / LLVM 23.1.7. The repository toolchain file says 1.99.1, but the actual compiler used by both builds is recorded in [host.json](host.json). Host: **wick.shoemoney.ai**, Mac15,14, 28 CPUs, 96 GiB RAM, macOS 27.2.1. [Binary identities](baseline/binaries.json), [fixed identities](after-fix/binaries.json), [run windows and shared-host load](run-windows.json).

Values below are **median [p10–p90]**. The comparison is against the exact original release trunk; the catalog fix is reported separately above. Every non-CLI measurement has 20 A/B pairs, in strict beta/trunk order. CLI rows use a 100-pair confirmation; all raw runs remain available. Memory and binary values use MiB, not decimal MB. First-draw rows use the corrected completed-draw startup probe.

| Measure | Beta | Trunk | Change | Verdict | Cause |
|---|---:|---:|---:|---|---|
| Fresh process, empty room: first drawn frame (ms) | 78.787 [58.482–110.696] | 73.545 [60.039–99.032] | -6.7% | Within 10% | — |
| Fresh process, empty room: room ready (ms) | 938.079 [918.649–981.966] | 173.354 [161.437–202.118] | -81.5% | Faster | — |
| squad --version wall time (ms) | 10.596 [10.052–11.481] | 10.752 [10.046–13.665] | +1.5% | Within 10% | — |
| squad --help wall time (ms) | 10.789 [9.879–12.658] | 10.887 [9.900–11.655] | +0.9% | Within 10% | — |
| Saved 1,000 lines: first drawn frame (ms) | 59.672 [47.609–75.832] | 62.338 [54.950–121.236] | +4.5% | Within 10% | — |
| Saved 1,000 lines: room ready (ms) | 881.629 [855.199–903.458] | 126.571 [110.502–180.193] | -85.6% | Faster | — |
| Saved 1,000 lines: scrolling redraw (ms) | 1.518 [1.511–1.526] | 1.514 [1.511–1.532] | -0.3% | Within 10% | — |
| Saved 1,000 lines: input key (ms) | 2.993 [2.943–3.068] | 3.003 [2.953–3.218] | +0.3% | Within 10% | — |
| Saved 10,000 lines: first drawn frame (ms) | 58.842 [50.300–80.341] | 67.373 [54.190–108.366] | +14.5% | Defer; +8.531 ms, overlapping spread | select/metadata → validate_identity (6adb949ba), session_folders → delete_committed (06caf0650); see attribution limits |
| Saved 10,000 lines: room ready (ms) | 928.231 [908.535–976.545] | 172.545 [159.055–216.789] | -81.4% | Faster | — |
| Saved 10,000 lines: scrolling redraw (ms) | 1.520 [1.511–1.523] | 1.520 [1.510–1.530] | +0.0% | Within 10% | — |
| Saved 10,000 lines: input key (ms) | 2.995 [2.957–3.103] | 3.008 [2.943–3.216] | +0.4% | Within 10% | — |
| Empty room: input key (ms) | 3.029 [2.948–3.914] | 3.014 [2.957–4.085] | -0.5% | Within 10% | — |
| Stream: completed frames/s | 3.921 [3.921–5.882] | 3.921 [3.921–5.888] | +0.0% | Within 10% | — |
| Stream: CPU (% of one core) | 0.814 [0.694–1.230] | 0.787 [0.669–1.185] | -3.4% | Within 10% | — |
| Store::open, new empty store (ms) | 60.213 [57.334–72.989] | 62.760 [57.409–67.626] | +4.2% | Within 10% | — |
| Store::open, saved 10,000-line store (ms) | 1.460 [1.399–1.561] | 1.488 [1.407–1.743] | +1.9% | Within 10% | — |
| Session catalog, empty (ms) | 11.909 [11.369–13.482] | 12.049 [10.892–13.041] | +1.2% | Within 10% | — |
| Session catalog, 200 sessions (ms) | 626.223 [584.109–1704.046] | 1847.337 [1589.160–3022.431] | +195.0% | Partial fix; −57.8% in paired control | list_impl: repeated summary opens, plus session_folders retirement scans (06caf0650) |
| First beta-store upgrade, v26 to v27 (ms) | — | 2.018 [1.882–2.173] | — | Upgrade only; excluded | schema::migrate; lifecycle schema v27 (06caf0650) |
| Peak RSS, 1,000-line room (MiB) | 41.438 [40.984–42.094] | 42.078 [41.422–42.984] | +1.5% | Within 10% | — |
| Peak RSS, 10,000-line room (MiB) | 57.156 [56.375–58.125] | 57.539 [56.359–58.578] | +0.7% | Within 10% | — |
| Peak RSS, new room with stream (MiB) | 36.812 [36.125–38.875] | 37.344 [36.656–38.703] | +1.4% | Within 10% | — |
| squad executable size (MiB) | 93.514 [93.514–93.514] | 95.556 [95.556–95.556] | +2.2% | Within 10% | — |

**Method and retained evidence.** [measurements.jsonl](measurements.jsonl) is the combined raw numbers file, with an explicit phase on each row. Per-phase raw values, summaries, egress journals and hashes are in [baseline](baseline/summary.json), [startup](startup/summary.json), [CLI confirmation](cli-confirmation/summary.json), [original-trunk/fixed control](fix-control/summary.json), and [beta/fixed comparison](after-fix/summary.json). In `fix-control` only, the driver's `beta` label means the original trunk control; its hash is asserted equal to the baseline trunk. [canonical-summary.json](canonical-summary.json) identifies the samples used in the table. Full minima/maxima and all individual key/scroll samples are retained.

The existing `scripts/perf-event-loop.py` now accepts `--beta-pair`; its paired driver retains the direct-PTY/pyte method. Production binaries run in a private 120×36 terminal with dark truecolor presentation and effects off. Every child uses a private HOME/config/data directory, explicit `--env-file /dev/null`, and `--no-ping`. Fresh means a fresh process and data directory; OS filesystem/dyld caches are uncontrolled. The setup-only cursor-hide command is excluded: first frame requires visible terminal contents and the subsequent Ratatui cursor command. Startup was repeated for 20 complete pairs after this audit; the initial baseline startup observations are superseded, not erased. Room readiness additionally requires the input surface, chat shortcut when applicable, and visible saved transcript. Measurements end at emulator observation, not optical scanout.

Saved fixtures contain exactly 1,000 or 10,000 source lines, mixing headings, prose, fenced Rust and Markdown tables. They are real CLI-created sessions with canonical `message.final` and matching history projection replaced together; integrity checks pass. This is one long assistant message, not 10,000 separate messages. Each run measures 20 individual character inserts after input warm-up, and 20 PageUp redraws; table rows summarize the per-run median. Saved-store opening contains 12 durable events plus the 10,000-line body. The many-session case opens the catalog through `sessions --json` with 200 separate native-format stores and valid unique persisted identities, checking every result count. Store::open timing starts inside the process, excludes fixture copying/seeding, and includes migrations and writer initialization. The small `speed_open` executable isolates the same production API used by the existing store timing test.

Streams use the repository's `mock_openrouter` fixture and a loopback relay that splits its existing content into character deltas paced at 20/s. A 0.5-second window starts after visible `SOURCE_` content; the attempt must still be active at the end. The full durable reply must then equal `SOURCE_fixture/member0`. FPS counts completed Ratatui cursor commands; low observed cadence reflects this short paced workload and transport coalescing, not a maximum render rate. CPU uses `proc_pidinfo(PROC_PIDTASKINFO)` and Mach timebase conversion; [counter calibration](counter-calibration.json) agrees with process CPU time within 0.01 s. Memory is the kernel's process high-water `wait4.ru_maxrss`, covering startup and all actions in that room case. It is not an allocator or leak measurement.

The application connection interposer permits only the owned loopback relay port, fails closed, and records destinations without payloads or credentials. The relay itself connects only to the fixture's numeric loopback address. All retained connection records are allowed loopback connections. No provider service was contacted, no real credential or environment file was read, and no existing service or other owner's process was stopped. Owned fixture, PTY and sample processes were closed.

**Attribution and decisions.** The catalog profile catches `sessions::select → session_folders → session_lifecycle::delete_committed` repeatedly opening schemas, plus the summary helper opens. Commit **`06caf0650`** added the retirement filtering and the name/mode/cost helpers. The original row performs up to seven read-only opens; the fix performs one. The regression check failed red at 57 opens, then passed at 9; [red.log](red.log), [green.log](green.log) (16 session tests), [regression-green.log](regression-green.log). The exact paired performance effect is retained in `fix-control`, independent of the changing host load. The remaining >10% catalog gap is the two retirement-aware folder scans in `select`, before cleanup and after migration. Proposed follow-up: reuse a validated scan under the index lease when neither cleanup nor migration changes it, with deletion/migration concurrency checks. Expected gain: roughly **100–200 ms at 200 sessions**, an estimate based on the residual paired gap and sampled scan work. This changes cross-session validation/lifetime rules and is intentionally deferred.

The 10,000-line first frame is **8.531 ms / 14.5% slower**, with overlapping p10–p90 ranges. The paired startup profile identifies added pre-render selection work: `sessions::metadata → validate_identity`, plus retirement scans. **`6adb949ba`** added `validate_identity` and its extra calls before writable selection/metadata; **`e9b6029c7`** added managed-path checks; retirement filtering came from `06caf0650`. These functions are real contributors, but the exact share of the observed 8.531 ms attributable to each commit versus shared-host variance was not isolated by bisection. Proposed follow-up: share validated handles/snapshots under the session lease, or draw the existing loading surface before selection. Target gain is **5–9 ms**, an estimate, while preserving all identity, alias, retirement and startup-input guarantees. This is a wider startup/lifetime change and was not made. Room readiness for the same saved room improves **928.231 → 172.545 ms**. No protected app.rs, guided.rs, input_events.rs, price-review or help code was edited.

The initial whole-workload `--version` comparison was +11.7% (10.907 → 12.181 ms), with broad overlap (beta p10–p90 9.863–35.315; trunk 9.956–24.134 ms). A dedicated 100-pair confirmation measured **10.596 → 10.752 ms (+1.5%)**; after-fix pairs measured −0.4%. The short startup samples show loader initialization and `Cli::exit_argument_error`, not a reproducible application hotspot. No introducing commit or speed fix is claimed for that unconfirmed fluctuation. CLI/help code was left to its owner. [Profiles](profiles/summary.json) are diagnostic only: their optional constructor barrier deliberately pauses owned children before main to attach `sample`; none of those times, RSS values or pause stacks enter the table.

**Repeat commands.** From this branch, with the recorded Rust 1.100.1 toolchain selected:

```sh
rtk proxy bash docs/reports/v1.0.0-speed-vs-beta/repeat.sh /tmp/squad-speed-repeat-new
rtk proxy python3 docs/reports/v1.0.0-speed-vs-beta/verify.py
```

[repeat.sh](repeat.sh) contains the exact pinned worktree, sequential release-build, fixture, guard and 20-pair commands. It uses only new `$HOME/squad-build-internal/speed-repeat-*` target directories, refuses preexisting targets, and removes its builds/worktrees on exit. Python dependencies are pinned to pyte 0.8.2 / wcwidth 0.9.6. The timing command used here was:

```sh
rtk proxy "$HOME/squad-build-internal/speed-python/bin/python" scripts/perf-event-loop.py --beta-pair \
  --beta "$HOME/squad-build-internal/speed-beta/release/squad" \
  --trunk "$HOME/squad-build-internal/speed-trunk/release/squad" \
  --guard "$HOME/squad-build-internal/speed-python/egress.dylib" \
  --out NEW_OUTPUT_DIRECTORY --runs 20
```

For the startup repeat add `--cases startup`; CLI confirmation uses `--cases cli --runs 100`. Original/fixed control uses `--cases catalog`, with `--beta` pointing at the retained original trunk executable. Beta/fixed uses `--cases cli,catalog` after rebuilding fixed source. Profiling adds `--profile --runs 1 --cases cli,startup,catalog` and uses a guard freshly compiled from the retained source, which supports the profiling barrier. All phase binaries are identified by SHA-256. Original source builds and the fixed build used:

```sh
rtk proxy env CARGO_TARGET_DIR="$HOME/squad-build-internal/speed-trunk" cargo build \
  --locked --release -j 8 -p squad-cli -p squad-store --bin squad \
  --example mock_openrouter --example speed_open
rtk proxy env CARGO_TARGET_DIR="$HOME/squad-build-internal/speed-trunk" cargo test \
  --locked --release -j 8 -p squad-cli --lib sessions::tests
rtk proxy env CARGO_TARGET_DIR="$HOME/squad-build-internal/speed-trunk" cargo test \
  --locked --release -j 8 -p squad-cli --lib listing_bounds_database_opens_per_session -- --nocapture
```

The beta command is identical with target `speed-beta` and cwd at the detached tag worktree. The probe source was copied into that worktree before building; application source remained the tag. No production performance features or altered optimization flags were used. **Build-rule deviation:** the first two `-j 8` builds were mistakenly launched together; the owned beta build was interrupted and subsequent builds serialized. This briefly exceeded an aggregate eight-job budget. No reported timing overlapped an owned Cargo build, and no other owner's process was interrupted.

**Not measured or proven.** Filesystem-cache-cold startup (no disruptive cache purge), physical keyboard/display latency, first keystroke while startup owns input, effects-on or multi-stream saturation, maximum throughput, real-provider/network latency, MCP request latency, other terminal sizes/themes, many-message transcript distributions, long-term memory growth and the full CI suite. Source-level startup contributors are identified, but a unique commit-to-millisecond causal attribution for the small first-frame difference remains unverified. The remaining catalog scan proposal and its estimated gain are not implemented. The beta-store upgrade is a fresh copied v26 database on every trunk sample and is explicitly excluded from regression decisions.

**Cleanup and checks.** All owned `speed-beta`, `speed-trunk` and `speed-python` directories were removed, along with the detached tag worktree. [cleanup.json](cleanup.json) records absence and no remaining owned app/fixture/profiler processes. Raw numbers and diagnostic profiles remain in this report directory. The session tests, red/green open-count guard, Python syntax, shell syntax, diff whitespace and retained-evidence verification passed. The evidence verifier checks A/B ordering, sample counts, summaries, hashes, schema versions, loopback-only connection records, CPU calibration and recorded cleanup.
