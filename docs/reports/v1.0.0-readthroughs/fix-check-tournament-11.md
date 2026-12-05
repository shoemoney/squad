# Squad Rust workspace review — tournament-11 delta (HEAD = 024ea97f6)

Earlier review read in full: `fix-check-tournament-10.md`.

## Status of earlier findings at HEAD

| Finding | Status | Evidence at HEAD |
|---|---|---|
| Carried forward 1–5, 7–10, 12–15, 17–22 | Unchanged (status as in tournament-10) | Only `crates/squad-tui/src/tournament_scrollback.rs` changed in this delta; no code in those areas was touched |
| Carried forward #6 — Memory/paging cost | Still partly closed | Current-round checkpoint bodies still accumulate in memory: `Checkpoint { text: String, … }` at `crates/squad-tui/src/tournament_scrollback.rs:400-408`, accumulated in `BTreeMap<String, Checkpoint>` at `:612`, only converted to views at `:651-696` |
| Carried forward #11 — Duplicates/progress | Unchanged — partly closed | `omit_repeated_settled_checkpoint` at `:700-741` |
| Carried forward #16 — Render cost | Unchanged — partly closed | `reflow` rebuilds all rows at `:202-256` |
| Carried forward #23 — Tests, scope, credit | Still partly closed | New no-temp test at `:955-1002`, damaged-log test at `:1004-1034`, checkpoint-truncation test at `:1037-1076`; execution/branch-lock/credit paths still unverified |
| 4A/B/C, fix-check 5/6, fix-check 7 | Unchanged from tournament-10 | No delta touch |
| T8 new #1 — Whole-log index memory blow-up | Fully closed | `PageIndex` holds only `Vec<RecordAnchor>` / `Vec<CheckpointView>` at `:261-267`; `two_hundred_thousand_records_retain_one_page_and_sparse_anchors` at `:955-1002` |
| T8 new #2 — `index_lines` panic on corrupt checkpoint | Fully closed | `index_lines` returns `io::Result` at `:798-854`; span/text mismatch returns `invalid_frame()`; `mismatched_checkpoint_spans_are_invalid` at `:1004-1020` |
| T8 new #3 — 3-part settled title omission | Fully closed | `omit_repeated_settled_checkpoint` handles both `Round N` and `Interrupted submission` labels at `:700-741`; `three_part_settled_title_omits_the_redundant_checkpoint` at `:1078-1109` |
| T8 new #4 — Format-5 disambiguation | Fully closed | `RecordLocation::title` prepends `[record #seq]` at `:382-392`; `visit_lines` preserves `sequence` at `:514-517`; `archived_checkpoint_frames_are_visible_in_commit_order` at `:1185-1218` |
| T9 new #1 — Temporary index files exhaust `/tmp` | Fully closed | `tempfile` remains in `[dev-dependencies]` at `crates/squad-tui/Cargo.toml:37`; product code has no temp-file usage; `:955-1002` runs with `TMPDIR`/`TMP`/`TEMP` pointing at a non-existent path |
| T9 new #2 — Checkpoint rounds read twice | Fully closed | Single forward pass: `index_log` updates `Checkpoint` in place at `:609-646` and `finish_round` emits views from accumulated state at `:651-696` |
| T9 new #3 — Internal index JSON-encoded | Fully closed | `PageIndex` reads source file directly via anchors at `:284-374` and `:424-485` |
| T10 new #1 — Paging re-reads large regular bodies (quadratic cost / OOM) | Still open — deferred to 1.0.x | `read_regular` seeks to anchor then calls `read_record` for every record from that anchor at `:336-373`; `read_record` reads the whole body into a `String` at `:550-607`; `visit_lines` only then skips to the requested segment at `:509-548` |
| T10 new #2 — `PageIndex` retains every historical checkpoint patch span | Still open — deferred to 1.0.x | `CheckpointView` stores `Vec<PatchSpan>` at `:410-417`; `finish_round` copies every surviving span into `PageIndex.checkpoints` at `:651-696`; `:264` |
| T10 new #3 — Truncation inside a checkpoint suffix returns `UnexpectedEof` instead of "Invalid session log record" | **Fully closed** | `invalid_log_text` now maps `UnexpectedEof` to `invalid_frame()` at `:872-881`; `CheckpointView::read` routes `read_exact` errors through it at `:470-472`; `LogPage::open` routes heading/body-span reads through it at `:112-114` and `:126-128`; regression test `paging_a_checkpoint_truncated_after_its_first_suffix_reports_invalid_record` at `:1037-1076` |

## New defects introduced by this delta

No new defects were introduced by the tournament-11 delta.

verified

