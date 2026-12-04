# Patched plan

Revised plan:
# Local-First Task Tracker — v1 (Findings Addressed)

## 1. Product Overview
**Name:** `task` (single binary, ~430 LoC Go / ~300 LoC Python)  
**Scope:** One user, one device, zero network  
**Storage:** One JSON file `~/.local/share/task/tasks.json` — array of task objects  
**No event log, GC, or compaction.** Write whole file on every mutation (atomic rename with fallback). At <10k tasks this is <10 ms.

## 2. Data Model
```json
[
  {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "title": "Buy oat milk",
    "tags": ["errands"],
    "due": "2025-01-16",
    "created": "2025-01-15T10:30:00Z",
    "updated": "2025-01-15T11:00:00Z",
    "completed": "2025-01-16T08:00:00Z"
  }
]
```
`completed` null = active. **`id` must be valid UUID v4 and unique.**

## 3. CLI (v1)
| Command | Purpose |
|---------|---------|
| `task add "title" [--tag t1,t2] [--due YYYY-MM-DD]` | Create |
| `task list [--all] [--tag t] [--overdue] [--due-today]` | List (default: active only) |
| `task done <id>` | Mark complete |
| `task undone <id>` | Reopen |
| `task edit <id> [--title "x"] [--tag +t,-t] [--due YYYY-MM-DD\|clear]` | Mutate |
| `task search "text"` | Substring match title + tags |
| `task export > backup.json` | Copy file to stdout |
| `task import < backup.json [--dry-run] [--yes]` | Validate, show diff, confirm, replace (with pre-import backup) |

**UX:** `task` = `task list`. IDs accept 8-char prefix **with ambiguity detection**. `--json` on read commands.

## 4. Acceptance Tests (Runnable)
```bash
# 1. Basic CRUD
task add "Write spec" --tag work --due 2025-01-20
task list | grep -q "Write spec"
task done $(task list --json | jq -r '.[0].id')
task list | grep -q "Write spec" && exit 1 || true
task list --all | grep -q "Write spec"

# 2. Edit atomic
id=$(task add "Old" --tag a --json | jq -r .id)
task edit $id --title "New" --tag +b,-a
task list --json | jq -e ".[] | select(.id==\"$id\") | .title==\"New\" and .tags==[\"b\"]"

# 3. Search
task add "Review PR #42" --tag code-review
task search "PR #42" | grep -q "Review PR"
task search "code-review" | grep -q "Review PR"

# 4. Export/import round-trip with confirmation
task add "A"; task add "B"; task done $(task list --json | jq -r '.[0].id')
task export > /tmp/bak.json
rm ~/.local/share/task/tasks.json
echo "y" | task import < /tmp/bak.json
task list --all | grep -c "Task" | grep -q 2

# 5. Import rejects bad input
echo 'not json' | task import 2>&1 | grep -q "invalid JSON"
echo '[{"id":"x"}]' | task import 2>&1 | grep -q "missing field"

# 6. Import validates UUID format and uniqueness (F7)
echo '[{"id":"not-a-uuid","title":"x","tags":[],"due":null,"created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null}]' | task import 2>&1 | grep -q "invalid UUID"
echo '[{"id":"550e8400-e29b-41d4-a716-446655440000","title":"x","tags":[],"due":null,"created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null},{"id":"550e8400-e29b-41d4-a716-446655440000","title":"y","tags":[],"due":null,"created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null}]' | task import 2>&1 | grep -q "duplicate ID"

# 7. Import dry-run shows diff, no confirm writes (F2, F4)
task add "Original"
task export > /tmp/bak.json
task add "New task"
echo "n" | task import < /tmp/bak.json 2>&1 | grep -q "aborted"
task list --all | grep -q "New task"

# 8. Import creates automatic pre-import backup (F2, F4)
task add "Before import"
task export > /tmp/bak2.json
echo "y" | task import < /tmp/bak2.json
ls ~/.local/share/task/tasks.json.pre-import-* | head -1 | xargs -I{} task list --all --json < {} | grep -q "Before import"

# 9. Ambiguous prefix errors (F6)
# task done <ambiguous-prefix> 2>&1 | grep -q "ambiguous"

# 10. Concurrent write safety (F5, F8)
# Two processes read-modify-write; second detects conflict
```

## 5. Failure Recovery & Safety
| Failure | Handling |
|---------|----------|
| **Crash mid-write** | Temp file → `fsync` → `rename` (atomic on POSIX). On non-POSIX: probe at startup; fallback to write-to-new-file + `fsync` + `rename` with warning. |
| **Disk full** | Write fails, error printed, file unchanged. Temp file cleaned up. |
| **Corrupted JSON** | `task import < backup.json` restores. `task list` shows parse error, exits non-zero. |
| **Accidental deletion** | Restore from user backup or automatic pre-import backup `tasks.json.pre-import-<timestamp>`. |
| **Concurrent edits** | **Fixed:** File locking (`flock`/`LockFileEx`) for entire read-modify-write. Retry 3× with 50 ms backoff, then fail "concurrent modification". |
| **Concurrent read during write** | **Fixed:** Readers acquire shared lock; writers exclusive. On no-lock fs, readers retry parse 3× on JSON failure. |
| **Ambiguous ID prefix** | **Fixed:** Scan all tasks; if >1 match, error "ambiguous prefix". |
| **Malicious/tainted import** | **Fixed:** Requires `--yes` or interactive confirmation. `--dry-run` shows diff. Automatic pre-import backup. Schema validates required fields, types, **UUID v4 format, and ID uniqueness**. |
| **Non-POSIX filesystem** | **Fixed:** Startup atomicity probe; fallback strategy; documented warning. |

