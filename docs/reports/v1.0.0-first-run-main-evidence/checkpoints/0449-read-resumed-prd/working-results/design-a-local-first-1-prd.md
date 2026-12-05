# Specification assembled from retained planning trees

A PRD with 2 milestones and 5 acceptance checks. Checks have findings;
review the PRD structure checks below. judge returned an unusable reply;
that reply did not contribute to the result. nano
returned an unusable reply; that reply did not contribute to the result.

Input coverage: partial coverage from an extractive summary. Complete original plan and findings remain saved; verify omitted evidence before implementation.

## Overview

This specification was assembled without a judge merge from accepted saved trees. Recorded source tasks and dependencies are retained; no judge consensus is claimed. Full accepted trees are reproduced in the source appendix.

## Requirements

- Export tasks and verify JSON contains schemaVersion, exportedAt, and tasks array.
- Simulate IndexedDB disabled, add tasks, and verify they appear using localStorage fallback.
- Close app abruptly (power loss), reopen, and confirm tasks persist with correct completion status.
- Generate tasks offline; verify each has a unique, non‑empty string ID.
- Search matches case-insensitive title substrings and notes, shows only matches, and clearing the box restores all tasks.

## Definition of done

- Done item 1 — Export tasks and verify JSON contains schemaVersion, exportedAt, and tasks array. (verified by: Inspect exported file for schemaVersion and tasks array; support: 2 members)
- Done item 2 — Simulate IndexedDB disabled, add tasks, and verify they appear using localStorage fallback. (verified by: Verify tasks appear and localStorage key contains task data; support: 2 members)
- Done item 3 — Close app abruptly (power loss), reopen, and confirm tasks persist with correct completion status. (verified by: Check tasks persist after restart with correct completion status; support: 2 members)
- Done item 4 — Generate tasks offline; verify each has a unique, non‑empty string ID. (verified by: Inspect generated IDs are non‑empty strings and unique; support: 2 members)
- Done item 5 — Search matches case-insensitive title substrings and notes, shows only matches, and clearing the box restores all tasks. (verified by: QA typed search and clear; support: 2 members)

## Dependency order

**Critical path:** Task 4 → Task 5 → Task 10

**Can run in parallel:**
- Level 1: Task 1, Task 2, Task 3, Task 4, Task 6, Task 8, Task 9, Task 11, Task 12, Task 13, Task 14, Task 15, Task 17, Task 18, Task 19, Task 20, Task 22, Task 24
- Level 2: Task 5, Task 7, Task 16, Task 21, Task 23
- Level 3: Task 10, Task 25

## Milestones

### Milestone 1 — Retained source tasks 1

**Goal:** Complete the recorded tasks and their source dependencies.
**Serves:** Done item 1, Done item 2, Done item 3, Done item 4, Done item 5

#### Phase 1 of milestone 1 — Source-backed work 1.1

- [ ] Task 1 — Limitations section in About modal: storage mode banner, ID fallback note, power-loss recovery deferred, no SW on file:// (owner: PM; needs: Surviving findings (F8,F10,F12,F13,F14) documented; after: No prerequisites; done: Done item 2; risk: Users may ignore banner warnings)
- [ ] Task 2 — Export/import module with versioned wrapper, dual-path file handling, future-timestamp rejection, atomic replace (owner: Dev; needs: Backup format defined, File System Access API availability detected; after: No prerequisites; done: Done item 1; risk: File API unsupported on some browsers)
- [ ] Task 3 — localStorage fallback store with persistent banner, ~5MB cap warning, feature parity for add/edit/complete/search (owner: Dev; needs: IndexedDB detection logic ready, localStorage quota known; after: No prerequisites; done: Done item 2, Done item 3; risk: localStorage lacks transactions (F8), risk of partial writes)
- [ ] Task 4 — ID generation trying crypto.randomUUID, crypto.getRandomValues, then Math.random+timestamp fallback; uniqueness verified offline (owner: Dev; needs: Crypto APIs availability checked; after: No prerequisites; done: Done item 4; risk: Math.random fallback collision risk (F14))
- [ ] Task 5 — IndexedDB store with tasks keyed by id, by-updated index, single-transaction writes, quota monitoring at 80%, power-loss atomicity (owner: Dev; needs: IndexedDB schema defined, quota estimate API available; after: Task 4; done: Done item 2, Done item 3; risk: Quota overflow may still require manual recovery (F7))
- [ ] Task 6 — Debounced 150ms case-insensitive substring search on title and notes, clear restores full list (owner: Dev; needs: Task list rendering and data filtering hooks in place; after: No prerequisites; done: Done item 5; risk: Search performance on large datasets)
- [ ] Task 7 — Mobile-first UI: header, search, task list (virtualized ~50 rows), modals for add/edit with focus trap, checkbox toggle, menu with clear completed and about (owner: Dev; needs: Data model and storage APIs stable; after: Task 6; done: Done item 1, Done item 2, Done item 3, Done item 5; risk: Virtualization complexity may cause rendering bugs)
- [ ] Task 8 — CSP policy with SHA-256 hash of inline module script, no build step, hash computed manually (owner: Dev; needs: Inline module script content finalized; after: No prerequisites; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5; risk: Hash mismatch if script changes without update)

