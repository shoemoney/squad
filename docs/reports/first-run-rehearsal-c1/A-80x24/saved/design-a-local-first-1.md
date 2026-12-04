# Tournament: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

ultra won the tournament after 2 elimination rounds (2 accepted
rankings, including replays). The
complete champion answer follows below.

## Full result

**Champion:** ultra · trophies 1

### Final placements

1. ultra

2. nano

3. super

### Champion's final answer

# Local-First Task Tracker — v1 (Revised)

## 1. Product Overview

**Name:** `task` (single binary, ~300 LoC Go / ~200 LoC Python)  
**Scope:** One user, one device, zero network  
**Storage:** One JSON file `~/.local/share/task/tasks.json` — array of task objects  
**No event log, no GC, no compaction.** Write whole file on every mutation (atomic rename). At <10k tasks this is <10 ms.

---

## 2. Data Model (Single File)

Source code is retained in Run details.


`completed` null = active. No separate status field.

---

## 3. CLI (v1)


- **Command:** `task add "title" [--tag t1,t2] [--due YYYY-MM-DD]`
- **Purpose:** Create

- **Command:** `task list [--all] [--tag t] [--overdue] [--due-today]`
- **Purpose:** List (default: active only)

- **Command:** `task done <id>`
- **Purpose:** Mark complete

- **Command:** `task undone <id>`
- **Purpose:** Reopen

- **Command:** `task edit <id> [--title "x"] [--tag +t,-t] [--due YYYY-MM-DD\|clear]`
- **Purpose:** Mutate

- **Command:** `task search "text"`
- **Purpose:** Substring match title + tags

- **Command:** `task export > backup.json`
- **Purpose:** Copy file to stdout

- **Command:** `task import < backup.json`
- **Purpose:** Replace file (validates schema)


**UX:** `task` = `task list`. IDs accept 8-char prefix. `--json` on read commands.

---

## 4. Acceptance Tests (Runnable)

```bash
# 1. Add → list → complete → list shows only active
task add "Write spec" --tag work --due 2025-01-20
task list | grep -q "Write spec"
task done $(task list --json | jq -r '.[0].id')
task list | grep -q "Write spec" && exit 1 || true
task list --all | grep -q "Write spec"

# 2. Edit updates title and tags atomically
id=$(task add "Old" --tag a --json | jq -r .id)
task edit $id --title "New" --tag +b,-a
task list --json | jq -e ".[] | select(.id==\"$id\") | .title==\"New\" and .tags==[\"b\"]"

# 3. Search finds substring in title and tags
task add "Review PR #42" --tag code-review
task search "PR #42" | grep -q "Review PR"
task search "code-review" | grep -q "Review PR"

# 4. Export/import round-trip
task add "A"; task add "B"; task done $(task list --json | jq -r '.[0].id')
task export > /tmp/bak.json
rm ~/.local/share/task/tasks.json
task import < /tmp/bak.json
task list --all | grep -c "Task" | grep -q 2

# 5. Import validates schema, rejects bad input
echo 'not json' | task import 2>&1 | grep -q "invalid JSON"
echo '[{"id":"x"}]' | task import 2>&1 | grep -q "missing field"

# 6. Corrupt file: import restores from backup
echo "corrupt" > ~/.local/share/task/tasks.json
task import < /tmp/bak.json
task list --all | grep -q "A"
```

---

## 5. Failure Recovery


- **Failure:** **Crash mid-write**
- **Handling:** Write to temp file → `fsync` → `rename` (atomic). Original untouched.

- **Failure:** **Disk full**
- **Handling:** Write fails, error printed, file unchanged.

- **Failure:** **Corrupted JSON**
- **Handling:** `task import < backup.json` restores. `task list` shows parse error, exits non-zero.

- **Failure:** **Accidental deletion**
- **Handling:** User restores from their backup (exported JSON).

- **Failure:** **Concurrent edits**
- **Handling:** Not handled in v1. Last write wins. Documented.


**Durability:** Every mutation = atomic replace. No partial states.

---

## 6. Implementation Plan (2 Weeks Solo)

### Week 1: Core + CLI
- [ ] JSON file load/save with atomic write (temp + rename + fsync)
- [ ] Task struct + UUID v4 generation
- [ ] Commands: `add`, `list`, `done`, `undone`, `edit`, `search`
- [ ] Prefix ID resolution, `--json` output
- [ ] Unit tests: load/save round-trip, edit merges, search logic

### Week 2: Import/Export + Polish
- [ ] `export` (stream file), `import` (validate + replace)
- [ ] Schema validation on import (required fields, types)
- [ ] Shell completions (bash/zsh/fish)
- [ ] `--help`, README, install scripts (Homebrew, cargo, pipx)
- [ ] Integration tests (the acceptance suite above)
- [ ] Tag v1.0.0

---

## 7. Out of Scope (v1)

- Recurring tasks, subtasks, attachments
- Sync, multi-device, auth
- TUI / GUI / PWA
- Natural-language dates (`"next friday"`)
- Priority levels (use tags)
- Full-text indexing (substring is fine <10k tasks)
- GC / compaction / event log

---

## 8. Size Estimate

| Component                  | Go           | Python       |
| -------------------------- | ------------ | ------------ |
| Storage (atomic JSON)      | 40 LoC       | 25 LoC       |
| Task model + UUID          | 30 LoC       | 20 LoC       |
| CLI parsing + commands     | 120 LoC      | 80 LoC       |
| Search + filters           | 30 LoC       | 20 LoC       |
| Import/export + validation | 40 LoC       | 30 LoC       |
| Tests                      | 80 LoC       | 60 LoC       |
| **Total**                  | **~340 LoC** | **~235 LoC** |

Single file `main.go` / `task.py`. No external deps beyond stdlib.

---

## 9. Backup Philosophy

> **One file. One command.**  
> `~/.local/share/task/tasks.json` is your data.  
> `task export > ~/backups/task-$(date +%F).json` — run weekly.  
> `task import < ~/backups/task-2025-01-15.json` — restores fully.  
> Open in any editor. No lock-in.

## Supporting evidence

## Accepted ranking · round 1 · replay 0

1. nano · 9/10 · Meets all requirements with a tiny JSON store, atomic writes, backup recovery, concrete tests, and phased plan; search details are slightly thin.

2. ultra · 8/10 · Strong runnable tests and recovery design, but append-only JSONL plus GC and 600-1200 LoC is heavier than the requested small v1.

3. super · 7/10 · Clear small browser/IndexedDB design with tests and recovery, but less precise on atomicity and implementation effort than A or B. · ELIMINATED

Comparison labels for this round and replay: A = nano; B = ultra; C = super.

## Accepted ranking · round 2 · replay 0

1. ultra · 9/10 · Clear small design with runnable tests, atomic writes, and solid recovery; minor test typo and no concurrency handling.

2. nano · 8/10 · Broad design with pseudo-code and recovery, but tests are less executable and some search/sort details are inconsistent. · ELIMINATED

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Planned elimination rounds:** 2; replays do not add an elimination round.
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a23fd0-8882-7282-b9a6-dede2138e6ca

- **Contest ID:** `01a23fd1-5122-72bb-9485-46dddac22f66`
- **Complete transcript and evidence:** in the original room, run `/export tournament 01a23fd1-5122-72bb-9485-46dddac22f66`.



### Verbatim source


````markdown
@all $tournament
Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
````

### Verbatim source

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
