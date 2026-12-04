# F6 recovery actions and keyboard follow-up

Follow-up to c01baa749 and the independent fix-check-f6 / keys-and-colour reports.

## Implemented behavior

1. Interrupted deletions have real Restore and Finish actions in Sessions and in
   `squad sessions recover UUID --action restore|finish`. Restore calls the store
   recovery API and retains the original conversation, files and billing. Finish
   calls the store retirement API, archives billing durably, then removes files.
2. Sessions includes a separate recovery group. CLI `squad sessions` also shows
   that group (and a separate JSON recovery array); `recover-list` exposes usable,
   sanitized full UUIDs. Retired rows are discovered from physical directories
   and durable tombstones independently of the disposable live-session index.
   Their recovery menu has exactly Restore and Finish, with Restore recommended
   and Esc leaving the data alone.
3. Erased conversation text cannot be resurrected. For an already-retired row,
   Restore explicitly says it moves remaining files into a NEW EMPTY session.
   It preserves the retired billing ledger in the archive, never clears the
   tombstone, never imports retired spending into the new session, and never
   overwrites destination files. A durable destination marker makes partial
   moves resumable. Completed intentional file retention is marked separately.
4. Recovery of the currently open room opens a prepared new destination first,
   then closes the old room before acquiring its recovery lease. Failed opening
   keeps the room/draft. Restore retains the old draft for reopening; retirement
   discards it. Busy work still requires the explicit Back/Stop choice.
5. Every TUI deletion/recovery result opens an actual keyboard-operated outcome
   list: Return to room (recommended), Manage sessions/recovery, and Esc. This
   includes creation failure, Kept, Unknown, Retired and Complete, rather than
   leaving a destructive selection active or hiding choices in a notice.
   Shell outcomes instead name shell commands, Done (recommended), and exit.
   Identifier redaction is deliberately bypassed only for sanitized management
   selectors, so recovery does not tell a person to use an unusable reference.
6. Completion and starter rows now have a literal `>` selection marker, including
   no-colour rendering. Four typeahead snapshots were refreshed.
7. Session rename is recognized as text entry: `?` inserts text, while F1 still
   opens help. No Repeat filter or paid-confirmation policy was changed.

## Real-action verification

- `sessions::tests::recovery_actions_change_real_rows_and_files_and_resume_between_steps`:
  precommit/retired × Restore/Finish; injected failure after durable retirement
  before file deletion, and after the first restored file move. Tests assert the
  actual intermediate files, erased/retained SQL rows, archived 42-microdollar
  ledger, successful retry, and completed recovery visibility.
- `recovery_finishes_a_crash_after_ledger_link_before_source_unlink`: real linked
  ledger/source recovery, no replacement of unrelated archives.
- `recovery_menu_dispatches_real_restore_and_finish_at_both_sizes`: actual App
  key dispatch through the real CLI navigation and store, at 80x24 and 120x36.
- CLI lifecycle suite: 23 passing tests. The former wording-only recovery test
  now invokes both commands for empty, short, prefix and complete receipts and
  checks files, SQL rows and billing afterwards. A second test checks retired
  visibility in normal/JSON management and executes both commands.
- `current_room_recovery_releases_its_lease_only_after_new_destination_opens`:
  real core rooms, both recovery actions, new destination before lease release,
  retained/restored rows, correct retirement flag and zero additional HTTP calls.
- TUI lifecycle: 10 passing tests, including literal `?`, working F1 and safe
  recommended outcome lists at both sizes. Typeahead: 23 passing tests including
  explicit no-colour text markers, with four updated snapshots.
- Existing rename/deletion PTY journey at both sizes, updated to operate the
  outcome menu. Workspace clippy all targets with -D warnings and fmt check pass.

CI was given priority: Cargo waited for the active runner job to finish, then
ran one build at a time at nice 15, using the dedicated F6 target. No running
service was stopped. All provider fixtures were local/synthetic; no real keys
or credential files were used. The target is removed at the end.

## Integration hooks and limits

Store crate, Session::reduce, budget views, paid-confirmation functions and Repeat
filter are untouched. Existing store recovery and durable document APIs are used.
CLI args/main/sessions and tests, the App rename predicate, room-adapter recovery
transition, completion renderer, exhaustive help arms and slice-D outcome-menu
compatibility changes are isolated in a separate integration commit. The Python
slice was syntax-checked; the full interactive slice is left to integration.
No generated inventory/source-lock files are included; regenerate those after
merging the new CLI commands and UI states.
