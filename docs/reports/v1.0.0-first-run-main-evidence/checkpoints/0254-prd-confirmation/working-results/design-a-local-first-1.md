# Tournament: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

ultra won the tournament after 2 elimination rounds (2 accepted
rankings, including replays). The
complete champion answer follows below.

## Full result

**Champion:** ultra · trophies 1

### Final placements

1. ultra

2. super

3. nano

### Champion's final answer

# Local-First Task Tracker — v1 (Revised)

## Overview

One self-contained HTML file (`task.html`, ~15 KB) that runs from `file://` or any static host. IndexedDB for data, Service Worker for offline shell, File System Access API for backup/restore. No build, no dependencies, no external requests.

---

## Data Model

```typescript
interface Task {
  id: string;           // crypto.randomUUID()
  title: string;        // 1–200 chars, required
  notes: string;        // optional, ≤5000 chars
  completed: boolean;
  createdAt: number;    // epoch ms
  updatedAt: number;    // epoch ms
  completedAt?: number; // set when completed=true
}
```

**Storage**: single IndexedDB database `TaskDB` v1, object store `tasks` keyed by `id`, index `by-updated` on `updatedAt` descending.

**Backup format**: JSON array of `Task` objects, file extension `.tasks.json`.

---

## Features (v1 Scope)


- **Feature:** Add
- **Interaction:** Click **+** → modal (title required, notes optional) → Save → appears top of list

- **Feature:** Edit
- **Interaction:** Click task row → pre-filled modal → Save → `updatedAt` refreshed, sort updates

- **Feature:** Complete
- **Interaction:** Checkbox toggle → immediate write, strikethrough, moves to bottom

- **Feature:** Search
- **Interaction:** Debounced 150 ms input → case-insensitive substring match on title + notes → filtered list

- **Feature:** Export
- **Interaction:** **Export** button → downloads `tasks-<ISO-date>.tasks.json`

- **Feature:** Import
- **Interaction:** **Import** button → file picker → **Replace** (default) or **Merge** (newer `updatedAt` wins) → validation → confirm → reload


**Non-features (explicitly deferred)**: tags, due dates, projects, subtasks, recurrence, rich text, cloud sync, theming beyond system light/dark, PWA install prompt, accessibility beyond native HTML semantics, `localStorage` fallback.

---

## UI Layout (Single Column, Mobile-First)

```
+----------------------------------+
|  Task Tracker          [≡]       |  ← header: title, menu button
|  [Search tasks...        ]       |  ← search input
+----------------------------------+
|  ☐ Buy milk              09:41   |  ← task row: checkbox, title, time
|  ☐ Walk the dog    📝  08:12     |       notes indicator 📝 if notes exist
|  ✓ Pay rent             14:03   |  ← completed: strikethrough, bottom
+----------------------------------+
|  [+]  [Export]  [Import]         |  ← footer actions
+----------------------------------+
```

- **Menu (≡)**: Clear completed, About (version, schema version)
- **Keyboard**: `/` focuses search, `Esc` closes modal, `Enter` saves, `Space` toggles completion on focused row
- **Colors**: CSS `light-dark()` for automatic light/dark

---

## Acceptance Tests


- **ID:** AT-1
- **Steps:** Open fresh `task.html`
- **Pass Criteria:** Empty list, “No tasks yet”

- **ID:** AT-2
- **Steps:** Add “Buy milk”
- **Pass Criteria:** Row appears top, unchecked, timestamp now

- **ID:** AT-3
- **Steps:** Add 3 tasks, complete 2nd
- **Pass Criteria:** Completed row strikethrough, moves below uncompleted

- **ID:** AT-4
- **Steps:** Edit 1st task title
- **Pass Criteria:** Title changes, row re-sorts to top, `updatedAt` updated

- **ID:** AT-5
- **Steps:** Search “milk”
- **Pass Criteria:** Only matching rows visible

- **ID:** AT-6
- **Steps:** Search “xyz” (no match)
- **Pass Criteria:** “No tasks match” message

- **ID:** AT-7
- **Steps:** Export → delete all tasks → Import (Replace) → reload
- **Pass Criteria:** All 3 tasks restored, IDs identical

- **ID:** AT-8
- **Steps:** Export → edit backup JSON (change title) → Import (Merge)
- **Pass Criteria:** Changed task updated, others untouched

- **ID:** AT-9
- **Steps:** Import invalid JSON / missing fields / duplicate IDs
- **Pass Criteria:** Toast error, DB unchanged

- **ID:** AT-10
- **Steps:** Offline: add/complete/edit → reload (still offline)
- **Pass Criteria:** Changes persist

