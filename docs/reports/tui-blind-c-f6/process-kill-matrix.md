# F6 fourth-read executable crash qualification

Base review: `d518cde12:docs/reports/v1.0.0-readthroughs/fix-check-f6-4.md` (read in full). Release `0dd4b95f5` merged. Earlier open defects were closed by inspection; this round adds executable process-death coverage.

## One-to-one boundary map

Parent test: `sessions::tests::lifecycle_sigkill_every_checkpoint_reopens_and_remains_manageable`; ignored subprocess entry: `lifecycle_crash_matrix_child`. Each baseline records numbered checkpoints, then a fresh fixture invokes the real operation and sends SIGKILL at each recorded checkpoint individually. Parent checks Unix signal 9, reopens discovery, renders real Navigation rows at 80x24 and 120x36, checks recommended return/Esc, unique source row, file contents with at most one copy, conversation rollback versus committed scrub, retained money and actionable recovery. It invokes recovery afterwards and requires the source recovery row to disappear. The complete numbered map is emitted in the test output.

| Review delete row | Matrix operation and checkpoint family |
|---|---|
| Before/during/after replacement allocation | Every mode: `navigation:before-allocation`, `allocation:directory-created`, `navigation:replacement-allocated` |
| Shutdown / selection / leases / migration / before receipt | keep/files: `delete:before-selection`, writer checkpoints, `receipt:created` |
| Receipt create / partial / full / sync / archive mkdir / SQL transaction | keep/files: `receipt:*`, then `sql:foreign_keys_disabled`, `sql:transaction_started`, every scrubbed table and `sql:tombstone_written` |
| SQL commit / receipt assignment / WAL checkpoint / close-sync | keep/files: `sql:committed`, `delete:sql-committed`, `delete:receipt-committed`, `delete:source-synced` |
| Archive link / sync / source unlink | keep/files: `archive:linked`, `archive:synced`, `archive:source-unlinked` |
| Source sync / sidecar removal / index deletion | keep/files: `delete:source-synced`, `sidecar:removed`, `delete:index-removed` |
| Recursive removal between entries / whole directory gone | files/finish: `cleanup:entry-removed` at each recursive file/directory removal, then `delete:directory-removed` or operation output |
| Keep-files completion scratch / publication / sync / output | keep: `document:.cleanup-complete:*`, `operation:output` |

| Review restore row | Matrix operation and checkpoint family |
|---|---|
| Precommit receipt unlink / parent sync | restore/new: `restore:receipt-unlinked`, operation output |
| Retired checkpoint / archive / unlink / sidecars | finish: retirement transaction, `restore:archive-linked`, `archive:source-unlinked`, sidecar checkpoints |
| Restore-new history scratch / replacement / allocation | retired-new: `document:.restore-history:*`, allocation checkpoints; fixture starts after a real first move |
| Destination allocation / incomplete name / origin / pointer publication | retired/retired-new: allocation, `document:.restore-origin:*`, `document:.restore-destination:*` |
| Former two-link marker / alias removal / sync | alias/alias-origin: proven two-link source pointer or destination origin, `publication:alias-removed`; existing `restore_marker_publication_kill_remains_actionable` separately kills the old publication state and invokes Restore, Restore-new and Finish |
| Destination lease / validation / absence check / each rename / sync | retired/retired-new: `restore:validated`, `restore:moved`, next validation checkpoint |
| Last move / final validation / completed-name commit | retired/retired-new: last `restore:moved`, `restore:validated`, `restore:final-name`; existing `restore_after_final_rename_reuses_the_completed_destination` also kills at the real post-name callback |
| Final close / completion private write / rename / directory sync / output | retired/retired-new: `restore:final-name`, `document:.cleanup-complete:*`, operation output |

Private writer checkpoints are created, partial, written, flushed, file_synced, published and directory_synced; no-replace publication also has linked. SQL probes include every scrubbed table, not just the commit boundary. The test feature is enabled only by development dependencies; production defaults do not expose signal probes. Recursive removal now exposes per-entry checkpoints while refusing to follow symlinks, rather than an opaque single recursive-removal call.

## Limits and remaining risks

These are process deaths, not power-loss qualification. No outside writer disregarding leases is modeled. Allocation tests exercise the persistent session allocator; asynchronous provider/room opening and shutdown have no new persistent deletion effect before receipt claim. Their actual new-room-first order and only-session/reader-held behavior remain covered by `delete_only_open_session_lands_in_new_room_and_archives_ledger`. No claim is made to persist unsent memory. An allocation before source-pointer publication may leave a distinct empty UUID, deliberately neither adopted nor erased. No conversation/document or monetary evidence is copied to it. Files already deliberately removed by with-files deletion cannot be restored. A completed destination subsequently used by a person is refused by validation rather than silently reused. Internal scratch files may remain; disclosure lost before output is not reconstructed as a historical notice.

## Validation

