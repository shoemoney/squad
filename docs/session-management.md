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
squad sessions rename-member <id-or-prefix> judge claude   # reserved nick only
squad sessions delete <id-or-prefix> # terminal confirmation; Enter keeps it
squad sessions delete <id-or-prefix> --yes --json
squad sessions delete <id-or-prefix> --yes --with-files
squad sessions recover <id-or-prefix> --action keep|abort  # interrupted deletion
```

Prefixes need at least eight characters and must be unique. A prefix shorter
than eight characters exits 4, the same as an unknown or ambiguous session.
Scripts must pass `--yes` to delete. JSON deletion also requires `--yes` and
never prompts. Exit codes follow the command reference: 0 success or cancelled
confirmation, 2 invalid usage/name or missing noninteractive confirmation,
4 unknown, ambiguous or too-short session prefix, 5 storage unavailable or session in use.

`squad sessions rename-member` only renames reserved `judge` or `peers` selectors
(or their current replacements) to a new unused nickname. Other old names return
`INVALID_COMMAND`.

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