#### Phase 2 of milestone 1 — Source-backed work 1.2

- [ ] Task 9 — Verified offline operation on file:// without Service Worker; all features work via local storage (owner: QA; needs: Service Worker removed from v1, all assets in single HTML; after: No prerequisites; done: Done item 2, Done item 3; risk: file:// caching behavior may vary across browsers)
- [ ] Task 10 — Single HTML file passing all acceptance tests D1-D5 (owner: Dev; needs: All features implemented, tested individually, and surviving risks documented; after: Task 1, Task 2, Task 3, Task 5, Task 7, Task 8, Task 9; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5; risk: Integration may reveal cross-feature bugs)
- [ ] Task 11 — Export/import with versioned JSON wrapper and File System Access fallback (owner: Dev; needs: Task model and storage layer ready; after: No prerequisites; done: Done item 1; risk: File System Access API unavailable on file:// (mitigated by data URI fallback))
- [ ] Task 12 — localStorage fallback with banner warning when IndexedDB unavailable (owner: Dev; needs: IndexedDB storage module abstracted behind interface; after: No prerequisites; done: Done item 2; risk: localStorage lacks transactions (F8), risk of partial writes on crash)
- [ ] Task 13 — All writes in single IndexedDB transactions for atomic durability (owner: Dev; needs: IndexedDB schema defined with tasks store and by-updated index; after: No prerequisites; done: Done item 3; risk: Quota overflow mitigated by proactive estimate monitoring (F7 fixed))

### Milestone 2 — Retained source tasks 2

**Goal:** Complete the recorded tasks and their source dependencies.
**Serves:** Done item 1, Done item 2, Done item 3, Done item 4, Done item 5

#### Phase 1 of milestone 2 — Source-backed work 2.1

- [ ] Task 14 — Unique non-empty string IDs via crypto.randomUUID, getRandomValues, or Math.random+timestamp (owner: Dev; needs: Task creation flow defined; after: No prerequisites; done: Done item 4; risk: crypto.randomUUID may fail on file:// (F14) but fallbacks cover)
- [ ] Task 15 — Debounced case-insensitive substring search on title and notes with clear restore (owner: Dev; needs: Task list rendering virtualized for performance; after: No prerequisites; done: Done item 5; risk: Performance degradation with very large task lists)
- [ ] Task 16 — Fully verified task tracker passing all acceptance tests (owner: QA Lead; needs: All features implemented, unit tested, and integrated; after: Task 11, Task 12, Task 13, Task 14, Task 15; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5; risk: Time pressure may skip edge-case verification)
- [ ] Task 17 — Versioned export/import passes D1 and rejects future timestamps (F3). (owner: dev; needs: Backup wrapper schema defined; import validation coded.; after: No prerequisites; done: Done item 1; risk: Schema version mismatch could break migration (F5 mitigated).)
- [ ] Task 18 — Debounced case-insensitive search over title and notes passes D5. (owner: dev; needs: Task list rendering and search input wired.; after: No prerequisites; done: Done item 5; risk: Search must re-filter from live data after edits to avoid stale results.)
- [ ] Task 19 — Open requirement F8: add localStorage write-ahead log or rebuild-on-load with verification. (owner: dev; needs: localStorage fallback in place.; after: No prerequisites; done: Done item 2, Done item 3; risk: Partial localStorage writes can corrupt task set without rollback (F8 unresolved).)
- [ ] Task 20 — Open requirement F13: add IndexedDB integrity check and rebuild path on open. (owner: dev; needs: IndexedDB atomic write transactions exist.; after: No prerequisites; done: Done item 3; risk: Corrupted IndexedDB may block app start; no repair path defined (F13 unresolved).)
- [ ] Task 21 — IndexedDB primary plus localStorage fallback passes D2/D3 with quota monitoring. (owner: dev; needs: Storage abstraction and quota check implemented.; after: Task 19, Task 20; done: Done item 2, Done item 3; risk: localStorage lacks transactions; power-loss atomicity only for IndexedDB (F8, F13).)

#### Phase 2 of milestone 2 — Source-backed work 2.2

- [ ] Task 22 — Open requirement F14: log file:// ID fallback usage and collision rate. (owner: dev; needs: ID fallback chain implemented.; after: No prerequisites; done: Done item 4; risk: Weaker ID fallbacks increase collision probability offline (F14 unresolved).)
- [ ] Task 23 — Offline unique ID generation fallback chain passes D4. (owner: dev; needs: ID fallback chain coded in single HTML file.; after: Task 22; done: Done item 4; risk: crypto.randomUUID() may fail on file://; weaker fallbacks risk collisions (F14).)
- [ ] Task 24 — Open requirement F10: document that no Service Worker runs on file://; offline relies on single HTML file. (owner: dev; needs: Service Worker removed from file:// delivery path.; after: No prerequisites; done: Done item 2; risk: No cache versioning; offline depends entirely on file persistence (F10 unresolved).)
- [ ] Task 25 — Release candidate single-file tracker: add/edit/complete/search, IndexedDB plus localStorage, versioned export/import; D1-D5 green. (owner: lead; needs: Storage, ID, search, import/export and power-loss nodes complete.; after: Task 17, Task 18, Task 21, Task 23, Task 24; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5; risk: Residual localStorage transaction and file:// gaps accepted; verify before release.)

## Open questions

- Earliest preconditions require design decisions and environment setup not yet started.
- Plan begins at project kickoff; no implementation exists today.
- today date not provided; backward chain cannot be confirmed to reach today. Leaves are open requirements awaiting today alignment. Merged surviving findings into risks/open nodes: F8 (localStorage no transactions), F10 (no Service Worker on file://), F12 (IndexedDB disabled), F13 (power-loss corruption), F14 (crypto.randomUUID may fail on file://). Original request baseline preserved with all surviving findings integrated as requirements/risks/open questions; fixed findings retained without replacing the build. Reach D1-D5 test coverage: D1 export schema, D2 IndexedDB-disabled localStorage fallback, D3 power-loss persistence, D4 offline unique IDs, D5 search substring match/clear restore. Core capabilities covered: add/edit/complete/search, offline-first, versioned export/import, single-file file:// delivery, CSP hash inline script, quota monitoring, future-timestamp rejection, atomic IndexedDB writes. Implementation plan retained: single HTML file, mobile-first column, virtualized ~50-row rendering, modals with focus trap/Esc, no deferred features (tags, due dates, projects, subtasks, recurrence, rich text, cloud sync, PWA install, Service Worker for file://, CSP hash policy). P1 remains highest business value; P2 depends on P1 land; P3 unblocks P2 file:// workflow; P4/P5 are hardening to schedule after P1-P3. Deprecation readiness: F8/F12 shared adapter with quarantine; F13 integrity+rebuild on open; F14 collision log; F10 documented file:// offline model. Deprecation contingency owners and sign-off criteria specified per area. All nodes serve at least one frozen DoD ID (D1-D5); no cycles or unknown parents; depth max 3.

## Risks addressed

Final mitigation requirements are specified by the tasks above. Imported finding dispositions are historical evidence, not assertions about the final design or verified implementation.

## Risks still open

- Corrupted IndexedDB may block app start; no repair path defined (F13 unresolved).
- File API unsupported on some browsers
- File System Access API unavailable on file:// (mitigated by data URI fallback)
- Hash mismatch if script changes without update
- Integration may reveal cross-feature bugs
- Math.random fallback collision risk (F14)
- No cache versioning; offline depends entirely on file persistence (F10 unresolved).
- Partial localStorage writes can corrupt task set without rollback (F8 unresolved).
- Performance degradation with very large task lists
- Quota overflow may still require manual recovery (F7)
- Quota overflow mitigated by proactive estimate monitoring (F7 fixed)
- Residual localStorage transaction and file:// gaps accepted; verify before release.
- Schema version mismatch could break migration (F5 mitigated).
- Search must re-filter from live data after edits to avoid stale results.
- Search performance on large datasets
- Time pressure may skip edge-case verification
- Users may ignore banner warnings
- Virtualization complexity may cause rendering bugs
- Weaker ID fallbacks increase collision probability offline (F14 unresolved).
- crypto.randomUUID may fail on file:// (F14) but fallbacks cover
- crypto.randomUUID() may fail on file://; weaker fallbacks risk collisions (F14).
- file:// caching behavior may vary across browsers
- localStorage lacks transactions (F8), risk of partial writes
- localStorage lacks transactions (F8), risk of partial writes on crash
- localStorage lacks transactions; power-loss atomicity only for IndexedDB (F8, F13).


## Validation checks

#### Historical review evidence

These imported dispositions describe earlier revisions. Final tasks govern the build; earlier limits, designs and dispositions are not current requirements or verified results.

##### Previously marked addressed

- **CSP blocks inline module script and prevents startup:** Review before release. fixed: CSP uses SHA-256 hash of inline module script (`script-src 'self' 'sha256-<HASH>'`). Hash [Source excerpt F1](#imported-finding-excerpt-1) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **File System Access API unavailable on file:// breaks backup/rest:** Review before release. fixed: Backup/restore dual-path: prefers File System Access API (`showSaveFilePicker`/`showOpenF [Source excerpt F2](#imported-finding-excerpt-2) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Unsigned backups allow forged future timestamps to overwrite tas:** Review before release. fixed: Import rejects tasks with `updatedAt > Date.now()+3600000` (1h future tolerance) in Repla [Source excerpt F3](#imported-finding-excerpt-3) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Replace import can wipe data before completion:** Review before release. fixed: Replace import uses single IndexedDB `readwrite` transaction: `store.clear()` then `bulkP [Source excerpt F4](#imported-finding-excerpt-4) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Backup schema version inconsistency breaks migration:** Review before release. fixed: Backup format is versioned wrapper `{schemaVersion, exportedAt, tasks}`. Import detects:  [Source excerpt F5](#imported-finding-excerpt-5) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Service Worker cache-first without versioning serves stale HTML:** Review before release. fixed: SW uses versioned cache `'task-v1'`. Install caches `task.html`. Activate deletes non-mat [Source excerpt F6](#imported-finding-excerpt-6) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **IndexedDB quota overflow requires manual recovery:** Review before release. fixed: Proactive quota monitoring via `navigator.storage.estimate()` before writes. At 80% usage [Source excerpt F7](#imported-finding-excerpt-7) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Service Worker unsupported on file://:** Review before release. Service Worker is removed from the v1 file:// delivery path. Offline on file:// works because ta [Source excerpt F9](#imported-finding-excerpt-9) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **CSP inline script hash has no build step:** Review before release. Removed: v1 ships inline JavaScript with no CSP hash placeholder and no build tool, so there is  [Source excerpt F11](#imported-finding-excerpt-11) (partial title/mitigation as supplied; verify the complete saved finding before implementation).

##### Previously marked open

- **localStorage fallback lacks transactions:** Review before release. Raised after revision; not yet handled. [Source excerpt F8](#imported-finding-excerpt-8) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Service Worker fails on file:// protocol:** Review before release. Same as R1/R7: SW is removed from v1; the plan no longer claims SW works on file:// in any brows [Source excerpt F10](#imported-finding-excerpt-10) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **IndexedDB disabled with no storage fallback:** Review before release. Same as R9: the localStorage fallback store means IndexedDB being disabled (private browsing or  [Source excerpt F12](#imported-finding-excerpt-12) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **Power loss corrupts IndexedDB:** Review before release. All writes use single IndexedDB transactions so they abort atomically on power loss. Recovery de [Source excerpt F13](#imported-finding-excerpt-13) (partial title/mitigation as supplied; verify the complete saved finding before implementation).
- **crypto.randomUUID() fails on file://:** Review before release. ID generation tries crypto.randomUUID(), then crypto.getRandomValues(), then a Math.random() + m [Source excerpt F14](#imported-finding-excerpt-14) (partial title/mitigation as supplied; verify the complete saved finding before implementation).

#### Imported finding excerpt 1

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"CSP blocks inline module script and prevents startup"},"handling":"fixed: CSP uses SHA-256 hash of inline module script (`script-src 'self' 'sha256-<HASH>'`). Hash","id":"F1","status":"fixed"}
````

#### Imported finding excerpt 2

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"File System Access API unavailable on file:// breaks backup/rest"},"handling":"fixed: Backup/restore dual-path: prefers File System Access API (`showSaveFilePicker`/`showOpenF","id":"F2","status":"fixed"}
````

#### Imported finding excerpt 3

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"Unsigned backups allow forged future timestamps to overwrite tas"},"handling":"fixed: Import rejects tasks with `updatedAt > Date.now()+3600000` (1h future tolerance) in Repla","id":"F3","status":"fixed"}
````

#### Imported finding excerpt 4

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"Replace import can wipe data before completion"},"handling":"fixed: Replace import uses single IndexedDB `readwrite` transaction: `store.clear()` then `bulkP","id":"F4","status":"fixed"}
````

