# Managing saved sessions

`/sessions` (or Ctrl+P → Sessions) opens the picker. Each row includes its name,
last-opened date, mode and known cost. Names default to the first question. Long
names are clipped in rows; the selection detail shows the full name.

Press **r** to rename. The field starts with the current name. Left/Right,
Home/End, Backspace/Delete and Ctrl+U edit it; Enter saves and Esc cancels.
Names must contain 1–256 characters after trimming, without control characters.

Press **d** or Delete to open confirmation. **Keep** is selected initially.
The other choices delete conversation data while keeping files, or also remove
files inside that session directory. The dialog shows the directory. Exports
saved elsewhere remain at their chosen paths; Squad does not maintain a registry
of arbitrary export destinations. An open session cannot be deleted: switch to
another session or close the other process first. An empty picker offers Enter
to start work in the current room.

```sh
squad sessions                       # existing list command
squad sessions list --json           # explicit list alias
squad sessions rename <id-or-prefix> "Project notes"
squad sessions delete <id-or-prefix> # terminal confirmation; Enter keeps it
squad sessions delete <id-or-prefix> --yes --json
squad sessions delete <id-or-prefix> --yes --with-files
```

Prefixes need at least eight characters and must be unique. Scripts must pass
`--yes` to delete. JSON deletion also requires `--yes` and never prompts. Exit codes follow the command reference: 0 success or cancelled
confirmation, 2 invalid usage/name or missing noninteractive confirmation,
4 unknown/ambiguous session, 5 storage unavailable or session in use.

Names are presentation metadata, separate from immutable conversation events.
Deletion removes conversation rows in one SQLite transaction, retaining
`spend_daily` and a tombstone. Daily budgets remain per session, as elsewhere in
Squad; deletion does not refund that ledger. The retired database is kept under
`<data-dir>/deleted-sessions/<uuid>/ledger.db`. UUIDs are never deliberately
recycled. The runtime rechecks retirement after taking the room lease, so a
stale selection cannot recreate a deleted room. If an export reader prevents a
checkpoint, cleanup reports where the intact ledger and saved files remain;
the tombstone still keeps the retired conversation out of discovery. The
disposable index rebuild ignores tombstones and retained files.
Resume/export/MCP selection therefore cannot rediscover a deleted session.

## Existing journey expectation requiring correction

The unchanged `missing_session_lifecycle_case(delete)` on
`origin/test/v1.0.0-e2e-mcp-data` invokes `sessions delete <id>` with piped stdin.
It expects success without confirmation. That contradicts the requested
noninteractive refusal. Proposed change: append `--yes` only to the delete
invocation, and retain every deletion/data assertion. The rename invocation and
TUI-001/TUI-002 assertions need no changes. Original journey assertion bodies
remain unchanged. The obsolete TUI expected-failure classifications were retired
so those assertions now run as ordinary passing journeys.

## Proposed README lines (README owned by another worker)

```markdown
Use `/sessions` to switch, rename (`r`), or delete (`d`) saved sessions. Deletion asks first and keeps saved files by default.
From the shell: `squad sessions list`, `squad sessions rename <id> "Project notes"`, or `squad sessions delete <id> --yes`. Add `--with-files` to remove files inside the session directory; external exports and daily spend are retained.
```


## Inventory rows to add

`docs/e2e/FEATURES.md` and `docs/e2e/features-mcp-data.md` are not on the
merged release snapshot. Their owners can copy these rows. The referenced tests
are checked into this branch and run real CLI processes or real PTYs. Existing
global `--json`, `--quiet`, `--env-file`, and `--data-dir` rows remain defined at
the root parser; the command tests verify their inheritance.

For `docs/e2e/FEATURES.md`:

