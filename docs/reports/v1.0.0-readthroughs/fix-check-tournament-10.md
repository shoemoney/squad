# Squad Rust workspace review — tournament-10 delta

Reviewed in full: `fix-check-tournament-9.md`; `git diff e8999f589 HEAD -- crates`; HEAD `crates/squad-tui/src/tournament_scrollback.rs`; HEAD `crates/squad-tui/Cargo.toml`.

## Status of earlier findings at HEAD

| Finding | Status at HEAD | Evidence at HEAD |
|---|---|---|
| Carried forward 1–5, 7–10, 12–15, 17–22 | Unchanged from tournament-9 (no delta touch) | Only `tournament_scrollback.rs` and `Cargo.toml` changed |
| Carried forward #6 — Memory/paging cost | Still **partly closed** | Current-round checkpoint bodies still accumulate in memory: `Checkpoint { text: String, … }` at `tournament_scrollback.rs:396-404`, accumulated in `BTreeMap<String, Checkpoint>` at `:606`, only converted to views at `:645-690` |
| Carried forward #11 — Duplicates/progress | Unchanged — partly closed | No delta touch |
| Carried forward #16 — Render cost | Unchanged — partly closed | No delta touch |
| Carried forward #23 — Tests, scope, credit | Still **partly closed** | New no-temp test `:946-993` and damaged-log test `:1013-1025`; execution, branch-lock, credit still unverified |
| 4A/B/C, fix-check 5/6, fix-check 7 | Unchanged from tournament-9 | No delta touch |
| T8 new #1 — Whole-log index memory blow-up | **Fully closed** | `PageIndex` now holds only `Vec<RecordAnchor>` / `Vec<CheckpointView>` (`:258-263`); no whole-log text array; `two_hundred_thousand_records_retain_one_page_and_sparse_anchors` verifies `:946-993` |
| T8 new #2 — `index_lines` panic on corrupt checkpoint | **Fully closed** | `index_lines` returns `io::Result` (`:792-848`); span/text mismatch returns `invalid_frame()`; `mismatched_checkpoint_spans_are_invalid` `:996-1011` |
| T8 new #3 — 3-part settled title omission | **Fully closed** | `omit_repeated_settled_checkpoint` handles both `Round N` and `Interrupted submission` labels (`:694-735`); `three_part_settled_title_omits_the_redundant_checkpoint` `:1027-1058` |
| T8 new #4 — Format-5 disambiguation | **Fully closed** | `RecordLocation::title` prepends `[record #seq]` (`:379-387`); `visit_lines` preserves `sequence` for checkpoints (`:510`); `archived_checkpoint_frames_are_visible_in_commit_order` `:1135-1167` |
| T9 new #1 — Temporary index files exhaust `/tmp` | **Fully closed** | `tempfile` moved to `[dev-dependencies]` (`Cargo.toml:37`); product code has no temp-file usage; `:946-993` runs with `TMPDIR` pointing at a non-existent path and passes |
| T9 new #2 — Checkpoint rounds read twice | **Fully closed** | Single forward pass: `index_log` updates `Checkpoint` in place (`:607-638`) and `finish_round` emits views from accumulated state (`:645-690`); no second scan |
| T9 new #3 — Internal index JSON-encoded | **Fully closed** | `IndexWriter` and `serde_json` serialization removed; `PageIndex` reads source file directly via anchors (`:281-369`, `:421-478`) |

## Focus checks

- **Sparse in-memory page anchors:** regular anchors are pushed once per 256 rows (`:625-630`); checkpoint body anchors are pushed once per 256 segments (`:662-664`).
- **Single forward pass that resolves checkpoints:** `index_log` loop processes patches and settles them in one pass (`:607-638`); no separate `resolve_checkpoints` re-scan.
- **Seek-to-anchor paging:** `read_regular` seeks to `anchor.frame` (`:350`); `CheckpointView::read` uses byte anchors to seek into source ranges (`:443-448`).
- **No temp files:** `Cargo.toml:37`; `PageIndex` contains only `Vec`s (`:258-263`); test `:946-993` verifies operation without a temp directory.
- **Corrupt records reported as "Invalid session log record":** `invalid_log_text` maps `InvalidData` to `invalid_frame()` (`:866-872`); invalid UTF-8/trailer/span mismatches are covered by tests `:996-1025`. *Caveat:* truncation inside a checkpoint suffix surfaces as `UnexpectedEof` from the new source-span read path rather than `Invalid session log record` (see new defect 3 below).

## New defects in this delta, most serious first

1. **High — Paging re-reads and fully allocates large regular record bodies, causing quadratic cost and OOM risk.**  
   `read_regular` seeks to a page anchor and calls `read_record` for every record from that anchor (`:350-355`). `read_record` reads the entire body of each tournament record into a `String` (`:570-576`), and `visit_lines` only then skips to the requested segment (`:503-541`).  
   - **Concrete failure:** A single log record with a 100 MB body spans many pages; every page turn re-reads and allocates the full 100 MB body just to discard the already-seen prefix, making PgUp/PgDn latency proportional to record size and risking OOM on memory-constrained hosts.  
   - **Proposed test:** Use the existing `stats_alloc` dev-dependency to wrap the allocator, create a log with one 10,000-line regular record, and open a page starting at row 256. Assert peak allocation is bounded by a small multiple of one page, not the full record body.

2. **High/Medium — `PageIndex` retains every historical checkpoint patch span, so memory grows with total patch count instead of staying sparse.**  
   `CheckpointView` stores a `Vec<PatchSpan>` per settled checkpoint (`:411`); `finish_round` copies every surviving span into the persistent `PageIndex.checkpoints` vector (`:669-678`, `:260`). Nothing trims this.  
   - **Concrete failure:** A long tournament with one patch per round across 100,000 rounds retains 100,000 `PatchSpan`s (plus anchors) indefinitely, contradicting the "sparse in-memory page anchors" goal and consuming memory that scales with total history rather than with the rendered page.  
   - **Proposed test:** Create a log with `N` checkpoint patches spread across many rounds, open it, and assert that `index.checkpoints.iter().map(|v| v.spans.len()).sum()` is bounded by a small constant times the number of rendered pages, not by `N`.

3. **Medium — Truncation inside a checkpoint suffix returns `UnexpectedEof` instead of "Invalid session log record".**  
   The new `CheckpointView::read` path reads patch bytes directly from the source file with `reader.read_exact(...)` (`:466`). A truncated source file produces `io::ErrorKind::UnexpectedEof`, which is not mapped to `invalid_frame()`.  
   - **Concrete failure:** A log is corrupted/truncated inside a checkpoint suffix after the index was built; opening a page that reconstructs that checkpoint surfaces a raw "failed to fill whole buffer" / `UnexpectedEof` error instead of the mandated "Invalid session log record".  
   - **Proposed test:** Build a valid checkpointed log, truncate the file after the first checkpoint suffix, and open a page that needs that suffix. Assert the error kind is `InvalidData` and the message is exactly "Invalid session log record".

verified