#### Imported finding excerpt 5

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"Backup schema version inconsistency breaks migration"},"handling":"fixed: Backup format is versioned wrapper `{schemaVersion, exportedAt, tasks}`. Import detects: ","id":"F5","status":"fixed"}
````

#### Imported finding excerpt 6

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"Service Worker cache-first without versioning serves stale HTML"},"handling":"fixed: SW uses versioned cache `'task-v1'`. Install caches `task.html`. Activate deletes non-mat","id":"F6","status":"fixed"}
````

#### Imported finding excerpt 7

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"IndexedDB quota overflow requires manual recovery"},"handling":"fixed: Proactive quota monitoring via `navigator.storage.estimate()` before writes. At 80% usage","id":"F7","status":"fixed"}
````

#### Imported finding excerpt 8

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"localStorage fallback lacks transactions"},"handling":"Raised after revision; not yet handled.","id":"F8","status":"surviving"}
````

#### Imported finding excerpt 9

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"Service Worker unsupported on file://"},"handling":"Service Worker is removed from the v1 file:// delivery path. Offline on file:// works because ta","id":"F9","status":"fixed"}
````

#### Imported finding excerpt 10

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

Source code is retained in Run details.

#### Imported finding excerpt 11

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"CSP inline script hash has no build step"},"handling":"Removed: v1 ships inline JavaScript with no CSP hash placeholder and no build tool, so there is ","id":"F11","status":"fixed"}
````

