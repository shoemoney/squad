# F6 third-read response

All three ranked open findings have implementations and regression tests. The normal and reader-held partial only-session routes have labelled Return (recommended), Manage and Esc at 80x24 and 120x36. No paid-confirmation functions, budget view, Session::reduce, interrupt, recovery screens, or CLI writer/version block were edited.

## Money

`crates/squad-store/src/accounting.rs::daily` reads the active room's local balance plus retained retired source and archived ledgers. Sources are scanned before archives; Unix device/inode identity prevents counting the archive-publication hard link twice. Other platforms use session-directory identity. Spent, reserved and unresolved amounts use checked arithmetic. Unknown archive data fails closed. Reconciliation and balance mutation use `daily_local`, so a new room never stores or rearchives its predecessors' money. Both state display and existing paid admission already call this accounting API; their source code is unchanged.

`deleted_spending_counts_in_replacement_total_and_limit` failed with zero instead of 42 before the fix. It now checks a positive reservation at the limit is refused without creating a reservation, local mutation does not import archived balances, and totals remain 43 before/after the temporary source/archive hard link is removed. The real-room fixture now seeds its actual domain day at the configured daily cap, requires that full retained spending in the replacement, and verifies that a positive reservation is refused without creating a reservation row. It covers both the archived and reader-held retired-source balance.

The cap input remains the configured/current-room cap interpreted by `effective_daily_max` (accounting.rs:1159). Conversation-scoped events/approvals are not copied to the replacement. This change retains monetary balances against that cap; it does not reuse an approval from another conversation.

## Restore kill windows

`writer_scratch_name`, `publication_alias`, `recovery_marker`, and `finish_marker_publication` in `crates/squad-cli/src/sessions.rs` recognize only a regular, exact-two-link marker with a same-device/inode sibling matching the writer's numeric PID/sequence scratch naming. Discovery accepts this proven interrupted publication. Recovery unlinks only that alias under the session lease and syncs its parent. Other hard links remain refused. New origin and destination publication use atomic replacement in the fresh/leased namespace, avoiding the first-publication link/unlink window entirely.

`validate_restore_destination` accepts the completed destination name only when no ordinary source entry remains, in addition to the existing identity, origin, live-state, index and empty-work checks. A final-rename checkpoint precedes source completion publication. Retrying that state acknowledges the same destination, without allocating another one. History IDs are not appended twice. Numeric writer scratch entries are reported as internal; an ordinary `.squad-write-notes.md` still moves normally.

`restore_marker_publication_kill_remains_actionable` and `restore_after_final_rename_reuses_the_completed_destination` failed before their fixes. Their strengthened versions spawn child test processes and kill them with SIGKILL (the parent checks signal 9). The former invokes actual Restore, Restore-new and Finish against the surviving two-link state. The latter kills real recovery after final rename and resumes with the same destination/file. Returning an error is not used as a substitute for those process deaths.

## One management row

`interrupted_session_is_displayed_once` failed before filtering. Human and JSON management now remove recovery IDs from ordinary rows, and emit their recovery group once. `list_management` retains global repair notices while suppressing per-row notices already represented by recovery entries. Quiet and JSON output policy remains intact.

The real-room fixture adds only-session plus reader-held partial cleanup. For every case it renders the actual outcome and real navigation at both sizes, verifies controls, takes Esc, checks empty conversation/provider-call invariants, and verifies the retained ledger and displayed money.

## Scope of informational kill-point notes

There is no disagreement with the three ranked findings. An extra empty allocation before a source pointer is published is a distinct UUID, not a copied conversation/document: allocation uses a fresh UUID (`sessions.rs:1045`), preserves the allocation (`sessions.rs:2280`), and ordinary documents only move later (`sessions.rs:2127`). We deliberately do not adopt or erase an unbound room that a person could already have opened. It remains separately manageable. Unsent in-memory input is not a committed conversation; no claim is made that arbitrary unsent text survives process death. External filesystem writers ignoring leases and power-loss qualification are also outside these process-kill tests.

## Validation and integration

Red runs reproduced all four defects (money, both restore windows, duplicate CLI row). Full squad-store tests passed; subsequent exact-source checks are listed below.

Final exact-source validation passed after waiting for that CI partition: store library 23/23; CLI session library 28 passed plus its ignored subprocess entry; CLI lifecycle 25/25; actual SIGKILL selection 3/3 (the subprocess entry is invoked by its parents); the real-room fixture including only-session partial cleanup and both viewports; workspace/all-target clippy with `-D warnings`; and workspace fmt check. No CI or other worker process has been stopped. No real provider calls or real key/environment-file reads were made. No shared inventory or source-lock artifacts are changed. Store accounting is a necessary separate integration hook for the new monetary rule; the store owner's lifecycle/version code is untouched.

## Whole-app screen audit addition

The session browser now labels `Esc: return without switching (recommended)` independently of the row cursor. This is keeping the current room when one exists, and the safest return when no current ID exists. `session_browser_recommendation_stays_when_cursor_moves` failed before the label was added; it covers current/no-current states and moves the cursor before taking Esc.

`delete_decision_full_80x24_snapshot` captures the full application viewport, with a long session name/path, Keep (recommended), both deletion choices, spending retention and Esc keeps. Its committed snapshot is `crates/squad-tui/tests/snapshots/session_lifecycle__session_delete_decision_full_80x24.snap`. All 14 TUI lifecycle tests pass. The shared Menu widget is untouched. Final CLI lifecycle, workspace/all-target clippy and fmt were rerun successfully after this addition.

Integration split: accounting change in the store is separate from the CLI lifecycle/management and session-picker hooks. No shared generated inventory/source-lock files are committed. No disagreements with any ranked open finding remain; the informational boundaries above are deliberately stated rather than claimed as crash guarantees for unsent memory or arbitrary external writers.

Functions touched this round: store accounting `daily`, `daily_local`, `update_daily`; CLI `managed_session`, `list_impl`, `list_management`, `read_restore_destination`, `validate_restore_destination`, `recover_session_inner`, and the new marker/scratch helpers named above; CLI `main::run` session-list filtering; TUI session-picker `render`. Tests and snapshots accompany those changes. The CLI owner's first-write/version-check region is untouched. Final configured-cap real-room test, workspace/all-target clippy (`-D warnings`) and fmt check passed after the last test strengthening.
