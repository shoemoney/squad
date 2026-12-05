I’ll start by reading the prior review and the crate delta.

# Squad Rust workspace review — tournament-9 delta

Read the prior review in full (`fix-check-tournament-8.md`) and every changed line of `git diff 1c0b7caec HEAD -- crates` (only `crates/squad-tui/src/tournament_scrollback.rs` and `crates/squad-tui/Cargo.toml` changed). Also read the resulting HEAD revision of `tournament_scrollback.rs`.

## Status of earlier findings at HEAD

The delta only touches `crates/squad-tui/src/tournament_scrollback.rs` and `crates/squad-tui/Cargo.toml`. Findings that do not involve those files are unchanged from the tournament-8 review and are summarized as such below.

| Group | Finding | Status at HEAD | Evidence at HEAD |
|---|---|---|---|
| Carried forward 1–5, 7–10, 12–15, 17–22 | All non-memory/non-scope findings | Unchanged from prior review | No delta touch; prior verdicts stand. |
| Carried forward #6 | Memory and paging cost | **Partly closed** | The whole-log in-memory `Vec<IndexedLine>` is gone: `PageIndex` stores segments and sparse anchors in unnamed temp files (`tournament_scrollback.rs:238–242`), and `index_log` streams one JSON line per logical row to disk (`tournament_scrollback.rs:421–488`). However, `resolve_checkpoints` still accumulates full reconstructed checkpoint bodies for every attempt in the current round in `BTreeMap<String, Checkpoint>` (`tournament_scrollback.rs:493–532`), so memory is still proportional to total checkpoint text in one round. |
| Carried forward #11 | Duplicates and progress | Unchanged — partly closed | No delta touch; format-6 prefix repetition remains fixed, champion-card repetition unchanged. |
| Carried forward #16 | Render cost | Unchanged — partly closed | No delta touch; mixed live batches and resize still reconstruct unchanged paths. |
| Carried forward #23 | Tests, scope, and credit | **Partly closed** | New fixtures cover the disk-bound index (`tournament_scrollback.rs:774–803`), corrupt checkpoint handling (`:806–821`), 3-part settled titles (`:824–854`), and format-5 disambiguation (`:930–963`). Execution, whole-branch locks, and credit remain unverified. |
| 4A/B/C, fix-check 5/6, fix-check 7 | Earlier detailed findings | Unchanged from prior review | No delta touch except where covered below. |
| Tournament-8 new #1 | Whole-log index memory blow-up on first open | **Fully closed** | `PageIndex` keeps only two `File` handles and a count (`tournament_scrollback.rs:238–242`); `index_log` writes index rows to `tempfile::tempfile()` via `IndexWriter` (`:273–306`, `:421–488`); `fifty_thousand_records_retain_one_page_and_sparse_disk_anchors` verifies 50,000 records still render only `TOURNAMENT_SCROLLBACK_LINES` rows (`:774–803`). |
| Tournament-8 new #2 | `index_lines` panic on corrupt checkpoint | **Fully closed** | `index_lines` now returns `io::Result<()>` (`tournament_scrollback.rs:634–684`); it rejects span/text mismatches before iteration (`:640–645`) and replaces `.expect("indexed text has a source range")` with `spans.peek().ok_or_else(invalid_frame)?` (`:658`); `mismatched_checkpoint_spans_are_invalid` verifies (`:806–821`). |
| Tournament-8 new #3 | `omit_repeated_settled_checkpoint` silently fails for 3-part titles | **Fully closed** | The function now extracts attribution by right-splitting on ` · attempt ` and ` · ` and accepts both `Round N` and `Interrupted submission` labels (`tournament_scrollback.rs:536–549`); `three_part_settled_title_omits_the_redundant_checkpoint` verifies the submission appears exactly once (`:824–854`). |
| Tournament-8 new #4 | Format-5 fragments indistinguishable when headings collide | **Fully closed** | `RecordLocation` carries the event `sequence` (`tournament_scrollback.rs:308–312`); `RecordLocation::title` prepends `[record #seq]` for `Submission in progress` headings (`:314–324`); `index_log` sets `sequence: record.is_checkpoint().then_some(record.seq)` (`:461–464`); `archived_checkpoint_frames_are_visible_in_commit_order` verifies disambiguated titles (`:930–963`). |

## New defects in this delta, most serious first

1. **High — Temporary index files can exhaust `/tmp` disk space for large logs.** `index_log` now writes one JSON line per logical log row to an unnamed temp file (`tournament_scrollback.rs:421–488`, `:273–306`). The archive's memory use is bounded, but its disk use is linear in total log size and is placed wherever `tempfile::tempfile()` creates files (typically `/tmp` or `TMPDIR`). A long tournament on a machine with a small tmpfs can fail to open the archive even though the log itself lives on a larger disk.
   - **Concrete failure:** A 200,000-line session log produces a segments file of several hundred megabytes; `LogPage::open` returns `io::ErrorKind::StorageFull` / "No space left on device" and the user cannot page back.
   - **Proposed test:** Run `LogPage::open` under a `TMPDIR` constrained to e.g. 50 MB, create a log whose segments file would exceed that, and assert either graceful failure with a clear error or, preferably, that peak temp-file size is bounded by one page of segments plus a small margin.

2. **Medium — Checkpoint rounds are read twice, doubling archive-open latency.** `resolve_checkpoints` scans ahead from the first patch to the round boundary to reconstruct final checkpoint bodies (`tournament_scrollback.rs:493–532`), then seeks back and `index_log` re-reads every record in that round to emit it (`tournament_scrollback.rs:421–488`). Records inside a checkpoint round are therefore parsed twice.
   - **Concrete failure:** A round containing 1,000 checkpoint patches takes roughly twice as long to open as the previous single-pass implementation, making PgUp feel sluggish after a writer-heavy round.
   - **Proposed test:** Instrument `read_record` calls in a fixture with a round containing N checkpoint patches and a settled record; assert the call count is ≤ N + non-checkpoint records (plus a small constant), not 2N.

3. **Medium — Internal index is JSON-encoded, which is slower and larger than a binary format and blurs error attribution.** `IndexWriter::push` serializes every `IndexedLine` with `serde_json::to_vec` (`tournament_scrollback.rs:281–290`) and `PageIndex::read` deserializes with `serde_json::from_slice` (`:264–267`). A deserialization failure is mapped to `invalid_frame()`, so a bug in the index writer or a disk error is reported as "Invalid session log record," which names the wrong cause.
   - **Concrete failure:** A disk read error or writer bug corrupts a segments-file JSON line; the user sees "Invalid session log record" even though the source log is intact.
   - **Proposed test:** Corrupt one byte in the segments temp file after `index_log` finishes and assert that `PageIndex::read` returns an error whose message distinguishes internal-index corruption from log-frame corruption, or switch to a compact binary representation and measure open time on a 10,000-record log to confirm it is within a factor of two of the old in-memory approach.

verified