#### Imported finding excerpt 12

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

Source code is retained in Run details.

#### Imported finding excerpt 13

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"Power loss corrupts IndexedDB"},"handling":"All writes use single IndexedDB transactions so they abort atomically on power loss. Recovery de","id":"F13","status":"surviving"}
````

#### Imported finding excerpt 14

Exact admitted excerpt; complete originals remain in the saved plan/finding ledger.

````markdown
{"detail":{"title":"crypto.randomUUID() fails on file://"},"handling":"ID generation tries crypto.randomUUID(), then crypto.getRandomValues(), then a Math.random() + m","id":"F14","status":"surviving"}
````

#### Single-source done items

- Add, edit, complete, search tasks offline, then reload to verify data persists.
- Attempt import of tasks with updatedAt beyond one hour; verify import rejects and data unchanged.
- Offline: add task, edit title/notes, toggle complete; write is immediate, strikethrough appears, item moves bottom, and reload preserves state.
- Export downloads a versioned JSON backup containing schemaVersion, exportedAt, and all tasks; choosing import restores the exact task set.
- Import is atomic: valid backup replaces all tasks in one transaction; bad schema or updatedAt more than one hour future is rejected with data intact.
- Inline module script starts on file:// under CSP sha256 hash with no build step or placeholder; no Service Worker is claimed for file://.
- User clicks +, enters title ≤200 chars, saves, new task appears at top of incomplete list
- User clicks task row, edits title, saves, task shows updated title and refreshed updatedAt
- User toggles checkbox, task immediately strikethrough and moves to bottom of list
- User clicks Import, selects backup file, chooses Replace, all tasks replaced atomically
- User selects Clear completed, backup exports automatically, then completed tasks removed
- User reloads page offline, all tasks persist from IndexedDB or localStorage fallback

