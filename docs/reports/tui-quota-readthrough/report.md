Branch: `fix/v1.0.0-tui-blind-c-r2`. Changes: `16065234a`, `ad8cedae6`, `870096016`, `ccf1f553f`, `52336f2e2`.

All new readthrough tests are in `crates/squad-tui/tests/quota_readthrough.rs`,
with independent 80x24 and 120x36 cases. Before the fixes, ten cases failed;
the two C4 cases already passed after integrating C1.

- C1: integrated `7c16464e7` with merge `16065234a`. Queued quota work survives Wait/Quit. Existing `quota_paused_native_contest_quits_without_cancelling_queued_resume` and the new C4 tests verify retained queued work; real running work and paid approval still cancel first.
- C2: confirmed in the shared nonquota quit path; C1 already cleared help in its quota path. `App::request_quit` now closes help before showing discard choices, and covered confirmation input belongs to help. `c2_hidden_discard_never_accepts_y_at_both_sizes_*` passes, as does the unchanged `keyboard_contract_table_for_overlay_and_text_owners` assertion. Changes: `app.rs`, `widgets/help.rs`; commits `ad8cedae6`, `870096016`.
- C3: confirmed. Quotes and refusals scroll; approval requires every wrapped line to have appeared without a covering overlay at the current terminal size. Resizing invalidates exposure; undersized terminals disable approval. The long-quote and resize `c3_*` tests pass. Changes: `free_quota.rs`, quota help/bindings, and existing fixtures now render before approving; commit `ad8cedae6`.
- C4: already fixed by C1's `quota_quote_pending` distinction in `free_quota::running` and `App::interrupt`. Accepted and rejected quote-only acknowledgements schedule no Stop. `c4_quote_only_exit_acknowledgements_never_schedule_stop_at_both_sizes_*` tests drafts, idle and retained native work. No second implementation.
- C5: confirmed. Labelled `b` returns to the room and dismisses the notice while retaining the historical quota barrier. Finished contests cannot request paid continuation. `c5_terminal_quota_has_back_to_room_result_and_sessions_at_both_sizes_*` verifies room/search/Sessions navigation and no request. Changes: `free_quota.rs`, app/help routing and quota help/bindings; commit `ad8cedae6`. Commit `ccf1f553f` extends `every_binding_drives_real_dispatch` to exercise Back and display the quote before approval.
- C6: confirmed. Help example availability is synchronized on event handling and expiry, including already-browsed help. `c6_existing_browsed_help_loses_insert_action_when_quota_arrives_at_both_sizes_*` passes. Changes: `app.rs`, `widgets/help.rs`; commit `ad8cedae6`.

Generated files were refreshed locally using `python3 scripts/e2e/tui_inventory.py --write`
and `python3 docs/help/audit.py --accept-contracts`, reviewed, and restored for the
integrator to regenerate once. The TUI inventory becomes 820 rows (774 mapped,
46 gaps), versus 785 rows (768 mapped, 17 gaps); new quota entries include Back and
six reading hints. The help audit adds the four existing prior-round surfaces
DebateMembers, ReplyKey, SessionDelete and SessionRename: 778 sites and 720
contracts. Source hashes and locations move. No snapshots changed.

Validation passed: `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets -- -D warnings`, and
`cargo test -p squad-tui` (including the generated-inventory gates after the local
regeneration above). Existing ignored performance/PTY-child cases were retained;
no assertion or deadline was weakened. No credentials or real providers used.
The task build folder was removed after validation.

Successor alignment: fetched `wip/batch-next`, which had advanced beyond the
named `acfaa65ab`, and merged that pinned commit as `52336f2e2`. Its quota Help
closure and `quota_quote_pending` predicates were already present through
`7c16464e7`; no TUI source or quota tests changed in this merge. The sole conflict
was equivalent inventory suffix normalization; the successor's `split` version
was retained. `InventoryDecisions` passes. Formatting, workspace clippy and the
full TUI suite were repeated successfully on the merged tree, with the same local
inventory regeneration and cleanup. Native read-only quote exit and actual
approval-then-Stop tests remain intact; no generic interrupt predicate returned.

verified
