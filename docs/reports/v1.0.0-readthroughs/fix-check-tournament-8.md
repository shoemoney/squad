# Squad Rust workspace review — tournament-8 delta

Read the prior review in full and every changed line of `git diff b5170ba07 HEAD -- crates` (only `crates/squad-tui/src/tournament_scrollback.rs` changed). Also read the resulting HEAD revision of that file and the settled-record title format in `crates/squad-core/src/export/tournament.rs:331–336`.

## Status of earlier findings at HEAD

### Carried forward from reviews 4A, 4B, 4C

| # | Finding | Status | Evidence at HEAD |
|---|---------|--------|------------------|
| 1 | Interrupted and unsettled submission text | Unchanged — fully closed | No delta touch; prior evidence stands. |
| 2 | Paging after switching | Unchanged — fully closed | No delta touch. |
| 3 | Interrupted deletion | Unchanged — fully closed | No delta touch. |
| 4 | Sanitization | Unchanged — partly closed | No delta touch; format 5 still lacks replay data. |
| 5 | Durability and reopen | Unchanged — partly closed | No delta touch. |
| 6 | Memory and paging cost | Still partly closed | `index_log` no longer re-segments cumulative prefixes per frame, but it still accumulates full checkpoint bodies across a round (`tournament_scrollback.rs:237–244`) and materializes an in-memory index of the whole log (`tournament_scrollback.rs:246–335,80–88`). |
| 7 | Live timing | Unchanged — partly closed | No delta touch. |
| 8 | Export surfaces | Unchanged — partly closed | No delta touch. |
| 9 | Ballot chronology and omissions | Unchanged — partly closed | No delta touch. |
| 10 | Ordering | Unchanged — partly closed | No delta touch; global cutoff and separate archive remain. |
| 11 | Duplicates and progress | Still partly closed | Format-6 growing prefixes are no longer repeated (`tournament_scrollback.rs:283–293,381–400`), but champion-card repetition is unchanged. |
| 12 | Full accepted submissions | Unchanged — fully closed | Archive now pages complete reconstructed bodies; no regression. |
| 13 | Critique attribution and fields | Unchanged — fully closed | No delta touch. |
| 14 | Hostile terminal content and author context | Unchanged — fully closed | No delta touch. |
| 15 | Narrow wrapping | Unchanged — fully closed | No delta touch. |
| 16 | Render cost | Still partly closed | Archive replay CPU cost is reduced (`tournament_scrollback.rs:457–496`), but mixed live batches and resize still reconstruct unchanged paths. |
| 17 | Blindness and calls | Unchanged — fully closed | No delta touch. |
| 18 | Ordered export fixture | Unchanged — partly closed | No delta touch. |
| 19 | Screen-only material | Unchanged — partly closed | No delta touch. |
| 20 | Default field, preview, and price | Unchanged — fully closed | No delta touch. |
| 21 | Reserved names and repeated rename | Unchanged — fully closed | No delta touch. |
| 22 | Log path visibility | Unchanged — fully closed | No delta touch. |
| 23 | Tests, scope, and credit | Still partly closed | New fixtures cover checkpoint indexing and format-5 fragments (`tournament_scrollback.rs:661–926`), but execution, whole-branch locks, and credit remain unverified. |

### Regressions inherited from review 3

All unchanged and fully closed; no delta touch.

### Findings first reported in 4A, 4B, 4C

A1–A7, B1–B5, C1–C4 are unchanged; verdicts stand as in the prior review. No delta touch.

### Defects first reported in fix check 5

| # | Finding | Status | Evidence at HEAD |
|---|---------|--------|------------------|
| 1 | Esc discards entrant editor changes | Unchanged — fully closed | No delta touch. |
| 2 | Peer prose attributed to honorary judge | Unchanged — fully closed | No delta touch. |
| 3 | Archive skips format 5 checkpoints | Unchanged — fully closed | Format-5 frames are now emitted as individual fragment records (`tournament_scrollback.rs:295–317,440–449`) and the fixture verifies it (`tournament_scrollback.rs:661–687`). |
| 4 | Sanitized suffix edits cannot be reconstructed | Unchanged — fully closed | Format-6 checkpoint replay remains keyed and incremental (`tournament_scrollback.rs:283–293,402–425`). |

### Defects first reported in fix check 6

| # | Finding | Status | Evidence at HEAD |
|---|---------|--------|------------------|
| 1 | Format 6 archive hides checkpoint replacements | Fully closed | `Checkpoint::replace` rebuilds the body incrementally and `finish_round` emits it once (`tournament_scrollback.rs:237–244,381–425`); interleaved append/replace/delete fixture passes (`tournament_scrollback.rs:689–734`). |
| 2 | Discard prompt drops paste | Unchanged — fully closed | No delta touch. |
| 3 | Scoreboard drops legacy honorary critiques | Unchanged — fully closed | No delta touch. |
| 4 | Narrow archive title hides author | Unchanged — fully closed | No delta touch. |

