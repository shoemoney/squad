# F6 follow-up: truthful deletion outcomes

Merged origin/release-1.0.0 first, then origin/fix/v1.0.0-store-robustness.
No store-crate files were edited in this follow-up. The store contract consumed
here is `delete_committed` for durable retirement and `interrupted_deletion` for
ambiguous interrupted receipts. Receipt existence alone is not proof of deletion.
An archived ledger is inspected read-only for a committed tombstone; a preexisting
archive collision cannot override a still-live conversation's status. Unsafe
paths are not opened for classification. No additional store API is required.

## Outcomes and choices

- Kept: nothing deleted; Back is recommended and Sessions offers deliberate retry.
- Retired with cleanup incomplete: conversation deleted, file cleanup pending (or
  files kept when requested), ledger retained. Return to the room or manage other
  sessions; no retry of conversation deletion is advertised. The navigation
  result marks retirement true so the old draft/quotes are discarded.
- Complete: existing compact deleted/file/ledger notice.
- Uncertain interrupted/unreadable status: explicitly unknown; inspect/repair
  storage before retrying. No claim that nothing was deleted.

Both current-row navigation and other-row deletion use these outcomes. Shell
command errors use the same classifier. Shell confirmation now lists Keep
(recommended) and Delete; Enter keeps, explicit 2/delete confirms, --yes remains
explicit noninteractive consent.

Running, queued (including quota-blocked queues), paused contests and pending
plans prevent deletion. Back is selected in a labelled Back / Stop work or cancel
plan menu. Stop defers across an outstanding acknowledgement, cancels a pending
plan while restoring its draft, or dispatches the normal stop request. It never
automatically deletes afterward. Confirmation explains unsent input is deleted;
Sessions help no longer tells the person to switch rooms first.

## Validation

`unclassified_delete_error_never_claims_nothing_was_deleted` failed with the
legacy unverified-error assumption, then passed after changing the trait default
to Unknown. Only a backend with durable evidence may claim Kept or Retired.

- Real CLI Navigation tests: retained/removed actual saved files, real room leases,
  archive collision with live conversation retained, interrupted receipt reported
  unknown, and post-commit checkpoint failure reported retired with files intact.
- Real core/CLI navigation: another CLI process attempts --yes --with-files while
  a real RoomHandle holds the room; it reports Nothing deleted, preserves the
  actual file and leaves the room usable. Sole/open-with-siblings, both file choices, creation
  failure, no provider requests during creation, retained 42-microdollar ledger,
  and held-reader retirement through the navigation wrapper.
- Shell lifecycle suite: 22 tests, including actual command deletion, --yes,
  with-files, another process's room lease, safe Enter and sanitized confirmation.
- TUI lifecycle suite: 80x24 and 120x36, /sessions command entry, awaiting-ack,
  queued work and paused selection, safe Back/Esc and explicit Stop, plus original
  deletion/draft/notice tests. The ordering fake now actually removes its saved
  file for the with-files choice; real CLI tests independently remove directories.
- Existing PTY session deletion/rename journey at both sizes.
- Workspace clippy with all targets and -D warnings; cargo fmt check.

Cargo runs are serialized, use the dedicated F6 target, and wait for competing
builds. After the coordinator's updated rule, every Cargo invocation also waits
for an active actions-runner job to finish and runs at nice 15. No service was
stopped, real provider contacted, or credential file read. Target removed at end.
No generated inventory/source-lock changes are included; integration regenerates.

## Separate integration hooks

`crates/squad-cli/src/sessions.rs`: real outcome classification and tests.
`crates/squad-cli/src/main.rs`: labelled consent and truthful shell errors.
`crates/squad-cli/tests/offline_fixture.rs`: real file removal and partial outcome.
`crates/squad-cli/tests/session_lifecycle.rs`: updated labelled prompt assertion.
`crates/squad-tui/src/app.rs`: small stop/defer/cancel-plan hook.
`crates/squad-tui/src/widgets/help.rs`: exhaustive Busy-menu help arm.
`crates/squad-tui/src/help/content/room.rs`: correct current-session help.