| ID | Feature | Defined at | Owner | End-to-end proof |
| --- | --- | --- | --- | --- |
| `cli.command.squad.sessions.list` | squad sessions list | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.list.help` | squad sessions list --help | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::session_command_help_and_versions_are_offline_without_allocating_data` |
| `cli.arg.squad.sessions.list.version` | squad sessions list --version | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::session_command_help_and_versions_are_offline_without_allocating_data` |
| `cli.command.squad.sessions.rename` | squad sessions rename | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.rename.help` | squad sessions rename --help | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::session_command_help_and_versions_are_offline_without_allocating_data` |
| `cli.arg.squad.sessions.rename.version` | squad sessions rename --version | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::session_command_help_and_versions_are_offline_without_allocating_data` |
| `cli.command.squad.sessions.delete` | squad sessions delete | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.delete.help` | squad sessions delete --help | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::session_command_help_and_versions_are_offline_without_allocating_data` |
| `cli.arg.squad.sessions.delete.version` | squad sessions delete --version | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::session_command_help_and_versions_are_offline_without_allocating_data` |
| `cli.arg.squad.sessions.rename.id` | squad sessions rename &lt;id&gt;: UUID or unique prefix | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.rename.name` | squad sessions rename &lt;name&gt;: 1–256 character display name | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.delete.id` | squad sessions delete &lt;id&gt;: UUID or unique prefix | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.delete.yes` | squad sessions delete --yes: explicit scripted confirmation | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.arg.squad.sessions.delete.with_files` | squad sessions delete --with-files: remove session-owned files only | `crates/squad-cli/src/args.rs (SessionCommand)` | cli | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `cli.session-management.errors` | Empty, short, ambiguous and unknown IDs; live-session refusal | `crates/squad-cli/src/sessions.rs` | cli | `crates/squad-cli/tests/session_lifecycle.rs::unknown_ambiguous_short_prefix_and_busy_room_are_refused` |
| `cli.sessions.delete.json-no-prompt` | Inherited --json refuses deletion without --yes even on a terminal | `crates/squad-cli/src/main.rs` | cli | `crates/squad-cli/tests/session_lifecycle.rs::json_delete_never_prompts_on_a_terminal` |

For `docs/e2e/features-mcp-data.md` (retain the existing rename/delete rows and
apply the documented `--yes` contract correction to E2E-DATA-004):

| ID | Source | Behavior | End-to-end proof |
| --- | --- | --- | --- |
| `data-session-rename-history` | `crates/squad-store/src/session_lifecycle.rs` | Rename preserves identity and immutable event payloads | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `data-session-delete-file-policy` | `crates/squad-cli/src/sessions.rs` | Default keeps results; --with-files removes session-owned results while external exports remain | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `data-session-delete-no-refund` | `crates/squad-store/src/session_lifecycle.rs` | Delete retains daily spend in the retired ledger | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `data-session-delete-confirmation-refusal` | `crates/squad-cli/src/main.rs` | Unconfirmed scripts are refused with a --yes hint | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `data-session-deleted-selection` | `crates/squad-cli/src/sessions.rs` | Explicit resume, export and MCP startup reject deleted IDs | `crates/squad-cli/tests/session_lifecycle.rs::headless_rename_delete_keep_files_and_spend_without_touching_other_sessions` |
| `data-session-writer-metadata` | `crates/squad-cli/src/sessions.rs` | Invalid writer metadata refuses mutators without losing the session | `crates/squad-cli/tests/session_lifecycle.rs::mutators_preserve_session_data_when_writer_metadata_is_invalid` |

The TUI inventory is already present on trunk. It now includes individual rows
for r, d, Delete, rename Enter/Esc/Ctrl+U, Left/Right/Home/End, Backspace/Delete,
Unicode paste and printable input, F1, and delete Enter/Esc/Up/Down/Left/Right/Tab.
Every row points to
`pty:session_picker_rename_delete_at_both_terminal_sizes`, including both file
retention and explicit file removal. The preselected empty-state Enter action
and visible Ctrl+C exit remain covered by `dead_end.rs` and the picker journey.


## Verification command

On the shared reek host, the final gate uses six build jobs and two Rust test
harness threads. No assertion, timeout multiplier, or existing deadline is
relaxed. The exact exit status and commit are reported with the final result.

```sh
env CARGO_TARGET_DIR="$HOME/squad-targets/sessions" CARGO_BUILD_JOBS=6 RUST_TEST_THREADS=2 \
  env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c \
  'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```
