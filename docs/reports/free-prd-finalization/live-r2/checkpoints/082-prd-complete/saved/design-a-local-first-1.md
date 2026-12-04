# Tournament: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

super won the tournament after 2 elimination rounds (2 accepted
rankings, including replays). The
complete champion answer follows below.

## Full result

**Champion:** super · trophies 1

### Final placements

1. super

2. nano

3. ultra

### Champion's final answer

# Local-First Task Tracker (v1)

## Scope

One person, one device, fully offline. No account, no server, no sync.

**In v1:** add, edit, mark complete/incomplete, search, export backup, restore backup.

**Out of v1:** reminders, recurring tasks, projects, attachments, multi-device sync, themes, dark mode.

## Data model

A single JSON document:

```json
{
  "version": 1,
  "tasks": [
    {
      "id": "uuid-v4",
      "title": "Review budget",
      "description": "",
      "status": "todo",
      "createdAt": "2024-01-15T09:00:00Z",
      "updatedAt": "2024-01-15T09:00:00Z",
      "dueAt": null,
      "tags": []
    }
  ]
}
```

`id` is a client-generated UUID v4. `status` is `todo` or `done`. `createdAt` never changes; `updatedAt` changes on every edit or status flip. `dueAt` is ISO-8601 or null. `tags` is a string array.

## Storage (one consistent path)

One backend: IndexedDB, one object store named `tasks`, holding the single JSON document under key `db`.

Write protocol:
1. Serialize the document to JSON.
2. Write to temp key `tasks.db.json.tmp`.
3. Atomically swap the temp over the live key.
4. Before swapping, copy the previous good document to `tasks.db.json.bak.<timestamp>`; keep only the last 3 backups.

Read protocol:
1. Read the live document.
2. Validate shape (`version`, `tasks` array, each item has `id` and `title`).
3. If invalid or missing, load the newest `.bak.<timestamp>`.
4. If nothing valid exists, start empty and show a recovery notice.

No `localStorage` for task data; no file-system fallback in v1. One path, one format.

## Core operations

- **Add:** title (required), optional description, dueAt, tags. Generates `id`, sets `status: "todo"`, `createdAt = updatedAt = now`.
- **Edit:** `id` plus patch of `title`, `description`, `dueAt`, or `tags`. Sets `updatedAt = now`. Rejects unknown `id`.
- **Complete / reopen:** `id` and boolean. Flips `status`, sets `updatedAt = now`. Idempotent.
- **Search:** case-insensitive substring match on `title`, `description`, and `tags`; results sorted by `updatedAt` descending. Empty query lists all tasks sorted by `updatedAt` descending.

## Export backup and restore

**Export:** download `task-tracker-backup-<date>.json` containing the full document, including `version`.

**Restore:**
1. User picks a JSON file.
2. Parse and validate before touching live data. Reject bad JSON, wrong `version`, or missing `tasks`/`id`/`title`.
3. Show preview: “Replace N tasks with M imported tasks?” with confirm/cancel.
4. On confirm, rotate the current file to `.bak`, atomically write the imported document, reload UI.
5. On cancel or validation failure, current data is untouched; show specific error.

## Acceptance tests

1. **Add:** Enter “Buy milk,” submit. A todo task appears with a new `id`; `createdAt` equals `updatedAt`.
2. **Edit:** Change title to “Buy almond milk,” add tag “groceries.” List reflects changes; `updatedAt` is newer, `createdAt` unchanged.
3. **Complete/reopen:** Mark task done → status shows `done`; mark open → `todo`. Both update `updatedAt`.
4. **Search:** Tasks “Email Alice” and “Call Bob.” Search “alice” returns only “Email Alice.”
5. **Offline:** Disable network. Add, edit, complete, search all succeed. Refresh page; data persists.
6. **Export:** With two tasks, export produces a JSON file containing exactly those tasks and `version: 1`.
7. **Restore:** With three existing tasks, restore a valid two-task backup and confirm. List shows exactly the two imported tasks.
8. **Invalid restore:** Corrupt JSON or missing `tasks` triggers an error; current tasks unchanged.
9. **Empty search:** Query matching nothing shows “No tasks found,” no crash.
10. **Corrupt recovery:** Delete/corrupt the live document on startup; app loads the newest `.bak` and notifies the user.

## Failure recovery


- **Problem:** Write interrupted
- **Detection:** `.tmp` exists on next boot, or live doc is truncated
- **Recovery:** Delete `.tmp`; load newest `.bak`

- **Problem:** Corrupt live JSON
- **Detection:** Schema validation fails on load
- **Recovery:** Archive corrupt file, load newest backup

- **Problem:** Missing live file
- **Detection:** Read returns null
- **Recovery:** Load newest backup as active

- **Problem:** All copies invalid
- **Detection:** No valid JSON found
- **Recovery:** Start empty, show notice; keep `.corrupt` archives

- **Problem:** Bad restore payload
- **Detection:** Pre-replace validation fails
- **Recovery:** Abort, current data untouched, specific error

- **Problem:** Storage quota exceeded
- **Detection:** Write throws quota error
- **Recovery:** Surface message; previous valid file stays intact


## Implementation plan (one week)

**Days 1–2:** Schema/validation, IndexedDB wrapper with atomic swap and 3-backup rotation.  
**Days 3–4:** UI shell, add/edit/complete forms, task list, `updatedAt` handling.  
**Day 5:** Search and empty state.  
**Days 6–7:** Export/import with validation and preview; automate acceptance tests 1–10; fix bugs.

**Definition of done:** all 10 tests pass offline, export/restore round-trip preserves data, corrupt-file recovery verified, single HTML file under ~150 KB, no external runtime dependencies.

## Supporting evidence

## Accepted ranking · round 1 · replay 0

1. nano · 9/10 · Complete, minimal design with atomic writes, backups, concrete tests, and clear plan; minor storage-choice ambiguity.

2. super · 8/10 · Thorough recovery and tests, but storage story is inconsistent and scope/plan feel heavier than minimal v1.

3. ultra · 7/10 · Very small and testable, but corrupt-storage fallback to empty and no automatic backups weaken recovery. · ELIMINATED

## Accepted ranking · round 2 · replay 0

1. super · 9/10 · Comprehensive offline design with atomic writes, backups, 10 acceptance tests, recovery table, and week plan; minor redacted prompt text.

2. nano · 7/10 · Solid minimal CLI/SQLite plan with tests and recovery, but dual storage fallback adds complexity and crash test relies on periodic backups. · ELIMINATED

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Planned elimination rounds:** 2; replays do not add an elimination round.
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a24029-e125-7516-9328-beadb34d4ae8

- **Contest ID:** `01a2402b-368e-73cc-bb6e-44013426a9a9`
- **Complete transcript and evidence:** in the original room, run `/export tournament 01a2402b-368e-73cc-bb6e-44013426a9a9`.



### Verbatim source


````markdown
@all $tournament
Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
````