## 6. Implementation Plan (2 Weeks Solo)
### Week 1: Core + CLI + Safety
- [ ] JSON load/save with atomic write + file locking (temp + fsync + rename; `flock`/`LockFileEx` for RMW)
- [ ] Filesystem atomicity probe at init; fallback selection
- [ ] Task struct + UUID v4 generation
- [ ] Commands: `add`, `list`, `done`, `undone`, `edit`, `search`
- [ ] Prefix ID resolution with ambiguity detection
- [ ] `--json` output
- [ ] Unit tests: load/save, edit merges, search, lock contention, prefix ambiguity

### Week 2: Import/Export + Polish
- [ ] `export` (stream file)
- [ ] `import` with schema validation (required fields, types, UUID v4 format, ID uniqueness)
- [ ] `import --dry-run` (added/removed/changed counts)
- [ ] `import --yes` / interactive confirmation; automatic pre-import backup
- [ ] Shell completions (bash/zsh/fish)
- [ ] `--help`, README (non-POSIX limitation, backup philosophy), install scripts
- [ ] Integration tests (acceptance suite above)
- [ ] Tag v1.0.0

## 7. Out of Scope (v1)
- Recurring tasks, subtasks, attachments
- Sync, multi-device, auth
- TUI / GUI / PWA
- Natural-language dates
- Priority levels (use tags)
- Full-text indexing
- GC / compaction / event log
- **Tamper-proofing against local filesystem adversary** (F1)

## 8. Size Estimate
| Component | Go | Python |
|-----------|-----|--------|
| Storage (atomic JSON + locking + fs probe) | 60 | 40 |
| Task model + UUID + validation | 40 | 25 |
| CLI parsing + commands | 140 | 95 |
| Search + filters | 30 | 20 |
| Import/export + validation + dry-run + backup | 60 | 45 |
| Tests | 100 | 75 |
| **Total** | **~430** | **~300** |

Single file `main.go` / `task.py`. Stdlib only.

## 9. Backup Philosophy
> **One file. One command.**  
> `~/.local/share/task/tasks.json` is your data.  
> `task export > ~/backups/task-$(date +%F).json` — run weekly.  
> `task import < ~/backups/task-2025-01-15.json` — **shows diff, asks confirmation, creates pre-import backup**, then restores fully.  
> Open in any editor. No lock-in.

## Risks addressed
- **Import overwrites without confirmation and backup is manual:** Operator error: `task import < backup.json` immediately replaces the data file with no prompt, no dry-run, no schema version field, and no timestamp comparison; a stale or wrong file silently destroys current tasks. Raised by ultra. fixed: `import` now requires `--yes` or interactive confirmation; `--dry-run` shows diff; automatic pre-import backup `tasks.json.pre-import-<timestamp>` created before replace.
- **Atomic rename assumption fails on non-POSIX filesystems:** The design assumes temp-file fsync plus rename is atomic; on network or some FUSE filesystems rename may not be atomic, so a crash can leave a partial or missing file, and a leftover temp file can consume space on disk-full. Raised by super, ultra. fixed: Startup probes `rename` atomicity via test write. On non-POSIX, uses write-to-new-file + `fsync` + `rename` fallback and warns once. Documented in README.
- **Schema-valid malicious import can replace or corrupt all tasks:** A schema-valid backup file delivered by email, USB, or shared drive can be imported with `task import < backup.json`; import replaces the whole file and validates only required fields and types, allowing deletion of real tasks or insertion of convincing fake tasks. Raised by nano, super. fixed: Same as F2: confirmation, dry-run, pre-import backup. Plus schema validates UUID format and uniqueness (F7), preventing injected fake tasks with duplicate IDs.
- **Last-write-wins discards concurrent task edits:** The target documents last-write-wins; two simultaneous CLI invocations can both read-modify-write the same JSON file, and the later replace discards earlier changes without warning or merge. Raised by nano, super. fixed: File locking (`flock`/`LockFileEx`) held for entire read-modify-write cycle. Retry 3× with 50 ms backoff on contention; then fail with "concurrent modification". Last-write-wins eliminated.
- **Duplicate 8-character ID prefix can mutate the wrong task:** The CLI accepts 8-character UUID prefixes; with random UUID v4 IDs, two tasks can share a prefix near 10,000 tasks, so a prefix command may resolve ambiguously and mutate the wrong task. Raised by super. fixed: Prefix resolution scans all tasks; if >1 match, errors "ambiguous prefix, use more characters or full ID". No silent wrong-task mutation.
- **Import accepts duplicate IDs causing ambiguous future mutations:** Import validates required fields and types but not UUID format or uniqueness; a backup with duplicate IDs passes validation, and later prefix commands can resolve to the wrong task. Raised by ultra. fixed: Import validates each `id` is valid UUID v4 (regex) and unique across the array. Duplicate or malformed IDs reject with clear error.
- **No file locking allows silent corruption during concurrent read/write:** A long-running read such as `task list --json` may see a partially written file while another process performs atomic rename on some filesystems, returning corrupt JSON. Raised by ultra. fixed: Readers acquire shared lock; writers exclusive lock. On filesystems without locking, readers retry parse up to 3× on JSON failure. No silent corruption.

## Risks still open
- **Malicious insider file substitution leading to data tampering:** A malicious insider can replace tasks.json with crafted JSON that passes schema validation but contains altered task data, leading to unauthorized task modifications or loss. Raised by nano. accepted: Malicious insider with local filesystem access is outside the trust boundary for a single-user local-first tool. No integrity checks added; documented in README that `tasks.json` is trusted user data.