### New defects first reported in fix check 7

| # | Finding | Status | Evidence at HEAD |
|---|---------|--------|------------------|
| 1 | Archive replay walks quadratic amounts of text | Fully closed | `index_log` makes one pass, updates each `Checkpoint` with O(1) truncate/append, and segments each final body once (`tournament_scrollback.rs:246–335,402–425`); the new regression test bounds `segments_visited` (`tournament_scrollback.rs:736–926`). |
| 2 | Format 5 fragments presented as reconstructed bodies | Fully closed | `legacy_fragment` extracts each fenced fragment and emits it as a standalone record (`tournament_scrollback.rs:295–317,440–449`); no cumulative body is synthesized (`tournament_scrollback.rs:661–687`). |

## New defects in this delta, most serious first

1. **High — First archive open now materializes the entire log in memory instead of capping at one page.** `index_log` builds an `IndexedLine` for every line up to `through` (`tournament_scrollback.rs:246–335`), and `LogPage::open` keeps that whole vector via `Arc` (`tournament_scrollback.rs:80–88`). The previous implementation retained at most `TOURNAMENT_SCROLLBACK_LINES` rows in a ring buffer; the new one allocates an index proportional to total log size on the first open of any `through` value. A long tournament can OOM or stall the first time the user pages back, even though only the last 256 rows are rendered.
   - **Concrete failure:** A 50,000-line session log causes `LogPage::open` to allocate ~50,000 `IndexedLine` structs plus span vectors before rendering; on a memory-constrained terminal the process is killed.
   - **Proposed test:** Write a 50,000-record non-checkpoint log. Open `LogPage` at the end and assert `index.len()` (or an instrumented peak-memory counter) does not exceed `TOURNAMENT_SCROLLBACK_LINES` plus a small margin, or that open time is bounded by the old ring-buffer implementation.

2. **Medium — `index_lines` panics on a corrupt checkpoint instead of returning an invalid-frame error.** The function uses `spans.peek().expect("indexed text has a source range")` (`tournament_scrollback.rs:470–471`). If `Checkpoint.text` and `Checkpoint.spans` ever diverge, opening the archive aborts the process rather than surfacing the existing `Invalid session log record` error path.
   - **Concrete failure:** A truncated format-6 log leaves `Checkpoint.text` one byte longer than the sum of its spans; pressing PgUp to view that round crashes the TUI.
   - **Proposed test:** Construct a `Checkpoint { text: "abc".into(), spans: vec![0..2], ..Default::default() }` and call `index_lines(&checkpoint.text, &checkpoint.spans, &"".into())`. Assert it returns an error (after making `index_lines` fallible) and does not panic.

3. **Medium — `omit_repeated_settled_checkpoint` silently fails for 3-part settled titles.** The attribution extractor assumes a 4-part title (`Round N · replay R · author · attempt A`) by using `splitn(3, " · ").nth(2)` and filtering for `" · attempt "` (`tournament_scrollback.rs:344–349`). If a legacy or future writer emits a 3-part title (`Round N · author · attempt A`), `nth(2)` yields just `"attempt A"`, the filter returns `None`, and the checkpoint is not removed. The checkpoint body is then flushed at the next answering boundary in addition to the settled record, duplicating the submission in the archive.
   - **Concrete failure:** A legacy format-6 log with settled title `"Round 1 · alpha · attempt 1"` shows both the final checkpoint body and the settled entry body for the same attempt.
   - **Proposed test:** Write a log with a format-6 checkpoint sequence for `alpha/attempt 1` followed by a settled record titled `"Round 1 · alpha · attempt 1"` (no replay field). Open the archive and assert the submission text appears exactly once.

4. **Low — Format 5 fragments that share a heading are indistinguishable in the archive.** Because legacy format 5 lacks a work ID, the code emits each fragment under the original heading (`tournament_scrollback.rs:295–317,440–443`). Two distinct work items with the same author/attempt heading appear as consecutive records with identical titles, so the reader cannot tell which fragment belongs to which item.
   - **Concrete failure:** A format-5 log has fragments for two distinct work IDs both labeled `"Submission in progress · alpha · attempt 1"`; the archive shows four records with the same heading and no sequence or ID disambiguation.
   - **Proposed test:** Extend `archived_checkpoint_frames_are_visible_in_commit_order` with fragments from two synthetic work IDs sharing the same heading and assert each fragment carries a stable sequence marker or distinct title (will fail, documenting the limitation).

verified

