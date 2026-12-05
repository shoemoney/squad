# Patched plan

# Local-First Task Tracker — v1 (Revised, Findings Addressed)

## Overview
One self-contained HTML file (`task.html`, ~15 KB) running from `file://` or static host. IndexedDB for data, Service Worker for offline shell, dual-path backup/restore (File System Access API + download/upload fallback). No build, deps, or external requests.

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
Storage: IndexedDB `TaskDB` v1, store `tasks` keyed by `id`, index `by-updated` on `updatedAt` desc.

Backup format (versioned wrapper):
```json
{"schemaVersion":1,"exportedAt":1735689600000,"tasks":[/*Task[]*/]}
```
Extension `.tasks.json`. Legacy array-only files accepted as v1.

## Features (v1 Scope)
| Feature | Interaction |
|---------|-------------|
| Add | **+** → modal (title req, notes opt) → Save → top of list |
| Edit | Click row → pre-filled modal → Save → `updatedAt` refreshed, re-sorts |
| Complete | Checkbox toggle → immediate write, strikethrough, moves bottom |
| Search | Debounced 150 ms → case-insensitive substring on title+notes |
| Export | **Export** → prefers `showSaveFilePicker`; `file://` fallback: `<a download>` blob click |
| Import | **Import** → prefers `showOpenFilePicker`; `file://` fallback: `<input type=file>` → **Replace** (default) or **Merge** (newer `updatedAt` wins, future timestamps rejected) → validate → confirm → reload |

Non-features (deferred): tags, due dates, projects, subtasks, recurrence, rich text, cloud sync, theming beyond system light/dark, PWA install, accessibility beyond native HTML semantics, `localStorage` fallback.

## UI Layout (Mobile-First Single Column)
```
+----------------------------------+
| Task Tracker           [≡]       |  header: title, menu
| [Search tasks...        ]       |  search input
+----------------------------------+
| ☐ Buy milk              09:41   |  row: checkbox, title, time
| ☐ Walk the dog    📝  08:12     |  notes indicator 📝
| ✓ Pay rent             14:03   |  completed: strikethrough, bottom
+----------------------------------+
| [+]  [Export]  [Import]         |  footer actions
+----------------------------------+
```
Menu (≡): Clear completed, About (version, schema version). Keys: `/` search, `Esc` close modal, `Enter` save, `Space` toggle completion. CSS `light-dark()` for auto theme.

## Acceptance Tests
| ID | Steps | Pass |
|----|-------|------|
| AT-1 | Open fresh `task.html` | Empty list, “No tasks yet” |
| AT-2 | Add “Buy milk” | Row top, unchecked, timestamp now |
| AT-3 | Add 3, complete 2nd | Completed strikethrough, below uncompleted |
| AT-4 | Edit 1st title | Title changes, re-sorts top, `updatedAt` updated |
| AT-5 | Search “milk” | Only matches visible |
| AT-6 | Search “xyz” (no match) | “No tasks match” |
| AT-7 | Export → delete all → Import Replace → reload | 3 tasks restored, IDs identical |
| AT-8 | Export → edit JSON title → Import Merge | Changed task updated, others untouched |
| AT-9 | Import invalid JSON / missing fields / dup IDs | Toast error, DB unchanged |
| AT-10 | Offline add/complete/edit → reload offline | Changes persist |
| AT-11 | 1,000 tasks scripted | Search <50 ms, render <150 ms |
| AT-12 | QuotaExceededError simulated | Toast “Storage full — export & delete completed” with action |
| AT-13 | `file://` Export then Import | Backup/restore works via fallback |
| AT-14 | Import backup with future `updatedAt` (Merge) | Future-timestamp tasks rejected, toast lists count |
| AT-15 | Import legacy array-only backup | Treated as v1, imports successfully |
| AT-16 | Deploy new `task.html`, reload | New version loads (SW cache versioning) |

## Failure Recovery
| Failure | Detection | Recovery |
|---------|-----------|----------|
| Quota exceeded | `QuotaExceededError` or `estimate()` >80% | Toast with one-click “Export & Clear Completed”; auto-prompt at 80% |
| DB corruption/upgrade error | `onupgradeneeded` throws | `deleteDatabase('TaskDB')`, reopen, offer import |
| SW registration fails | `register()` rejects | Silent; works online-only |
| Import validation fail | Schema check (wrapper/legacy, required fields, UUID unique, timestamp bounds) | Reject, toast first 3 errors, DB untouched |
| Merge conflict (same ID, diff `updatedAt`) | Import merge mode | Keep greater `updatedAt` if ≤ `now+1h`; else keep local |
| Replace import partial fail | Transaction abort | Atomic: `clear()` + `bulkPut()` in single `readwrite` transaction |
| Power loss mid-write | IDB transaction abort | Atomic per-task; no partial state |
| Clock skew | N/A | Sort tiebreaker: `id` lexicographic; import rejects `updatedAt > now+3600000` |

## Implementation Plan (4 Days)

### Day 1 — Core Logic & Render (~350 lines JS)
- `db.js` (IIFE): `openDB()`, `getAll()`, `put(task)`, `delete(id)`, `clearCompleted()`, `bulkPut(tasks[])`, `replaceAll(tasks[])` **in single transaction**
- `state.js`: `tasks[]`, `filter=''`, `render()`, `debouncedSearch()`
- `ui.js`: `createTaskRow()`, `showModal(mode, task?)`, `toast(msg, action?)`, `bindEvents()`
- Quota monitor: `checkQuota()` via `navigator.storage.estimate()` before writes; prompt at 80%

