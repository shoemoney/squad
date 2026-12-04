# Negative nancy: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

12 failure reasons remain. Review the findings before using the revised
plan. super did not provide a usable reply for a required step; that
reply did not contribute to the result. ultra did not provide a usable
reply for a required step; that reply did not contribute to the result.

## Full result

### Revised plan

No revised plan recorded.

### Risks the author proposes to address

- **File locking fails on network/cloud filesystems:** `flock`/`LockFileEx` is unreliable on NFS, SMB, and synced folders (OneDrive/Dropbox), so concurrent writers can silently overwrite each other. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **No integrity check on tasks.json:** tasks.json lacks any checksum or integrity verification, so corrupted or partially written files may be loaded silently. Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Non-atomic rename on non-POSIX filesystems:** Rename on non‑POSIX uses write‑to‑new‑file + fsync + rename, which may not be atomic, causing partial writes. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Lock retry timeout too short for network filesystems:** Plan retries 3x with 50 ms backoff (150 ms total) then fails; network lock contention can exceed this window. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **No startup validation of existing tasks.json:** Plan only repairs corrupt JSON via import; task list exits non-zero on parse error with no startup validation or auto-repair. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Python is not a stdlib-only single binary:** §1 promises a single binary and §9 gives a Python LoC count, but stdlib-only Python is an interpreted script requiring an interpreter, not a binary. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **No writer fallback on lock-less filesystems:** §5 gives readers a no-lock retry fallback but no writer fallback; concurrent writers on NFS-like filesystems suffer lost updates. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Timezone-dependent due-date logic yields wrong results:** YYYY-MM-DD due dates compared to local date at runtime; tasks due 'today' become 'overdue' at midnight or DST transition Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **File locking unavailable on lock‑less filesystems:** Plan relies on flock/LockFileEx; on filesystems without advisory locks readers and writers can interleave, corrupting the JSON. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Shared-lock readers starve exclusive writers:** Readers acquire shared lock for entire read; writers need exclusive lock. Continuous reads block writers indefinitely with no fairness. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Stale crash temp files never cleaned:** Plan only cleans temp on disk full; SIGINT/SIGTERM mid-write leaves stale *.tmp files, breaking future atomic writes Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Pre-import backups accumulate indefinitely:** Every import creates tasks.json.pre-import-&lt;timestamp&gt; with no rotation, cap, or deletion stated. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **No schema versioning or migration path:** Schema is fixed for v1 with no version field or migration path, causing breakage when schema changes. Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Zero-match ID prefix behavior unspecified:** §4/F6 only errors when a prefix matches >1 task; what happens when it matches zero tasks is undefined, risking silent no-ops. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Import accepts malformed date strings:** Import schema checks types, UUID v4 and uniqueness but not ISO date format; due/created/updated values like not-a-date are accepted. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Import allows completed before created:** Schema validates fields, types, UUID v4, and uniqueness but not that completed is not earlier than created. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Search misses mixed-case matches:** Search is substring match on title and tags with no case folding; query oat milk misses Oat Milk. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Dry-run shows diff counts without validating import data:** --dry-run reports added/removed/changed but doesn't run full schema validation (UUID, date formats) on the import payload. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Atomicity probe leaves test files uncleaned:** Probe writes test files to check rename atomicity but plan specifies no cleanup on success, failure, or interruption. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.

### Risks still open

- **Atomicity probe may test wrong filesystem via symlinks:** Probe resolves symlinks to real path, but if symlink points to a different mount, rename may not be atomic Raised by nano, super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Windows rename fallback not atomic:** MoveFileEx with replace existing|write through may not be atomic across volumes, risking partial file writes Raised by nano, super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Temp file may cross filesystem boundary breaking atomic rename:** os.CreateTemp may place temp file in different directory than target, causing rename across filesystem boundaries Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Atomic rename may fail on non‑POSIX:** Temp file may cross filesystem boundary breaking atomic rename Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Windows rename fallback not atomic on multi‑volume:** Windows rename fallback not atomic on multi‑volume filesystems Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Import discards tasks added after export**. Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Fixed 50ms lock backoff causes thundering herd:** Base backoff of 50ms with no jitter leads to many retries simultaneously on network filesystems, increasing contention Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **File locking not universally available:** Optimistic checksum concurrency relies on per‑task checksums; without filesystem locks concurrent writers can overwrite each other silently Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Windows rename fallback not atomic on multi‑volume filesystems:** Windows MoveFileEx may fail to replace existing file atomically on multi‑volume or locked files, causing partial writes Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Optimistic checksum locking too aggressive:** Lock retry timeout too short for network filesystems Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **No overall integrity check on tasks.json:** No integrity check on tasks.json Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Partial JSON reads during crash:** Partial JSON reads during crash may produce corrupted data Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.

## Supporting evidence

## Target snapshot

Negative Nancy: using the saved plan and original question

