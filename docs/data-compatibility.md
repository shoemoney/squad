# 📚 Data compatibility across Squad versions

The published **0.8.0 and 0.9.0-beta.1 both use SQLite schema 26**. Opening an
0.8.0 session with the beta does not perform a forward-only schema upgrade.
The published 0.8.0 binary can still open and write that session; it does not
refuse merely because the beta touched it. Schema compatibility does not mean
older code understands every newer mode or event. Copy your data before trying
another version, or use `--data-dir /path/to/separate-folder` for separate data.

Updated builds record the highest application version opening a data directory
for writing in `writer-version.json`. An older updated build shows one advisory
line naming that version, explaining that newer sessions may not display fully,
and giving the separate-data-folder option. The notice does not block read
access. Listing/exporting data does not update the marker. Writes from an older
updated build preserve the highest version; a newer writer advances it. This
metadata is independent of schema migrations and is not a strict downgrade ban.

This cannot retrofit behavior into already-published 0.8.0 or 0.9.0-beta.1
executables: they neither write nor inspect this new marker. Unmarked legacy
directories have an unknown application writer version until an updated build
opens them for writing. A corrupt/unreadable marker produces an advisory on
read paths rather than preventing access to otherwise readable data.

The older schema-23-to-26 migration from 0.7.0 to 0.8.0 is a separate change.
Do not generalize that migration's incompatibility to the 0.8.0/beta pair.

## 🗃️ Session layout and migration

SQLite schema compatibility and discovery of session directories are separate.
Current builds keep each room under `<data-dir>/sessions/<UUID>/` and discover it
through `sessions.db`. An older executable expecting `<data-dir>/squad.db` does
not discover that layout just because it understands the SQLite schema.

| Path relative to data directory | Meaning |
| --- | --- |
| `sessions.db` | Rebuildable session index |
| `sessions.lock` | Serializes index and session metadata operations |
| `sessions/<UUID>/squad.db` | Session conversation, events, accounting and model bindings |
| `sessions/<UUID>/main.lock` | Excludes another process opening the same room |
| `squad.db.pre-sessions` | Retained legacy database after session-layout migration |
| `session-migration` | Interrupted migration recovery marker |
| `writer-version.json` | JSON object with a semantic-version string in `version` |
| `writer-version.lock` | Serializes writer-version updates |

Legacy migration checks and syncs the copied database before publishing it as a
session. It retains the legacy source as `squad.db.pre-sessions`. Use `squad sessions`
and `squad -r <ID>` after migration. Back up the complete data directory, including
SQLite sidecars when present; copying only the rebuildable index is insufficient.

## ♻️ Rename and deletion in 1.0

This section describes `origin/feat/v1.0.0-session-rename-delete`, read without
merging. That branch migrates session stores to SQLite schema **27**, adding session lifecycle metadata. Schema-26 executables cannot open a schema-27 store. Rename changes the display name and preserves history. Deletion removes
the session from discovery and retains its database as
`deleted-sessions/<UUID>/ledger.db` for spend history. The retained database is
private storage, not a promise to erase all conversation bytes. Deleting a session
is not a daily-budget reset.

| Delete choice | Session files | External exports | Spend history |
| --- | --- | --- | --- |
| Default / conversation only | Kept under `sessions/<UUID>/` | Kept | Retained in retired ledger |
| `--with-files` / conversation and session files | Session directory removed | Kept | Retained in retired ledger |

The CLI requires `--yes` for JSON or nonterminal deletion. In the picker, **Keep**
is the default. An open room cannot be deleted; switch away or close its process.
Tombstones prevent index rebuilding or stale selections from recreating a deleted
session. See [commands and picker controls](cli.md#session-management-10).

```mermaid
flowchart TD
    A[Legacy root database] --> B[Validated session migration]
    B --> C[Session UUID directory and index]
    B --> D[Retained pre-sessions backup]
    C --> E[Rename display metadata]
    E --> C
    C --> F[Delete and tombstone]
    F --> G[Retired ledger retains spend]
    F --> H{Remove session files?}
    H -->|No| I[Keep session files]
    H -->|Yes| J[Remove session directory]
    F --> K[External exports remain]
```