- **ID:** AT-11
- **Steps:** 1,000 tasks (scripted)
- **Pass Criteria:** Search <50 ms, render <150 ms

- **ID:** AT-12
- **Steps:** QuotaExceededError simulated
- **Pass Criteria:** Toast “Storage full — export & delete completed tasks”


---

## Failure Recovery


- **Failure:** IndexedDB quota exceeded
- **Detection:** `QuotaExceededError` on `put()`
- **Recovery:** Toast with action: export backup, then “Clear completed” button appears

- **Failure:** DB corruption / upgrade error
- **Detection:** `onupgradeneeded` throws
- **Recovery:** `indexedDB.deleteDatabase('TaskDB')`, reopen, offer import

- **Failure:** Service Worker registration fails
- **Detection:** `navigator.serviceWorker.register()` rejects
- **Recovery:** Silent; app works online-only, no banner

- **Failure:** Import validation failure
- **Detection:** Schema check (array, required fields, UUID uniqueness)
- **Recovery:** Reject file, toast lists first 3 errors, DB untouched

- **Failure:** Merge conflict (same ID, different `updatedAt`)
- **Detection:** Import merge mode
- **Recovery:** Keep record with greater `updatedAt`

- **Failure:** Power loss mid-write
- **Detection:** IDB transaction abort
- **Recovery:** Atomic per-task; no partial state possible

- **Failure:** Clock skew
- **Detection:** N/A
- **Recovery:** Sort tiebreaker: `id` lexicographic


---

## Implementation Plan (4 Days)

### Day 1 — Core Logic & Render (~350 lines JS)
- `db.js` (IIFE): `openDB()`, `getAll()`, `put(task)`, `delete(id)`, `clearCompleted()`, `bulkPut(tasks[])`
- `state.js`: `tasks[]`, `filter=''`, `render()`, `debouncedSearch()`
- `ui.js`: `createTaskRow()`, `showModal(mode, task?)`, `toast(msg, action?)`, `bindEvents()`

### Day 2 — Backup/Restore & Service Worker
- `backup.js`: `exportJSON()`, `importJSON(file, mode)` with validation
- `sw.js`: cache-first for `task.html` only (no other assets)
- Register SW inline; `self.clients.claim()` on activate

### Day 3 — Single-File Assembly & Polish
- Inline CSS (`<style>`), JS (`<script type=module>`), HTML
- CSP meta: `default-src 'self'; script-src 'self'; style-src 'self'; connect-src 'none'`
- Verify `file://` works (IndexedDB + SW allowed in Chrome/Edge/Firefox; Safari requires `http://localhost` — document limitation)
- Keyboard focus order, `aria-live` for toasts, native `<dialog>` for modal

### Day 4 — Acceptance Run & Release
- Manual run AT-1…AT-12
- Profile 1k tasks (generate via console)
- Minify inline CSS/JS (optional, keeps readability)
- Final size check: <20 KB gzipped
- `README.md` (separate file) with usage, backup instructions, browser support table

---

## File Output

```
task.html          # single file, ~15 KB raw, ~5 KB gzipped
README.md          # documentation only
```

No other files. No `manifest.json`, no icons, no separate CSS/JS modules.

---

## Privacy & Security

- Zero network requests after first load (SW caches only `task.html`)
- No analytics, telemetry, CDN, or external resources
- Backup file never leaves device unless user shares it
- CSP blocks all `connect-src`; IndexedDB and File System Access are same-origin

---

## Migration Path (Post-v1)

Backup includes `"schemaVersion": 1`. Future version increments version, adds `onupgradeneeded` migrator that transforms old records on DB open. Export always writes current schema version.

## Supporting evidence

## Accepted ranking · round 1 · replay 0

1. super · 9/10 · Tightest fit: one HTML file, IndexedDB atomicity, 9 concrete acceptance tests, failure table, 5-day plan, explicit out-of-scope list. Minor typo artifacts only.

2. ultra · 8/10 · Thorough tests, recovery table and migration path, but claims single-file while listing seven files, and PWA/a11y/fallback scope creep strains 'keep v1 small'.

3. nano · 7/10 · Solid CRUD, atomic writes and versioned backups, but vaguer on UI/size and errs technically: validation says due <= `created_at`, which forbids valid future due dates. · ELIMINATED

## Accepted ranking · round 2 · replay 0