Initial expanded matrix: 372 signal-9 child deaths passed across eight operation modes in 296.92 seconds. A ninth mode additionally covers the former two-link destination-origin marker; it runs in the full CLI suite. Full TUI suite: 1,381 passed, 13 ignored, zero failures across 165 target/doc-test groups. Its first run stopped at the deliberately uncommitted stale TUI inventory; the successful full run used a local regenerated inventory, which will be restored before commit. Full store suite: 176 passed, one ignored. CLI/clippy final rerun pending. The CLI parent additionally checks the last durable trace line equals the selected named checkpoint, preventing an unrelated signal from satisfying a case. Onramp and tool-server coverage are the CLI `onramp`, `mcp` and `mcp_shutdown` integration targets, included in the full CLI suite. Store hook changes are separate integration support; no provider calls or real key/environment-file reads are used by the matrix.

### Integration-test registry repair

The first full CLI run stopped in `e2e_inventory`: the recovery commands had parser rows but lacked manually assigned process coverage. The strict frozen-manifest tests exposed this rather than accepting an invented passing mapping. No acceptance assertion was weakened and `test_runner.py` has no new standalone change. `scripts/e2e/suite.py::session_recovery` now drives real CLI precommit Restore and retired Restore-new/Finish, asserting files, conversation rows, tombstones and recovery-list removal. It passed against the compiled binary and loopback `mock_openrouter`. Its selected-case JSON is `/tmp/f6-r6-recovery-e2e.json`; the runner exits 1 for an intentionally partial registry selection, while that case is PASS. `scripts/e2e/coverage.json` manually binds the new action rows to this case and help/version rows to the existing discovery walk. These two hand-maintained test hooks are a separate integration commit; generated inventories remain uncommitted. The unmodified runner contract suite then passed 26/26.

The optional crash controller lives in `squad-store/src/test_crash.rs`, excluded from product-setting inventory as test code. It is compiled only with the development dependency's `crash-tests` feature. The first clippy run caught test-only panic/unwrap calls and a document-label unwrap; the controller now carries its explicit test lint scope, and document label extraction no longer unwraps. The final workspace check is rerun below.

Merge conflicts retained both release and lane changelog entries, the release runner real-path comment, and both prepared-resolution and retired-model checks in `crates/squad-core/src/room.rs`. This is merge reconciliation; no protected reducer, budget, paid-confirmation, Repeat-filter or interrupt implementation was edited separately.

## Resumed qualification and queued session rows

The interrupted run was resumed from the dirty checkout and unpushed release merge; no previous partial log was counted as a full pass. Full CLI rerun `/tmp/f6-r6-cli-resumed.log` passed 815 tests, three ignored, across 52 target/doc-test groups. Included: onramp 54/54; tool-server `mcp` 41/41 and `mcp_shutdown` 2/2. The nine-mode real SIGKILL matrix passed inside that full suite, including exact named-checkpoint trace matching. The two ignored subprocess entry points are executed explicitly by their parent tests. Earlier standalone eight-mode run printed 372 checkpoints; final nine-mode coverage adds the origin-alias sequence. There is no claim of filesystem power-loss qualification.

Never-guess session browser: `SessionPicker::keep_current` is selected by `App::open_sessions`. Enter on it closes the picker without switching; Down reaches the existing session rows and Up from the first row returns to Keep. The pinned Keep current room (recommended) label is independent of the cursor. `session_browser_enter_keeps_current_room_without_navigation` covers current/no-current ID; `session_browser_recommendation_stays_when_cursor_moves` covers stable recommendation. Rename/delete retain explicit decisions. G5 row 19 remains the full `delete_decision_full_80x24_snapshot`, with long name/path, Keep recommended, both deletion choices, ledger retention and Esc. Shared Menu is untouched.

Final clippy found helper placement after the test module and a collapsible test condition; both were fixed with no behavior change. Final TUI, focused CLI session-lifecycle and static checks pending below. Generated inventories are used locally for validation only and restored before commit, as required. The release merge is 2812b77ba, parent release 0dd4b95f5.

## Final validation

Final full TUI run (`/tmp/f6-r6-tui-complete.log`): 1,382 passed, 13 ignored, zero failures. The extra test is the executable default Keep action. The earlier final-attempt failures were resolved: long selected names now retain their session ID before the name detail and reserve the added Keep-row height; the UX switching test explicitly moves Down from Keep before asserting the switching refusal. Both affected targets passed separately (15 lifecycle, 13 UX findings), then the full suite passed. CLI lifecycle also passed 25/25 after the queued edit. Full CLI 815/0/3, onramp 54/54, tool-server 43/43 and full store 176/0/1 remain as above. Workspace all-target clippy with `-D warnings` and workspace fmt check passed on the final sources.

Generated `docs/e2e/*` and `scripts/e2e/cli-surface.json` are restored before commit; integrator regeneration remains required. No final-committed inventory refresh is claimed. No real provider call, key read or .env read was made. All tests used synthetic fixtures. The dedicated target directory is removed after verification and push. This is the final lane head for the next integration batch; no remaining source finding is claimed open. Limits stated above remain explicit.