### Day 2 — Backup/Restore & Service Worker
- `backup.js`: `exportJSON()` builds wrapper, tries `showSaveFilePicker`, falls back to `<a download>`; `importJSON(file, mode)` tries `showOpenFilePicker`, falls back to `<input type=file>`; validates wrapper or legacy array; **rejects `updatedAt > Date.now()+3600000`**; Replace uses atomic transaction; Merge applies timestamp rule
- `sw.js`: versioned cache `'task-v1'`; install caches `task.html`; activate deletes old caches; `clients.claim()`; `fetch` cache-first for `task.html` only
- Register SW inline; `controllerchange` triggers one-time reload

### Day 3 — Single-File Assembly & Polish
- Inline CSS (`<style>`), JS (`<script type=module>`), HTML
- CSP meta: `default-src 'self'; script-src 'self' 'sha256-<HASH>'; style-src 'self'; connect-src 'none'` — hash computed at build, embedded; regeneration documented
- Verify `file://` works (IndexedDB+SW in Chrome/Edge/Firefox; Safari needs localhost — documented)
- Keyboard focus, `aria-live` toasts, native `<dialog>` modal

### Day 4 — Acceptance Run & Release
- Manual AT-1…AT-16
- Profile 1k tasks (console-generated)
- Minify inline CSS/JS (optional)
- Size check: <20 KB gzipped
- `README.md` with usage, backup instructions, browser support, **CSP hash regeneration steps**

## File Output
```
task.html          # ~15 KB raw, ~5 KB gzipped
README.md          # documentation only
```
No other files.

## Privacy & Security
- Zero network requests after first load (SW caches only `task.html`)
- No analytics, telemetry, CDN, external resources
- Backup never leaves device unless user shares
- CSP blocks `connect-src`; IndexedDB and File System Access same-origin
- Import rejects future timestamps (>1h ahead)
- Replace import atomic (single transaction)

## Migration Path (Post-v1)
Backup includes `"schemaVersion":1`. Future versions increment, add `onupgradeneeded` migrator. Export writes current schema. Import detects wrapper vs legacy array, applies migration.

---

## Risks addressed
- **CSP blocks inline module script and prevents startup:** The CSP declares script-src 'self' while the implementation inlines a module script. Without unsafe-inline, a nonce, or a hash, browsers refuse to execute the inline module. Raised by nano, super, ultra. fixed: CSP uses SHA-256 hash of inline module script (`script-src 'self' 'sha256-<HASH>'`). Hash computed at build, embedded in CSP meta. Script changes require hash regeneration (documented in release checklist).
- **File System Access API unavailable on file:// breaks backup/restore:** The target promises file:// operation and File System Access API backup/restore, but that API is unavailable or errors on file:// origins in major browsers. Export and Import therefore fail on the simplest deployment path. Raised by nano, super, ultra. fixed: Backup/restore dual-path: prefers File System Access API (`showSaveFilePicker`/`showOpenFilePicker`) on https/localhost; falls back to `<a download>` export and `<input type=file>` import on `file://`. Both paths use same versioned wrapper. AT-13 verifies `file://` operation.
- **Unsigned backups allow forged future timestamps to overwrite tasks:** Backups are unsigned and lack integrity or authorship binding. A person with device access can craft a .tasks.json with spoofed IDs and future updatedAt values, then import in Merge mode; the newer timestamp rule lets forged records overwrite legitimate tasks. Raised by super. fixed: Import rejects tasks with `updatedAt > Date.now()+3600000` (1h future tolerance) in Replace and Merge modes. Prevents forged future timestamps overwriting legitimate tasks. Merge still uses "newer `updatedAt` wins" within valid window. Exported backups include `exportedAt` for provenance.
- **Replace import can wipe data before completion:** Replace mode can clear existing rows before bulk import completes. If validation passes but bulkPut later fails, no atomic transaction spans replacement and import, leaving an empty or partial database. Raised by super. fixed: Replace import uses single IndexedDB `readwrite` transaction: `store.clear()` then `bulkPut(tasks)`. Validation before transaction. Abort on any error leaves original data intact.
- **Backup schema version inconsistency breaks migration:** The migration path says backups include schemaVersion, but the stated backup format is only a JSON array of Task objects. Import version detection is therefore undefined and may misapply migrations or reject valid files. Raised by ultra. fixed: Backup format is versioned wrapper `{schemaVersion, exportedAt, tasks}`. Import detects: array → legacy v1; object with `schemaVersion` → that version. Migration keys off `schemaVersion`. AT-15 verifies legacy array import.
- **Service Worker cache-first without versioning serves stale HTML:** A cache-first service worker for task.html without versioning or update checks can keep serving stale HTML after deployment. clients.claim() does not invalidate the cached page. Raised by ultra. fixed: SW uses versioned cache `'task-v1'`. Install caches `task.html`. Activate deletes non-matching caches. `clients.claim()` takes control immediately. `controllerchange` listener triggers one-time reload for fresh HTML. AT-16 verifies update behavior.
- **IndexedDB quota overflow requires manual recovery:** IndexedDB quota overflow can occur after many tasks are added. The app detects the error and offers export plus Clear completed, but recovery depends on user action and does not automatically reduce storage pressure. Raised by nano. fixed: Proactive quota monitoring via `navigator.storage.estimate()` before writes. At 80% usage, toast prompts “Storage nearing limit — export & clear completed?” with one-click action. On `QuotaExceededError`, same toast with action. “Clear Completed” exports first, then runs `clearCompleted()` in transaction. Reduces manual recovery while keeping user control.

## Risks still open
- No unresolved imported findings recorded. This does not resolve the open questions or task risks above.