1. ultra · 9/10 · Comprehensive scope, 12 tests, failure matrix and plan; minor technical flaws (inline CSP, file:// SW claims) keep it from perfect.

2. super · 8/10 · Coherent small v1 with robust validation, 10 tests, recovery and 5-day plan; less depth than A but fewer technical overclaims. · ELIMINATED

Comparison labels for this round and replay: A = ultra; B = super.

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Planned elimination rounds:** 2; replays do not add an elimination round.
- **Cost:** $0.00
- **Date:** 2026-12-05
- **Session:** 01a245d9-fd91-7638-af55-82e6e3a65c2e

- **Contest ID:** `01a245da-caca-75bd-be16-0ca193110fdb`
- **Complete transcript and evidence:** in the original room, run `/export tournament 01a245da-caca-75bd-be16-0ca193110fdb`.



### Verbatim source


#### Narrow source rendering


**Local‑first task tracker design (single‑person, offline)**  

**1. Overview**  
A lightweight desktop or mobile app that stores all data locally in a single JSON file (or SQLite DB) so it works without network connectivity. The UI provides four operations: add, edit, complete, search. An export‑import mechanism lets the user back up the file and restore it later.

**2. Data model**  
```json
{
  "tasks": [
    {
      "id": "uuid4",               // unique identifier
      "title": "string",           // short description
      "description": "string",     // optional details
      "created_at": "ISO8601 timestamp",
      "due": "ISO8601 timestamp or null",
      "status": "pending|active|completed", // pending = not started, active = in progress, completed = done
      "priority": "low|medium|high"
    }
  ]
}
```
The file is the single source of truth; no external database is required.

**3. Core operations**  


- **Operation:** **Add**
- **API (pseudo):** `add_task(task_dict)`
- **Notes:** Generates a UUID, sets `created_at`, `status=pending`. Returns the new `id`.

- **Operation:** **Edit**
- **API (pseudo):** `edit_task(id, updates)`
- **Notes:** Partial updates (e.g., title, due, priority). Validation: title non‑empty, due ≤ created_at optional.

- **Operation:** **Complete**
- **API (pseudo):** `complete_task(id)`
- **Notes:** Sets `status=completed`.

- **Operation:** **Search**
- **API (pseudo):** `search(query, fields=['title','description'])`
- **Notes:** Case‑insensitive substring match on selected fields; returns matching task ids.

- **Operation:** **Backup**
- **API (pseudo):** `export(file_path)`
- **Notes:** Writes the JSON file atomically (temp file → rename) to avoid corruption.

- **Operation:** **Restore**
- **API (pseudo):** `import(file_path)`
- **Notes:** Replaces current file after validating JSON structure; if validation fails, abort and keep existing data.


All functions return a boolean or the affected object; errors raise a custom `TaskError` with an error code (e.g., `INVALID_INPUT`, `FILE_IO`).  

**4. Implementation plan (3 phases)**  

*Phase 1 – Prototype*  
- Choose language/runtime (e.g., Python 3.11 with `sqlite3` or JavaScript with IndexedDB).  
- Implement the data model and file I/O (read/write JSON).  
- Provide CLI commands: `add`, `edit`, `complete`, `list`, `search`, `backup`, `restore`.  

*Phase 2 – UI & Features*  
- Build a minimal GUI (Tkinter, Qt, or Electron) exposing the same commands.  
- Add validation, priority handling, and due‑date reminders (optional).  
- Implement atomic write for backup/restore (temp file + rename).  

*Phase 3 – Robustness & Tests*  
- Write unit tests for each operation (using `pytest` or similar).  
- Add integration tests that simulate power loss during write (ensure file remains readable).  
- Document failure‑recovery steps: keep a `backup.json` alongside the main file; on startup, if the main file is corrupted, attempt to load the latest backup.  

**5. Concrete acceptance tests**  

1. **Add** – After `add_task`, the task appears in the list with `status=pending` and a unique `id`.  
2. **Edit** – Changing the `title` of an existing task updates the record; invalid fields (e.g., empty title) raise `INVALID_INPUT`.  
3. **Complete** – Marking a task as `completed` changes `status` and prevents further edits (or allows edits to description only).  
4. **Search** – Querying for a substring in `title` returns the correct task ids; no results returned for non‑matching queries.  
5. **Backup/Restore** – After `export`, the file on disk is a valid JSON identical to the in‑memory data. After `import` on a clean slate, the original tasks reappear and subsequent operations work.  
6. **Failure recovery** – Simulate a crash during write; the main file may be incomplete. Loading the latest `backup.json` restores the full, consistent state.  

**6. Failure recovery strategy**  

- **Atomic writes**: write to a temporary file (`task_temp.json`) then rename to the target file; this prevents partial reads.  
- **Versioned backups**: keep `backup_YYYYMMDD_HHMM.json` each time `export` succeeds; the most recent valid backup is the recovery point.  
- **On startup**: attempt to open the main file; if JSON decoding fails, load the newest backup and log a warning. If no backup exists, start with an empty task list.  

**7. Minimal viable product**  

- Single‑file JSON storage.  
- CLI interface (or a tiny GUI).  
- Basic CRUD + search.  
- Export (backup) and import (restore) commands.  
- Unit tests covering the six acceptance criteria above.  

This design satisfies offline operation, full CRUD, search, and reliable backup/restore while keeping the implementation small and easy to audit.


#### Exact source (optional evidence)


````markdown
**Local‑first task tracker design (single‑person, offline)**  

**1. Overview**  
A lightweight desktop or mobile app that stores all data locally in a single JSON file (or SQLite DB) so it works without network connectivity. The UI provides four operations: add, edit, complete, search. An export‑import mechanism lets the user back up the file and restore it later.

**2. Data model**  
```json
{
  "tasks": [
    {
      "id": "uuid4",               // unique identifier
      "title": "string",           // short description
      "description": "string",     // optional details
      "created_at": "ISO8601 timestamp",
      "due": "ISO8601 timestamp or null",
      "status": "pending|active|completed", // pending = not started, active = in progress, completed = done
      "priority": "low|medium|high"
    }
  ]
}
```
The file is the single source of truth; no external database is required.

**3. Core operations**  

| Operation | API (pseudo) | Notes |
|-----------|--------------|-------|
| **Add**   | `add_task(task_dict)` | Generates a UUID, sets `created_at`, `status=pending`. Returns the new `id`. |
| **Edit**  | `edit_task(id, updates)` | Partial updates (e.g., title, due, priority). Validation: title non‑empty, due ≤ created_at optional. |
| **Complete** | `complete_task(id)` | Sets `status=completed`. |
| **Search** | `search(query, fields=['title','description'])` | Case‑insensitive substring match on selected fields; returns matching task ids. |
| **Backup** | `export(file_path)` | Writes the JSON file atomically (temp file → rename) to avoid corruption. |
| **Restore** | `import(file_path)` | Replaces current file after validating JSON structure; if validation fails, abort and keep existing data. |

All functions return a boolean or the affected object; errors raise a custom `TaskError` with an error code (e.g., `INVALID_INPUT`, `FILE_IO`).  

**4. Implementation plan (3 phases)**  

*Phase 1 – Prototype*  
- Choose language/runtime (e.g., Python 3.11 with `sqlite3` or JavaScript with IndexedDB).  
- Implement the data model and file I/O (read/write JSON).  
- Provide CLI commands: `add`, `edit`, `complete`, `list`, `search`, `backup`, `restore`.  

*Phase 2 – UI & Features*  
- Build a minimal GUI (Tkinter, Qt, or Electron) exposing the same commands.  
- Add validation, priority handling, and due‑date reminders (optional).  
- Implement atomic write for backup/restore (temp file + rename).  

*Phase 3 – Robustness & Tests*  
- Write unit tests for each operation (using `pytest` or similar).  
- Add integration tests that simulate power loss during write (ensure file remains readable).  
- Document failure‑recovery steps: keep a `backup.json` alongside the main file; on startup, if the main file is corrupted, attempt to load the latest backup.  

**5. Concrete acceptance tests**  

1. **Add** – After `add_task`, the task appears in the list with `status=pending` and a unique `id`.  
2. **Edit** – Changing the `title` of an existing task updates the record; invalid fields (e.g., empty title) raise `INVALID_INPUT`.  
3. **Complete** – Marking a task as `completed` changes `status` and prevents further edits (or allows edits to description only).  
4. **Search** – Querying for a substring in `title` returns the correct task ids; no results returned for non‑matching queries.  
5. **Backup/Restore** – After `export`, the file on disk is a valid JSON identical to the in‑memory data. After `import` on a clean slate, the original tasks reappear and subsequent operations work.  
6. **Failure recovery** – Simulate a crash during write; the main file may be incomplete. Loading the latest `backup.json` restores the full, consistent state.  

**6. Failure recovery strategy**  

- **Atomic writes**: write to a temporary file (`task_temp.json`) then rename to the target file; this prevents partial reads.  
- **Versioned backups**: keep `backup_YYYYMMDD_HHMM.json` each time `export` succeeds; the most recent valid backup is the recovery point.  
- **On startup**: attempt to open the main file; if JSON decoding fails, load the newest backup and log a warning. If no backup exists, start with an empty task list.  

**7. Minimal viable product**  

- Single‑file JSON storage.  
- CLI interface (or a tiny GUI).  
- Basic CRUD + search.  
- Export (backup) and import (restore) commands.  
- Unit tests covering the six acceptance criteria above.  

This design satisfies offline operation, full CRUD, search, and reliable backup/restore while keeping the implementation small and easy to audit.
````


### Verbatim source


````markdown
@all $tournament
Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
````