#### Checks

- Every line maps to DoD: true
- Every DoD item served: false
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: Unrecorded acceptance check, Unrecorded acceptance check

#### Original request, dependency and review checks

Coverage incomplete: original request terms missing from requirements/tasks: backup, failure. Review before implementation.

#### PRD stage accounting

Accounted cost for this PRD stage at save: $0.00. Provider-reported: $0.00. Conservative estimates awaiting receipts: $0.00. Source: settled attempt ledger; excludes earlier chain stages. Unresolved receipts: 0.

#### Assembly disclosure and complete source trees

This specification was assembled without a judge merge. No judge consensus is claimed. The complete accepted source trees below preserve every original task, owner, precondition, risk, mapping and dependency, including any abbreviated index fields.

Source code is retained in Run details.

#### Provenance

- Retained source tasks 1: nano, ultra — Deterministically assembled from accepted saved tree nodes.
- Retained source tasks 2: ultra, super — Deterministically assembled from accepted saved tree nodes.

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-05
- **Session:** 01a245d9-fd91-7638-af55-82e6e3a65c2e

- **Contest ID:** `01a245fe-e98a-737d-8ad9-f09fda0b5c3a`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a245fe-e98a-737d-8ad9-f09fda0b5c3a`.


### Verbatim source


````markdown
{"detail":{"title":"IndexedDB disabled with no storage fallback"},"handling":"Same as R9: the localStorage fallback store means IndexedDB being disabled (private browsing or ","id":"F12","status":"surviving"}
````

````markdown
{"detail":{"title":"Service Worker fails on file:// protocol"},"handling":"Same as R1/R7: SW is removed from v1; the plan no longer claims SW works on file:// in any brows","id":"F10","status":"surviving"}
````

~~~json
[
  {
    "label": "T1",
    "tree": {
      "gapNote": "Earliest preconditions require design decisions and environment setup not yet started.",
      "nodes": [
        {
          "deliverable": "Single HTML file passing all acceptance tests D1-D5",
          "nodeId": "T1:N1",
          "ownerRole": "Dev",
          "parent": null,
          "precondition": "All features implemented, tested individually, and surviving risks documented",
          "risk": "Integration may reveal cross-feature bugs",
          "serves": [
            "D1",
            "D2",
            "D3",
            "D4",
            "D5"
          ]
        },
        {
          "deliverable": "Export/import module with versioned wrapper, dual-path file handling, future-timestamp rejection, atomic replace",
          "nodeId": "T1:N2",
          "ownerRole": "Dev",
          "parent": "T1:N1",
          "precondition": "Backup format defined, File System Access API availability detected",
          "risk": "File API unsupported on some browsers",
          "serves": [
            "D1"
          ]
        },
        {
          "deliverable": "localStorage fallback store with persistent banner, ~5MB cap warning, feature parity for add/edit/complete/search",
          "nodeId": "T1:N3",
          "ownerRole": "Dev",
          "parent": "T1:N1",
          "precondition": "IndexedDB detection logic ready, localStorage quota known",
          "risk": "localStorage lacks transactions (F8), risk of partial writes",
          "serves": [
            "D2",
            "D3"
          ]
        },
        {
          "deliverable": "IndexedDB store with tasks keyed by id, by-updated index, single-transaction writes, quota monitoring at 80%, power-loss atomicity",
          "nodeId": "T1:N4",
          "ownerRole": "Dev",
          "parent": "T1:N1",
          "precondition": "IndexedDB schema defined, quota estimate API available",
          "risk": "Quota overflow may still require manual recovery (F7)",
          "serves": [
            "D2",
            "D3"
          ]
        },
        {
          "deliverable": "ID generation trying crypto.randomUUID, crypto.getRandomValues, then Math.random+timestamp fallback; uniqueness verified offline",
          "nodeId": "T1:N5",
          "ownerRole": "Dev",
          "parent": "T1:N4",
          "precondition": "Crypto APIs availability checked",
          "risk": "Math.random fallback collision risk (F14)",
          "serves": [
            "D4"
          ]
        },
        {
          "deliverable": "Mobile-first UI: header, search, task list (virtualized ~50 rows), modals for add/edit with focus trap, checkbox toggle, menu with clear completed and about",
          "nodeId": "T1:N6",
          "ownerRole": "Dev",
          "parent": "T1:N1",
          "precondition": "Data model and storage APIs stable",
          "risk": "Virtualization complexity may cause rendering bugs",
          "serves": [
            "D1",
            "D2",
            "D3",
            "D5"
          ]
        },
        {
          "deliverable": "Debounced 150ms case-insensitive substring search on title and notes, clear restores full list",
          "nodeId": "T1:N7",
          "ownerRole": "Dev",
          "parent": "T1:N6",
          "precondition": "Task list rendering and data filtering hooks in place",
          "risk": "Search performance on large datasets",
          "serves": [
            "D5"
          ]
        },
        {
          "deliverable": "CSP policy with SHA-256 hash of inline module script, no build step, hash computed manually",
          "nodeId": "T1:N8",
          "ownerRole": "Dev",
          "parent": "T1:N1",
          "precondition": "Inline module script content finalized",
          "risk": "Hash mismatch if script changes without update",
          "serves": [
            "D1",
            "D2",
            "D3",
            "D4",
            "D5"
          ]
        },
        {
          "deliverable": "Verified offline operation on file:// without Service Worker; all features work via local storage",
          "nodeId": "T1:N9",
          "ownerRole": "QA",
          "parent": "T1:N1",
          "precondition": "Service Worker removed from v1, all assets in single HTML",
          "risk": "file:// caching behavior may vary across browsers",
          "serves": [
            "D2",
            "D3"
          ]
        },
        {
          "deliverable": "Limitations section in About modal: storage mode banner, ID fallback note, power-loss recovery deferred, no SW on file://",
          "nodeId": "T1:N10",
          "ownerRole": "PM",
          "parent": "T1:N1",
          "precondition": "Surviving findings (F8,F10,F12,F13,F14) documented",
          "risk": "Users may ignore banner warnings",
          "serves": [
            "D2"
          ]
        }
      ],
      "reachesToday": false,
      "todayAssumptions": [
        "Developer has basic HTML/JS/IndexedDB knowledge",
        "Target browsers support IndexedDB and localStorage",
        "File System Access API available in target browsers",
        "No build step required; manual CSP hash computation acceptable",
        "Single-person use case simplifies concurrency"
      ]
    }
  },
  {
    "label": "T2",
    "tree": {
      "gapNote": "Plan begins at project kickoff; no implementation exists today.",
      "nodes": [
        {
          "deliverable": "Fully verified task tracker passing all acceptance tests",
          "nodeId": "T2:N1",
          "ownerRole": "QA Lead",
          "parent": null,
          "precondition": "All features implemented, unit tested, and integrated",
          "risk": "Time pressure may skip edge-case verification",
          "serves": [
            "D1",
            "D2",
            "D3",
            "D4",
            "D5"
          ]
        },
        {
          "deliverable": "Export/import with versioned JSON wrapper and File System Access fallback",
          "nodeId": "T2:N2",
          "ownerRole": "Dev",
          "parent": "T2:N1",
          "precondition": "Task model and storage layer ready",
          "risk": "File System Access API unavailable on file:// (mitigated by data URI fallback)",
          "serves": [
            "D1"
          ]
        },
        {
          "deliverable": "localStorage fallback with banner warning when IndexedDB unavailable",
          "nodeId": "T2:N3",
          "ownerRole": "Dev",
          "parent": "T2:N1",
          "precondition": "IndexedDB storage module abstracted behind interface",
          "risk": "localStorage lacks transactions (F8), risk of partial writes on crash",
          "serves": [
            "D2"
          ]
        },
        {
          "deliverable": "All writes in single IndexedDB transactions for atomic durability",
          "nodeId": "T2:N4",
          "ownerRole": "Dev",
          "parent": "T2:N1",
          "precondition": "IndexedDB schema defined with tasks store and by-updated index",
          "risk": "Quota overflow mitigated by proactive estimate monitoring (F7 fixed)",
          "serves": [
            "D3"
          ]
        },
        {
          "deliverable": "Unique non-empty string IDs via crypto.randomUUID, getRandomValues, or Math.random+timestamp",
          "nodeId": "T2:N5",
          "ownerRole": "Dev",
          "parent": "T2:N1",
          "precondition": "Task creation flow defined",
          "risk": "crypto.randomUUID may fail on file:// (F14) but fallbacks cover",
          "serves": [
            "D4"
          ]
        },
        {
          "deliverable": "Debounced case-insensitive substring search on title and notes with clear restore",
          "nodeId": "T2:N6",
          "ownerRole": "Dev",
          "parent": "T2:N1",
          "precondition": "Task list rendering virtualized for performance",
          "risk": "Performance degradation with very large task lists",
          "serves": [
            "D5"
          ]
        }
      ],
      "reachesToday": false,
      "todayAssumptions": [
        "Single developer available for implementation",
        "Target browsers support IndexedDB, localStorage, and File System Access API",
        "No existing codebase; starting from scratch",
        "Application runs on file:// protocol without Service Worker",
        "Acceptance tests D1-D5 are the complete verification criteria"
      ]
    }
  },
  {
    "label": "T3",
    "tree": {
      "gapNote": "today date not provided; backward chain cannot be confirmed to reach today. Leaves are open requirements awaiting today alignment. Merged surviving findings into risks/open nodes: F8 (localStorage no transactions), F10 (no Service Worker on file://), F12 (IndexedDB disabled), F13 (power-loss corruption), F14 (crypto.randomUUID may fail on file://). Original request baseline preserved with all surviving findings integrated as requirements/risks/open questions; fixed findings retained without replacing the build. Reach D1-D5 test coverage: D1 export schema, D2 IndexedDB-disabled localStorage fallback, D3 power-loss persistence, D4 offline unique IDs, D5 search substring match/clear restore. Core capabilities covered: add/edit/complete/search, offline-first, versioned export/import, single-file file:// delivery, CSP hash inline script, quota monitoring, future-timestamp rejection, atomic IndexedDB writes. Implementation plan retained: single HTML file, mobile-first column, virtualized ~50-row rendering, modals with focus trap/Esc, no deferred features (tags, due dates, projects, subtasks, recurrence, rich text, cloud sync, PWA install, Service Worker for file://, CSP hash policy). P1 remains highest business value; P2 depends on P1 land; P3 unblocks P2 file:// workflow; P4/P5 are hardening to schedule after P1-P3. Deprecation readiness: F8/F12 shared adapter with quarantine; F13 integrity+rebuild on open; F14 collision log; F10 documented file:// offline model. Deprecation contingency owners and sign-off criteria specified per area. All nodes serve at least one frozen DoD ID (D1-D5); no cycles or unknown parents; depth max 3.",
      "nodes": [
        {
          "deliverable": "Release candidate single-file tracker: add/edit/complete/search, IndexedDB plus localStorage, versioned export/import; D1-D5 green.",
          "nodeId": "T3:N1",
          "ownerRole": "lead",
          "parent": null,
          "precondition": "Storage, ID, search, import/export and power-loss nodes complete.",
          "risk": "Residual localStorage transaction and file:// gaps accepted; verify before release.",
          "serves": [
            "D1",
            "D2",
            "D3",
            "D4",
            "D5"
          ]
        },
        {
          "deliverable": "Versioned export/import passes D1 and rejects future timestamps (F3).",
          "nodeId": "T3:N2",
          "ownerRole": "dev",
          "parent": "T3:N1",
          "precondition": "Backup wrapper schema defined; import validation coded.",
          "risk": "Schema version mismatch could break migration (F5 mitigated).",
          "serves": [
            "D1"
          ]
        },
        {
          "deliverable": "IndexedDB primary plus localStorage fallback passes D2/D3 with quota monitoring.",
          "nodeId": "T3:N3",
          "ownerRole": "dev",
          "parent": "T3:N1",
          "precondition": "Storage abstraction and quota check implemented.",
          "risk": "localStorage lacks transactions; power-loss atomicity only for IndexedDB (F8, F13).",
          "serves": [
            "D2",
            "D3"
          ]
        },
        {
          "deliverable": "Offline unique ID generation fallback chain passes D4.",
          "nodeId": "T3:N4",
          "ownerRole": "dev",
          "parent": "T3:N1",
          "precondition": "ID fallback chain coded in single HTML file.",
          "risk": "crypto.randomUUID() may fail on file://; weaker fallbacks risk collisions (F14).",
          "serves": [
            "D4"
          ]
        },
        {
          "deliverable": "Debounced case-insensitive search over title and notes passes D5.",
          "nodeId": "T3:N5",
          "ownerRole": "dev",
          "parent": "T3:N1",
          "precondition": "Task list rendering and search input wired.",
          "risk": "Search must re-filter from live data after edits to avoid stale results.",
          "serves": [
            "D5"
          ]
        },
        {
          "deliverable": "Open requirement F8: add localStorage write-ahead log or rebuild-on-load with verification.",
          "nodeId": "T3:N6",
          "ownerRole": "dev",
          "parent": "T3:N3",
          "precondition": "localStorage fallback in place.",
          "risk": "Partial localStorage writes can corrupt task set without rollback (F8 unresolved).",
          "serves": [
            "D2",
            "D3"
          ]
        },
        {
          "deliverable": "Open requirement F13: add IndexedDB integrity check and rebuild path on open.",
          "nodeId": "T3:N7",
          "ownerRole": "dev",
          "parent": "T3:N3",
          "precondition": "IndexedDB atomic write transactions exist.",
          "risk": "Corrupted IndexedDB may block app start; no repair path defined (F13 unresolved).",
          "serves": [
            "D3"
          ]
        },
        {
          "deliverable": "Open requirement F14: log file:// ID fallback usage and collision rate.",
          "nodeId": "T3:N8",
          "ownerRole": "dev",
          "parent": "T3:N4",
          "precondition": "ID fallback chain implemented.",
          "risk": "Weaker ID fallbacks increase collision probability offline (F14 unresolved).",
          "serves": [
            "D4"
          ]
        },
        {
          "deliverable": "Open requirement F10: document that no Service Worker runs on file://; offline relies on single HTML file.",
          "nodeId": "T3:N9",
          "ownerRole": "dev",
          "parent": "T3:N1",
          "precondition": "Service Worker removed from file:// delivery path.",
          "risk": "No cache versioning; offline depends entirely on file persistence (F10 unresolved).",
          "serves": [
            "D2"
          ]
        }
      ],
      "reachesToday": false,
      "todayAssumptions": [
        "Single HTML file can be opened directly in a modern browser.",
        "Browser supports IndexedDB or localStorage at file:// origin.",
        "SubtleCrypto or getRandomValues available for ID generation.",
        "Tester can simulate IndexedDB disabled and abrupt app close.",
        "QA can execute D1-D5 acceptance tests against the release candidate."
      ]
    }
  }
]
~~~
