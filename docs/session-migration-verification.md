# Session migration review verification

All fixtures are temporary and use either SQLite alone or the loopback fake
OpenRouter server. No live generation is needed.

Migration checkpoints the legacy WAL under `main.lock`, fsyncs the source, and
retires the legacy database and remaining sidecars to `squad.db.pre-sessions`.
A durable `session-migration` marker allocates one destination before retirement;
pending migrations retry that destination, while completed migrations never
import the legacy path again. The copy must pass `PRAGMA integrity_check`, then
fsync its database, its session directory, the sessions directory and the root,
before marking completion and publishing any index row.

Each store has `session_meta` with created/opened times. Recovery scans these
stores, preserving interactive recency and reading first prompts from their event
logs. A damaged index is quarantined; doctor reports recovery, or reports the
selection error and continues its independent checks. Missing indexed databases
are errors. One-shot selections do not change recency.

Explicit resume IDs require `-r=<id>` or `--resume=<id>`; a bare resume flag never
consumes the next command or positional message.

## Regression tests

- `migration_validates_and_syncs_before_publication`: records completed validation,
  sync calls and publication; asserts the file/directory order before indexing.
- `invalid_copy_is_rejected`: rejects invalid SQLite output.
- `missing_migration_source_is_never_created_empty`: a pending marker with a
  missing source fails without manufacturing an empty legacy archive.
- `interrupted_rename_reuses_migration_id`: finishes an already-retired legacy DB
  using the preallocated destination ID.
- `legacy_room_migrates_every_event_including_committed_wal`: preserves committed
  events and variables, retires the old binary path and creates only one session.
- `deleted_and_corrupt_index_preserve_migration_and_order`: both recovery cases
  retain post-migration accepted events, metadata and recency, create no duplicate
  sessions, and ignore a subsequently recreated old-binary database path.
- `one_shot_never_creates_a_session_and_can_select_specific_id` and the recovery
  test cover one-shot selection and unchanged recency.
- `missing_session_folder_is_not_recreated`.
- `binary_send_without_sessions_creates_nothing`: asserts `SESSION_NOT_FOUND`
  and an empty temporary data directory through the actual executable.
- `doctor_reports_corrupt_index_and_root_permissions`.
- `resume_never_consumes_commands_or_messages`.

## Mutation evidence

Each mutation was applied independently, its targeted Cargo test was run, and the
source was restored. All five returned exit 101 with a failed test assertion:

| Mutation | Failing test |
| --- | --- |
| Omit copied database fsync | `migration_validates_and_syncs_before_publication` |
| Omit copy integrity validation | `migration_validates_and_syncs_before_publication` |
| Omit rebuilding from stores | `deleted_and_corrupt_index_preserve_migration_and_order` |
| Ignore migration completion marker | `deleted_and_corrupt_index_preserve_migration_and_order` |
| Copy legacy DB instead of renaming it | `legacy_room_migrates_every_event_including_committed_wal` |

The missing-fsync mutation failed the expected sync-path sequence assertion;
missing validation failed because no validation event preceded the syncs.
Disabling recovery returned `SESSION_NOT_FOUND`, ignoring completion selected the
old migrated ID instead of the newest ID, and retaining the old path failed the
assertion that `<root>/squad.db` was gone. The repaired session integration suite
passed all 14 tests after restoring these mutations.

## Workspace gate

Run on dev3 with `CARGO_TARGET_DIR=$HOME/.cache/squad-verify-target`,
`CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=1`:

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

Final gate: exit 0. Formatting passed; all-target workspace Clippy passed with
warnings denied. Cargo test summaries totaled **1,771 passed, zero failed, four
ignored**. The WAL connection lifecycle test prints its successful subprocess
summary as well as the parent summary: excluding that one duplicate gives
**1,770 unique passing tests**. All 14 session integration tests passed.