Saved plan · Enter or F7 to view
Original question: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
Saved plan:
Revised plan:

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a23fd0-8882-7282-b9a6-dede2138e6ca

- **Contest ID:** `01a23fd8-a4ff-7561-8677-6e28c8129730`
- **Complete transcript and evidence:** in the original room, run `/export negative_nancy 01a23fd8-a4ff-7561-8677-6e28c8129730`.



### Verbatim source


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

# 3. Search (case-insensitive)
task add "Review PR #42" --tag code-review
task search "pr #42" | grep -q "Review PR"
task search "CODE-REVIEW" | grep -q "Review PR"

# 4. Export/import round-trip with confirmation
task add "A"; task add "B"; task done $(task list --json | jq -r '.[0].id')
task export > /tmp/bak.json
rm ~/.local/share/task/tasks.json
echo "y" | task import < /tmp/bak.json
task list --all | grep -c "Task" | grep -q 2

# 5. Import rejects bad input
echo 'not json' | task import 2>&1 | grep -q "invalid JSON"
echo '[{"id":"x"}]' | task import 2>&1 | grep -q "missing field"

# 6. Import validates UUID format, uniqueness, ISO dates, temporal order
echo '[{"id":"not-a-uuid","title":"x","tags":[],"due":null,"created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null}]' | task import 2>&1 | grep -q "invalid UUID"
echo '[{"id":"550e8400-e29b-41d4-a716-446655440000","title":"x","tags":[],"due":null,"created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null},{"id":"550e8400-e29b-41d4-a716-446655440000","title":"y","tags":[],"due":null,"created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null}]' | task import 2>&1 | grep -q "duplicate ID"
echo '[{"id":"550e8400-e29b-41d4-a716-446655440000","title":"x","tags":[],"due":"not-a-date","created":"2025-01-15T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null}]' | task import 2>&1 | grep -q "invalid date"
echo '[{"id":"550e8400-e29b-41d4-a716-446655440000","title":"x","tags":[],"due":null,"created":"2025-01-16T10:00:00Z","updated":"2025-01-15T10:00:00Z","completed":null}]' | task import 2>&1 | grep -q "completed before created"

# 7. Import dry-run shows diff, no confirm writes
task add "Original"
task export > /tmp/bak.json
task add "New task"
echo "n" | task import < /tmp/bak.json 2>&1 | grep -q "aborted"
task list --all | grep -q "New task"

# 8. Import creates automatic pre-import backup with rotation (max 5)
task add "Before import"
task export > /tmp/bak2.json
echo "y" | task import < /tmp/bak2.json
ls ~/.local/share/task/tasks.json.pre-import-* | wc -l | grep -q "^[1-5]$"

# 9. Zero-match and ambiguous prefix errors
id=$(task add "Unique" --json | jq -r .id)
task done "${id:0:4}xxx" 2>&1 | grep -q "no task matches"
task add "Another"; task add "Another2"
task done "Ano" 2>&1 | grep -q "ambiguous prefix"

# 10. Concurrent write safety with checksum conflict detection
# Two processes read-modify-write; second detects checksum mismatch and fails

# 11. Validate command repairs corrupt file
echo 'corrupt' > ~/.local/share/task/tasks.json
task validate --repair 2>&1 | grep -q "repaired"
task list --json | jq -e '.schemaVersion == 1'
```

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

```json
{
  "schemaVersion": 1,
  "tasks": [
    {
      "id": "550e8400-e29b-41d4-a716-446655440000",
      "title": "Buy oat milk",
      "tags": ["errands"],
      "due": "2025-01-16",
      "created": "2025-01-15T10:30:00Z",
      "updated": "2025-01-15T11:00:00Z",
      "completed": "2025-01-16T08:00:00Z",
      "checksum": "sha256:..."
    }
  ]
}
```

- - @nano, after revision round 2: MoveFileEx with REPLACE_EXISTING|WRITE_THROUGH may not be atomic across volumes, risking partial file writes
- - R5 · addressed: Windows atomic write uses `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH` for true atomic replace.
- [F5] fixed: Windows uses `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH` for atomic replace.

Narrow source fields (in source order):

- Field 1: **Crash mid-write**
- Field 2: Temp file in **same directory** → `fsync` → `rename` (atomic on POSIX). Windows: `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH`. Probe at startup resolves symlinks; fallback strategy documented.

Exact source (optional evidence):

````markdown
| **Crash mid-write** | Temp file in **same directory** → `fsync` → `rename` (atomic on POSIX). Windows: `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH`. Probe at startup resolves symlinks; fallback strategy documented. |
````


### Verbatim source


````markdown
Saved follow-up: {"mode":"negative_nancy","question":"01a23fd1-5130-7115-a4a9-3d1488e876f0","plan":"01a23fd6-d0a1-7335-82d1-09bff877a671","finalEntries":[],"findings":[],"participants":["super","ultra","nano"],"leader":"ultra","summary":false}
````
