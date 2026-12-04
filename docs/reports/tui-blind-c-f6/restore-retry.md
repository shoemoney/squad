# F6 restore retry follow-up

The landing design stays a new empty session. An erased conversation never returns; the original spending ledger stays in its retired archive. Restore moves only the remaining ordinary files. Previous destinations are left unchanged, even if they have since been retired or removed. Their IDs are retained in `.restore-history` when the person explicitly chooses a new destination. Files already deleted from a previous destination cannot be recovered.

## Changes

- A new destination receives a private `.restore-origin` binding before the source publishes its destination ID. Under its room lease, every move and the final rename recheck the directory, database identity, live state, live index membership, origin binding, incomplete name, and absence of conversation/work/spending. An invalid destination stops recovery without moving the remaining files. Restore into a new session (recommended), Leave files, and Cancel are real choices; the shell command is `squad sessions recover ID --action restore-new`.
- Recovery discovery records each obstructed path as its own unavailable row with its cause. Other sessions and recovery rows remain usable, including when the obstructed row is newest. Guards prevent inspection or writable probes through those paths. The unavailable row offers Back to management and Esc without attempting recovery. A stale destination still offers Finish cleanup, so stopping Restore never removes the cleanup route.
- Every shell Restore route, interactive prompt, command help, recovery diagnostic, and outcome uses the sentence “Deleted conversation text cannot be recovered.” before its action choices.
- Restore excludes exact database/sidecar and internal marker names. Ordinary documents and directories beginning `squad.db` move normally. Its completion message lists the internal entries left behind.
- Delete and Manage both refresh session rows, preserving retired rows with cleanup pending.

## Functions and integration hooks

Recovery functions changed or added in `crates/squad-cli/src/sessions.rs`: `recovery_entries`, `recover_session_with`, `recover_session_inner`, `recover_session_new`, `restore_destination_error`, `read_restore_destination`, `validate_restore_destination`, `restore_needs_new`, `local_recovery_obstruction`, and `Navigation::{recover,recover_new}`. No store crate changes and no changes to the store owner's writer/version block.

Separate integration commit: guarded discovery/list hooks in `select`, `session_folders`, `rebuild`, `list_impl`, and `first_prompt`; warning text in `deletion_recovery_notice` and `cli_outcome_notice`; `SessionRecoveryAction::RestoreNew` and help in `args.rs`; recovery dispatch and human list text in `main.rs`, with CLI integration tests (including `offline_fixture.rs`) and regenerated CLI help/completions/reference. These hooks are needed to keep an unavailable row from blocking discovery or causing reads through aliases. No edits to App, Session::reduce, budget views, paid confirmations, Repeat filtering, or interrupt.

## Validation

Tests were written first. The red run failed three new real-file tests: stale destination retry reached a retired store, one obstructed row aborted discovery, and a `squad.db-*` document was omitted. The first corrected run passed all three; subsequent cases extend coverage.

New tests invoke real deletion/recovery and inspect artifacts, conversation rows, and retained ledger spending:

- `recovery_retry_refuses_retired_or_missing_destination_after_one_move`: fault after one move, then retirement/removal, removed binding, changed destination, direct tombstone, or pending deletion; retry refuses and explicit new destination succeeds. An additional failure after moving into the replacement destination is retried, and its final notice still names earlier destinations.
- `recovery_rechecks_destination_between_file_moves`: inject retirement between steps in one action; remaining file stays at source.
- `recovery_obstructed_row_does_not_hide_healthy_or_other_recovery`: inject failure after a move; add a database-directory, UUID-file, or symlink obstruction; make it newest; list and unrelated recovery still work.
- `recovery_moves_database_prefixed_user_files_and_lists_internal_skips`: inject failure after one move, retry, verify prefixed files and nested directory contents, erased conversation rows, and retained spending.
- `recovery_new_destination_choice_and_leave_work_at_both_sizes`: real Navigation and App keys drive new destination, Finish cleanup, Leave, and Esc at 80x24 and 120x36.
- `unavailable_path_actions_never_read_or_mutate_the_store_at_both_sizes`: rename/delete/open keys on an obstructed row show Back and Esc above even a very long reason, without invoking store/name operations.
- `manage_after_partial_delete_keeps_pending_recovery_visible_at_both_sizes`: immediate Manage retains the pending recovery row at both sizes.
- `restore_new_command_replaces_a_retired_partial_destination_without_moving_into_it`: real CLI refusal and explicit new-destination command, with previous and remaining files checked afterwards.
- The existing `delete_only_open_session_lands_in_new_room_and_archives_ledger` assertion now expects the pending cleanup row after a checkpoint error, alongside the new empty landing room. Its file, conversation, provider-call, and ledger assertions remain.
- `retired_cleanup_is_visible_in_normal_management_and_both_commands_work`: checks warning order in both lists and command help, then executes both actions.

Final source checks:

- CLI library: 152 passed; CLI help/reference: 8 passed; onboarding: 12 passed; CLI session lifecycle: 24 passed.
- TUI session lifecycle: 12 passed; completion snapshots: 2 passed; typeahead: 23 passed.
- Real open/last-session fixture: 1 passed (five file/session/partial-cleanup cases).
- PTY session rename/delete: 1 passed at both terminal sizes.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo fmt --all -- --check`: passed.

All Cargo jobs used the dedicated target folder and `nice -n 15`, with a CI-first guard and one owned build at a time. No real provider calls or real key/environment-file reads were made. The guard distinguishes active compiler children from Cargo processes already running tests.

 The broad CLI/TUI sweep recorded 2,148 raw passes and four failures: the old pending-row assertion, missing recovery command examples/help, and two completion snapshot tests from the earlier selection-marker change. The assertion and command help are corrected. Seven completion snapshot diffs contain only the expected selected `>` marker and row indentation; both snapshot tests pass after refresh. The optimized release-packaging target was stopped when it began nested release builds, and the performance benchmark executables were stopped after unit/integration targets completed. Release/performance qualification remains with integration. All four broad-run failures have passing final focused reruns. The three merger-owned CLI/TUI inventory freshness checks were excluded; their generated files remain unchanged and uncommitted.
