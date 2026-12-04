# F6: delete the open or only session

The Sessions confirmation now accepts the open row, with Keep (recommended)
selected, two explicit deletion choices, and Esc to keep. It explains that an
open session first moves to a new empty session. This destination avoids choosing
an unrelated conversation and guarantees somewhere to land even for the only row.

Navigation is `Existing(id)` or `New`. New receives the current loop's roster and
budget configuration. Opening must succeed before the old room is shut down;
shutdown must succeed before deletion. Failed creation returns to the original
picker and preserves the room and draft. Active work refuses deletion with Keep,
Esc, /stop and /sessions named. A failed deletion leaves the new destination open
and names the way back to Sessions. Successful deletion drops the old draft.

The existing store retirement and CLI archive path are reused unchanged. They
scrub conversation data and retain spending in the archived ledger. The compact
success notice identifies the deleted session and says whether files were kept
or deleted and that the spending ledger was kept. It fits the room's actual
80-column notice line including its existing details/exit suffix.

## Tests and evidence

Before production changes, `delete_open_session_has_safe_labelled_choices_and_escape_at_both_sizes`
failed on the original current-session refusal. A later actual-room render check
failed because the original success text clipped the ledger statement; shortening
the notice made it pass.

The session lifecycle suite covers 80x24 and 120x36 confirmation, safe Enter,
Esc, both single-row and multiple-row deletion, failed creation with the original
draft intact, and complete single-line success notices. Tests:

- `delete_open_session_has_safe_labelled_choices_and_escape_at_both_sizes`
- `failed_creation_returns_to_picker_and_keeps_original_draft`
- `deletion_notice_names_deleted_and_kept_items_on_one_line_at_both_sizes`
- `deletion_opens_destination_before_closing_and_retains_ledger`

The last test checks ordering and rollback with an actual SQLite conversation and
42-microdollar ledger, both file choices, failed allocation and existing siblings.
It asserts that a destination exists before removing the old row.

`delete_only_open_session_lands_in_new_room_and_archives_ledger` additionally uses
the real CLI navigation/index, core room, offline fixture and archived ledger.
It checks sole/open-with-siblings deletion, failed creation cleanup, unchanged
roster/budget, zero new spend and an empty new conversation. Its failed-creation
assertion first exposed that ordinary startup can persist model-resolution
errors; the prepared opening path now rejects mismatched bindings before writing
those events, so the existing empty-allocation rollback succeeds. No real provider or real credential
was used; all test configuration is synthetic and isolated.

## Integration hooks (separate commit)

Apply the implementation and hook commits together.

- `crates/squad-tui/src/app.rs`: change only the destination field's type.
- `crates/squad-tui/src/room_adapter.rs`: route through open-before-delete
  navigation, carry the notice, retain failed drafts and discard deleted drafts.
- `crates/squad-cli/src/sessions.rs`: implement `open_new` using existing selection,
  startup-allocation rollback and prepared core opening. No CLI adapter changes.
- `crates/squad-cli/tests/offline_fixture.rs`: exercise the real hook with a
  synthetic server.
- `crates/squad-cli/tests/pty.rs`: update the existing deletion journey's notice
  assertions and replace its obsolete current-session refusal assertion with
  safe confirmation, Esc, sole-session deletion and a new destination at both sizes.
- `crates/squad-tui/tests/ux_r5_findings.rs`: adapt the existing switch assertion
  to `Existing(id)`.
- `scripts/e2e/tui_inventory.py`: anchor ledger preservation to the notice
  function instead of obsolete copy; name the current-session confirmation.
- `scripts/e2e/tui_slice_d.py`: update success copy and replace obsolete open-row
  refusal with safe confirmation and Esc, preserving the rest of that journey.
  The full interactive slice is left to integration; syntax and inventory checks
  are verified here.

`crates/squad-core/src/room.rs` adds prepared session opening: it validates that
the resolved bindings match the current roster, persists those bindings in the
new empty store, and skips catalog requests and model checks. The offline test
asserts that the provider HTTP-request count does not increase. An invalid
prepared roster fails before store events are written, allowing startup rollback.
The existing shutdown/lease and store retirement operations remain unchanged.

The existing `session_picker_rename_delete_at_both_terminal_sizes` PTY journey
also passes at 80x24 and 120x36. It retains rename and both file-choice checks,
cancels open-session deletion with Esc, then deletes the only open session and
asserts a different saved destination exists. The obsolete refusal and success
copy assertions now check the new behavior. No inventory or source-lock
files are included.

## Validation

`cargo fmt --all --check` and
`cargo clippy --workspace --all-targets -- -D warnings` pass. The targeted
session-lifecycle suite (six tests) and real CLI deletion journey pass.

The initial full CLI run found a pre-existing installed-runner assertion that
compares `/var/...` with its canonical `/private/var/...` equivalent. The complete
rerun uses `TMPDIR=/private/tmp`; that test passes without source changes.
`TMPDIR=/private/tmp cargo test -p squad-cli` passes in full: 788 tests,
including release and PTY suites. Every core test binary passed in the combined
core/TUI run (1111 core tests); `cargo test -p squad-core --doc` also passes.
`TMPDIR=/private/tmp cargo test -p squad-tui` passes in full with locally
regenerated inventory (see below).

All Cargo work uses
`CARGO_TARGET_DIR=$HOME/squad-targets/tui-blind-c-f6`; this directory is removed
after verification. No existing service or other worker directory is touched.

The TUI inventory generator formerly searched for the removed success text and
failed before it could report staleness. Its source anchor now uses
`deletion_notice`; its self-test and both Python scripts' syntax checks pass.
The TUI suite was run with locally regenerated `features-tui.md` and
`tui-source-lock.json`. These generated files were restored before committing,
as requested. Integration must run `python3 scripts/e2e/tui_inventory.py --write`
after merging; the inventory freshness check is intentionally stale until then.
No regenerated inventory/source-lock files are committed.
