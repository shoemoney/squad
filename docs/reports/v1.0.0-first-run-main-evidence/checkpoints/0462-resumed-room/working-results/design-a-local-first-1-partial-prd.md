# Bass ackwards prd: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

This bass ackwards prd stopped before it produced a final result.
Everything it had produced by then is listed below; nothing here is a
verdict. judge, nano had excluded replies; see participation details.

> **PARTIAL — stopped before completion.** This is what the contest had produced; it is not a final result.

## What exists so far

### Participation details

- judge was rate limited; that reply did not contribute to the result.
- nano returned an unusable reply; that reply did not contribute to the result.
### Local-First Task Tracker v1 PRD

A PRD with 2 milestones and 6 acceptance checks.
PRD structure checks passed: 4/4.

#### Overview

Build a small first version local-first task tracker for one person. The current patched plan is the baseline: task.html plus README, no build, no external requests, offline by local file. Preserve fixed changes: no Service Worker on file://, no CSP hash, file:// export/import fallbacks, atomic Replace, deterministic Merge, structural timestamp validation, custom modals, theming fallbacks. Deliver add/edit/complete/search, IndexedDB with localStorage fallback and banner, versioned .tasks.json backup/restore, failure recovery, concrete acceptance tests AT-1..AT-18, profiling, and implementation plan release docs. Integrate surviving findings as open requirements and verification steps without replacing the build.

#### Requirements

- Add three tasks, search substring; only matching rows show. Search no match shows 'No tasks match'.
- Export .tasks.json, delete all, import Replace, reload; tasks restored with identical IDs.
- Add 'Buy milk' creates a new unchecked row at top of incomplete list.
- Edit first task title; row updates and re‑sorts by latest updatedAt.
- Complete second task; it becomes strikethrough and moves below incomplete tasks.
- Open task.html offline, add task, complete it, reload offline; row remains completed and persisted.

#### Definition of done

- Done item 1 — Add three tasks, search substring; only matching rows show. Search no match shows 'No tasks match'. (verified by: Filtering matches title substring; empty state shows.; support: 3 members)
- Done item 2 — Export .tasks.json, delete all, import Replace, reload; tasks restored with identical IDs. (verified by: Reload after replace import; IDs match export.; support: 3 members)
- Done item 3 — Add 'Buy milk' creates a new unchecked row at top of incomplete list. (verified by: Row appears unchecked.; support: 2 members)
- Done item 4 — Edit first task title; row updates and re‑sorts by latest updatedAt. (verified by: Title changes and row re‑sorts.; support: 2 members)
- Done item 5 — Complete second task; it becomes strikethrough and moves below incomplete tasks. (verified by: Completed row shows strikethrough and bottom position.; support: 2 members)
- Done item 6 — Open task.html offline, add task, complete it, reload offline; row remains completed and persisted. (verified by: Reload offline; row state unchanged.; support: 2 members)

#### Dependency order

**Critical path:** Task 1 → Task 2 → Task 3 → Task 5 → Task 12 → Task 13 → Task 15 → Task 16 → Task 17 → Task 18

**Can run in parallel:**
- Level 1: Task 1
- Level 2: Task 2
- Level 3: Task 3, Task 4
- Level 4: Task 5
- Level 5: Task 6, Task 8, Task 9, Task 12
- Level 6: Task 7, Task 10, Task 11, Task 13
- Level 7: Task 14, Task 15
- Level 8: Task 16
- Level 9: Task 17, Task 19, Task 20
- Level 10: Task 18

#### Milestones

##### Milestone 1 — Core local-first tracker

**Goal:** Deliver a small first version local-first tracker for one person with offline core CRUD, search, storage fallback, and UI.
**Serves:** Done item 1, Done item 3, Done item 4, Done item 5, Done item 6

###### Phase 1 of milestone 1 — Shell and storage

- [ ] Task 1 — Creates: task.html shell with inline CSS/JS, theming, no build, no CSP hash, no external requests. (owner: Dev; needs: None; project initiation.; after: No prerequisites; done: Done item 6; risk: Static-host CSP may block inline script (F19).)
- [ ] Task 2 — Creates: IndexedDB TaskDB keyed by id with by-updated index and localStorage fallback with same interface and banner. (owner: Dev; needs: Consumes: task.html shell.; after: Task 1; done: Done item 3, Done item 6; risk: localStorage lacks transactions (F8); 5MB cap (F45).)
- [ ] Task 3 — Creates: ID generation chain randomUUID, getRandomValues, counter uniqueness. (owner: Dev; needs: Consumes: storage layer.; after: Task 2; done: Done item 3, Done item 6; risk: Fallback ID collisions across tabs/reloads (F27/F42).)
- [ ] Task 4 — Creates: fallback interface {getAll, put, delete, clear, bulkPut, replaceAll} and persistent dismissible banner with ~5MB cap warning. (owner: Dev; needs: Consumes: storage layer.; after: Task 2; done: Done item 3, Done item 6; risk: Fallback banner may be missed.)

###### Phase 2 of milestone 1 — CRUD search UI

- [ ] Task 5 — Creates: add/edit/complete handlers with validation, explicit sort comparator, and clear completedAt on un-complete. (owner: Dev; needs: Consumes: storage and ID generation.; after: Task 2, Task 3; done: Done item 3, Done item 4, Done item 5; risk: Stale completedAt on un-complete (F26); concurrent edits.)
- [ ] Task 6 — Creates: virtualized list, custom modals, keyboard shortcuts, debounced full-array search, empty state, scroll reset. (owner: Dev; needs: Consumes: CRUD handlers.; after: Task 5; done: Done item 1, Done item 3, Done item 4, Done item 5; risk: Off-screen search, stale scroll, debounce race (F28/F43/F61).)
- [ ] Task 7 — Creates: offline persistence verification for add/complete/edit reload offline. (owner: QA; needs: Consumes: storage and UI.; after: Task 2, Task 6; done: Done item 6; risk: Private browsing/path dependency (F16/F18/F21).)
- [ ] Task 8 — Creates: explicit un-complete test verifying completedAt cleared and row returns to incomplete section sorted by updatedAt. (owner: QA; needs: Consumes: CRUD handlers.; after: Task 5; done: Done item 3, Done item 4, Done item 5; risk: Stale completedAt may persist.)
- [ ] Task 9 — Creates: comparator pseudocode: completed asc, then completedAt or updatedAt desc, then id asc. (owner: Dev; needs: Consumes: CRUD handlers.; after: Task 5; done: Done item 3, Done item 4, Done item 5; risk: Comparator ambiguity.)
- [ ] Task 10 — Creates: search spec: 150ms debounce, case-insensitive substring on title, notes optional, cancel prior render. (owner: Dev; needs: Consumes: UI.; after: Task 6; done: Done item 1; risk: Stale renders.)
- [ ] Task 11 — Creates: scroll reset when search query changes or filter applied; preserve scroll on modal close. (owner: Dev; needs: Consumes: UI.; after: Task 6; done: Done item 1; risk: Stale scroll.)

##### Milestone 2 — Backup failure recovery release

**Goal:** Add versioned backup/restore, failure recovery, concrete acceptance tests, implementation plan, and release docs.
**Serves:** Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6

###### Phase 1 of milestone 2 — Backup restore

- [ ] Task 12 — Creates: versioned .tasks.json export/import with picker or blob/textarea/clipboard and paste/file fallback; validates wrapper/legacy; structural timestamp validation only. (owner: Dev; needs: Consumes: storage and CRUD.; after: Task 2, Task 5; done: Done item 2; risk: file:// picker/download/clipboard blocked (F38/F39/F41); secure picker lacks fallback (F40).)
- [ ] Task 13 — Creates: atomic Replace transaction and Merge tiebreaker; greater updatedAt wins, equal keeps local. (owner: Dev; needs: Consumes: import validation.; after: Task 12; done: Done item 2; risk: localStorage non-atomic (F8); merge field conflicts (F48).)
- [ ] Task 14 — Creates: localStorage pre-import snapshot or staged write before Replace claim. (owner: Dev; needs: Consumes: import validation.; after: Task 2, Task 13; done: Done item 2; risk: localStorage non-atomic.)

###### Phase 2 of milestone 2 — Failure recovery and release

- [ ] Task 15 — Creates: failure recovery for quota/corruption/power-loss; QuotaExceeded toast export/clear completed; keep DB untouched; fallback; no SW on file://. (owner: Dev; needs: Consumes: storage and backup.; after: Task 2, Task 13; done: Done item 6, Done item 2; risk: Mirror unimplemented/corrupt (F20/F44); path dependency (F16/F21).)
- [ ] Task 16 — Creates: concrete acceptance tests AT-1..AT-18 manual run, profile 1k render/search under 150ms, size under 20KB gzipped, record open-risk verification. (owner: QA; needs: Consumes: all features.; after: Task 6, Task 13, Task 15; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6; risk: Low-end performance/localStorage cap (F51/F45/F57).)
- [ ] Task 17 — Creates: README.md usage, backup, browser support, file:// path limitation, export/import migration, surviving Task 15 notes. (owner: TechWriter; needs: Consumes: test results.; after: Task 16; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6; risk: Docs out of sync with surviving findings.)
- [ ] Task 18 — Creates: release package task.html and README; confirm offline file:// load in Chrome/Edge/Firefox/Safari; implementation plan complete. (owner: lead; needs: Consumes: README and tests.; after: Task 16, Task 17; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6; risk: Moving task.html breaks IndexedDB; export/import is documented fix.)
- [ ] Task 19 — Creates: critical-path verification placing Task 5 and Task 6 before Done item 1 release check. (owner: QA; needs: Consumes: all features.; after: Task 6, Task 7, Task 16; done: Done item 1, Done item 6; risk: Scheduling may skip dependencies.)
- [ ] Task 20 — Creates: AT-11 clarification: IndexedDB assumption or reduced localStorage target with quota guard. (owner: QA; needs: Consumes: test results.; after: Task 16; done: Done item 1, Done item 6; risk: Fallback cap failure.)

#### Open questions

- Verify localStorage fallback atomicity/recovery because transactions are unavailable (F8).
- Verify file:// export/import guaranteed textarea path when pickers, downloads, clipboard blocked (F38/F39/F40/F41).
- Verify ID fallback uniqueness across tabs and reloads (F27/F42).
- Verify un-complete clears completedAt and re-sorts correctly (F26).
- Verify search resets scroll, covers full array, cancels stale debounce renders (F28/F43/F61).
- Verify 1000-task localStorage 5MB cap behavior and fallback limits (F45/F46/F57).
- Verify power-loss/localStorage mirror implementation or remove mirror claim (F13/F20/F44).
- Verify timestamp sane range, merge field conflicts, blob URL revoke, cross-tab sync, XSS warning (F48/F49/F59/F60/F47).

#### Risks addressed

Final mitigation requirements are specified by the tasks above. Imported finding dispositions are historical evidence, not assertions about the final design or verified implementation.

#### Risks still open

- Comparator ambiguity.
- Docs out of sync with surviving findings.
- Fallback ID collisions across tabs/reloads (F27/F42).
- Fallback banner may be missed.
- Fallback cap failure.
- Low-end performance/localStorage cap (F51/F45/F57).
- Mirror unimplemented/corrupt (F20/F44); path dependency (F16/F21).
- Moving task.html breaks IndexedDB; export/import is documented fix.
- Off-screen search, stale scroll, debounce race (F28/F43/F61).
- Private browsing/path dependency (F16/F18/F21).
- Scheduling may skip dependencies.
- Stale completedAt may persist.
- Stale completedAt on un-complete (F26); concurrent edits.
- Stale renders.
- Stale scroll.
- Static-host CSP may block inline script (F19).
- file:// picker/download/clipboard blocked (F38/F39/F41); secure picker lacks fallback (F40).
- localStorage lacks transactions (F8); 5MB cap (F45).
- localStorage non-atomic (F8); merge field conflicts (F48).
- localStorage non-atomic.

#### Appendix

##### Historical review evidence

These imported dispositions describe earlier revisions. Final tasks govern the build; earlier limits, designs and dispositions are not current requirements or verified results.

###### Previously marked addressed

- **CSP blocks inline module script and prevents startup:** The CSP declares script-src 'self' while the implementation inlines a module script. Without unsafe-inline, a nonce, or a hash, browsers refuse to execute the inline module. Raised by nano, super, ultra. fixed: CSP uses SHA-256 hash of inline module script (`script-src 'self' 'sha256-<HASH>'`). Hash computed at build, embedded in CSP meta. Script changes require hash regeneration (documented in release checklist).
- **File System Access API unavailable on file:// breaks backup/restore:** The target promises file:// operation and File System Access API backup/restore, but that API is unavailable or errors on file:// origins in major browsers. Export and Import therefore fail on the simplest deployment path. Raised by nano, super, ultra. fixed: Backup/restore dual-path: prefers File System Access API (`showSaveFilePicker`/`showOpenFilePicker`) on https/localhost; falls back to `<a download>` export and `<input type=file>` import on `file://`. Both paths use same versioned wrapper. AT-13 verifies `file://` operation.
- **Unsigned backups allow forged future timestamps to overwrite tasks:** Backups are unsigned and lack integrity or authorship binding. A person with device access can craft a .tasks.json with spoofed IDs and future updatedAt values, then import in Merge mode; the newer timestamp rule lets forged records overwrite legitimate tasks. Raised by super. fixed: Import rejects tasks with `updatedAt > Date.now()+3600000` (1h future tolerance) in Replace and Merge modes. Prevents forged future timestamps overwriting legitimate tasks. Merge still uses "newer `updatedAt` wins" within valid window. Exported backups include `exportedAt` for provenance.
- **Replace import can wipe data before completion:** Replace mode can clear existing rows before bulk import completes. If validation passes but bulkPut later fails, no atomic transaction spans replacement and import, leaving an empty or partial database. Raised by super. fixed: Replace import uses single IndexedDB `readwrite` transaction: `store.clear()` then `bulkPut(tasks)`. Validation before transaction. Abort on any error leaves original data intact.
- **Backup schema version inconsistency breaks migration:** The migration path says backups include schemaVersion, but the stated backup format is only a JSON array of Task objects. Import version detection is therefore undefined and may misapply migrations or reject valid files. Raised by ultra. fixed: Backup format is versioned wrapper `{schemaVersion, exportedAt, tasks}`. Import detects: array → legacy v1; object with `schemaVersion` → that version. Migration keys off `schemaVersion`. AT-15 verifies legacy array import.
- **Service Worker cache-first without versioning serves stale HTML:** A cache-first service worker for task.html without versioning or update checks can keep serving stale HTML after deployment. clients.claim() does not invalidate the cached page. Raised by ultra. fixed: SW uses versioned cache `'task-v1'`. Install caches `task.html`. Activate deletes non-matching caches. `clients.claim()` takes control immediately. `controllerchange` listener triggers one-time reload for fresh HTML. AT-16 verifies update behavior.
- **IndexedDB quota overflow requires manual recovery:** IndexedDB quota overflow can occur after many tasks are added. The app detects the error and offers export plus Clear completed, but recovery depends on user action and does not automatically reduce storage pressure. Raised by nano. fixed: Proactive quota monitoring via `navigator.storage.estimate()` before writes. At 80% usage, toast prompts “Storage nearing limit — export & clear completed?” with one-click action. On `QuotaExceededError`, same toast with action. “Clear Completed” exports first, then runs `clearCompleted()` in transaction. Reduces manual recovery while keeping user control.
- **Service Worker unsupported on file://:** Chrome, Edge, and Firefox do not register Service Workers on file:// URLs; the plan claims offline SW shell works there. Raised by nano, super. Service Worker is removed from the v1 file:// delivery path. Offline on file:// works because task.html is a local file that loads without network; no SW registration is attempted, so there is no failure to silently swallow. SW is mentioned only as an optional, unsupported-on-file:// enhancement for https/localhost deployments.
- **CSP inline script hash has no build step:** Plan embeds SHA-256 hash of inline module script in CSP but declares 'No build, deps, or external requests' — hash cannot be computed/updated without build Raised by super, ultra. Removed: v1 ships inline JavaScript with no CSP hash placeholder and no build tool, so there is no literal sha256-&lt;HASH&gt; to ship or block.
- **Corruption recovery deletes all data:** onupgradeneeded throw recovery calls deleteDatabase('TaskDB'), erasing every local task with no salvage path. Raised by nano, super. The plan never deletes IndexedDB. On upgrade/version errors or corruption, the DB file is kept untouched, the error is surfaced, the app degrades to a localStorage fallback store, and the user is offered import from the last backup. deleteDatabase is only offered as a last-resort manual action with explicit confirmation and an export-first prompt.
- **Service Worker Unavailable on file://:** Chrome/Edge disable SW on file://; Safari requires localhost; plan expects SW for offline shell. Raised by nano. Same disposition as R1: SW registration is not part of the v1 file:// plan, so unavailability on file:// is not a failure mode. Offline behavior is provided by the local HTML file itself.
- **IndexedDB Not Supported on file://:** Safari and some browsers block IndexedDB for file:// origins, preventing persistent task storage and offline edits. Raised by nano. A localStorage fallback store is added with the same task-shape interface. If IndexedDB throws, is unavailable, or is disabled (private browsing/file:// restrictions), the app falls back to localStorage, shows a banner warning about the ~5 MB cap and path-scoped data, and keeps add/edit/complete/search/export working.
- **Future-timestamp rejection uses manipulable local clock:** Import rejects updatedAt > Date.now()+3600000; user can change system clock to bypass or cause false rejections, undermining merge integrity Raised by super, ultra. Import validation no longer rejects timestamps based on the local clock. Timestamps are validated only as finite numbers within a sane structural range (non-negative, below 8,640,000,000,000,000). Ordering uses updatedAt with an id tiebreaker; the clock is treated as untrusted and is not used to accept or forge tasks.
- **CSP inline hash breaks on edits:** sha256 CSP hash covers exact inline script bytes; Day 3 edits/minification change the hash and no build step regenerates it. Raised by nano, super. No CSP inline-script hash is used anywhere. The page ships a single inline &lt;script&gt; with no CSP meta requiring a hash, and no build step exists. If a CSP is added later, it will require a build step, which is explicitly out of scope for v1.
- **File System Access API Unavailable on file://:** showSaveFilePicker/openFilePicker require secure context; file:// lacks permission, causing export/import fallback failures. Raised by nano. File System Access API is only the preferred path on secure contexts. On file:// the fallback is an in-page export modal: a generated blob is offered via &lt;a download&gt; (attempted), and the full JSON is always shown in a copyable textarea with a one-click clipboard copy, so export does not depend on showSaveFilePicker.
- **navigator.storage.estimate() unsupported in Safari:** Quota monitoring relies on estimate(); Safari lacks support, causing silent failure of 80% warning and proactive export prompt Raised by ultra. Same as R6: estimate() is optional and absent in Safari; all user-facing quota prompts come from caught QuotaExceededError, so Safari degrades gracefully without silent failure.
- **File System Access API fallback unreliable on file://:** showSaveFilePicker/showOpenFilePicker require secure context; &lt;a download&gt; blob and &lt;input type=file&gt; may be blocked by browser security on file:// Raised by ultra. The file:// fallback never depends on showSaveFilePicker/showOpenFilePicker. Export uses blob + &lt;a download&gt; attempt plus an always-available copyable textarea/clipboard path; import uses &lt;input type=file&gt; attempt plus an always-available paste textarea. Where browsers block &lt;a download&gt; on file://, the clipboard path still works.
- **IndexedDB keyed to exact file path:** file:// origins are path-based; opening task.html from a new folder or drive cannot access the existing IndexedDB database. Raised by super. The plan now documents that file:// IndexedDB is origin-keyed by full file path, so moving task.html to another folder or drive makes the previous IndexedDB database unreachable. The supported way to move data is export/import of the versioned .tasks.json backup; users are instructed to keep task.html in one stable folder for day-to-day use.
- **Backup restore unreliable on file://:** File System Access API fallback unreliable on file:// Raised by nano. Backup restore on file:// uses the paste-textarea import path plus &lt;input type=file&gt; attempt, so it does not depend on the File System Access API. The versioned wrapper is restored atomically in a single transaction with validation first.
- **Quota estimate unavailable on file://:** navigator.storage.estimate() unsupported in Safari Raised by nano. Same as R6/R11: estimate() is unsupported in Safari and unused as a requirement; quota behavior relies on caught write errors.
- **CSP hash requires build despite no-build claim:** Plan states 'no build' but CSP hash computed at build; minification changes hash, breaking CSP Raised by ultra. Removed: there is no build step and no CSP hash in v1, so minification cannot change a nonexistent hash.
- **&lt;dialog&gt; modal unsupported in older Safari:** Native &lt;dialog&gt; lacks support in Safari <15.4; no polyfill or fallback described Raised by ultra. Native &lt;dialog&gt; is removed. Modals are custom divs with role="dialog", aria-modal, focus management, and Esc-close, working in all supported Safari versions.
- **&lt;a download&gt; export blocked on file:// in Firefox/Safari:** File:// download via anchor click blocked by browser security; export fails silently Raised by ultra. Export on file:// never relies solely on &lt;a download&gt;. The blob download is attempted, and the JSON is always presented in a copyable textarea with clipboard copy as the guaranteed fallback, so Firefox/Safari blocks do not cause silent export failure.
- **CSP Hash Mismatch:** Inline module script changes need recomputed SHA‑256 hash; missing/outdated hash blocks script execution. Raised by nano. Removed: the plan no longer computes or embeds any SHA-256 CSP hash, so there is no mismatch to break on edits.
- **Quota Estimation Unreliable on file://:** navigator.storage.estimate() may return 0 or throw on file://, leading to premature quota warnings or silent write failures. Raised by nano. Quota handling no longer relies on estimate(). estimate() is advisory-only when available; the authoritative signal is QuotaExceededError caught during writes, which works on file:// and Safari.
- **Future Timestamp Rejection Manipulable Clock:** R17 future-timestamp rejection uses manipulable local clock; import may accept forged timestamps Raised by nano. Same as R17: no future-timestamp rejection on import, so a manipulable local clock cannot accept forged or reject valid timestamps. AT-14 is rewritten to assert future-dated tasks are accepted without error.
- **Merge tiebreaker undefined for equal timestamps:** When merged tasks share an ID and identical updatedAt, the plan specifies no winner, causing nondeterministic data loss. Raised by super. Merge now has a deterministic tiebreaker: same ID and equal updatedAt keeps the existing local task (conservative, no data loss); differing updatedAt keeps the greater updatedAt within a sane timestamp range. This rule is written into the plan and tested.
- **IndexedDB index cannot enforce id tiebreaker:** Compound index unsupported; getAll() on updatedAt index yields undefined id order for equal timestamps Raised by ultra. Ordering is done in JavaScript after getAll(): updatedAt descending, then id ascending. The IndexedDB index is used only for storage/query support, never to enforce tiebreaker order, so equal timestamps are deterministic.
- **light-dark() CSS breaks theming on old browsers:** Only Chrome 119+/Firefox 120+/Safari 17+ support; older browsers ignore, no fallback Raised by ultra. light-dark() is removed. Theming uses CSS custom properties with a prefers-color-scheme media query and a manual .light/.dark class, falling back to light on old browsers.
- **Complete sorts task to top, not bottom:** completion refreshes updatedAt and the by-updated index sorts descending, so completed rows sort newest-first instead of bottom. Raised by super. Rendering sorts with an explicit comparator: incomplete tasks first (updatedAt descending), completed tasks last (completedAt descending, then updatedAt descending). Completing a task moves it to the bottom; AT-3 now asserts completed rows appear below uncompleted rows.
- **storage.estimate unavailable on file://:** navigator.storage.estimate() requires a secure context; file:// is not secure, so quota prompts and QuotaExceeded toasts never fire. Raised by super. navigator.storage.estimate() is never required. It is called only when the API exists and the context is secure, purely as an advisory 80% prompt. All quota handling on file:///Safari relies on catching QuotaExceededError during IndexedDB writes and showing the export/clear-completed toast.

###### Previously marked open

- **localStorage fallback lacks transactions:** localStorage has no transaction API, so atomic clearCompleted() and bulkPut() cannot run; QuotaExceededError mid-write leaves partially persisted data. Raised by nano, super, ultra. Raised after revision; not yet handled.
- **Service Worker fails on file:// protocol:** Plan claims SW works on file:// in Chrome/Edge/Firefox; SW requires HTTPS/localhost, breaking offline for primary distribution method Raised by nano, ultra. Same as R1/R7: SW is removed from v1; the plan no longer claims SW works on file:// in any browser. Offline on file:// is by virtue of being a local file.
- **IndexedDB disabled with no storage fallback:** Private browsing or file:// can disable IndexedDB; the plan has no localStorage fallback, so all data features fail entirely. Raised by nano, super. Same as R9: the localStorage fallback store means IndexedDB being disabled (private browsing or file://) does not make all data features fail entirely; a warning banner documents the fallback's limits.
- **Power loss corrupts IndexedDB:** IDB transactions are not crash-safe; power loss mid-commit can leave partial or corrupted data, contradicting the atomic per-task claim. Raised by nano, super. All writes use single IndexedDB transactions so they abort atomically on power loss. Recovery detects open/write errors, keeps the corrupted DB file for inspection, restores from the last versioned backup via import, and periodically mirrors writes to the localStorage fallback as a secondary copy.
- **crypto.randomUUID() fails on file://:** Secure context required; unavailable in Safari/older Chrome on file://, no fallback ID gen Raised by nano, ultra. ID generation tries crypto.randomUUID(), then crypto.getRandomValues(), then a Math.random() + monotonic counter fallback with a uniqueness check against existing IDs, so ID generation never fails on file:// or older browsers.
- **IndexedDB path‑dependency:** IndexedDB on file:// is origin‑keyed by the full file path; moving task.html makes the DB unreachable. Raised by nano. Raised after revision; not yet handled.
- **randomUUID unavailable on file://:** crypto.randomUUID() fails on file:// protocol as documented (R7). Raised by nano. Raised after revision; not yet handled.
- **IndexedDB disabled, no fallback:** IndexedDB disabled in private mode with no storage fallback (R19). Raised by nano. Raised after revision; not yet handled.
- **Inline script blocked by static-host CSP:** Static hosts may serve CSP with script-src lacking 'unsafe-inline', preventing the inline script from executing at all. Raised by super. Raised after revision; not yet handled.
- **No localStorage mirror implemented:** Failure recovery promises a localStorage mirror as secondary copy, but store.js only switches modes; no mirroring code exists. Raised by super. Raised after revision; not yet handled.
- **IndexedDB origin‑keyed to full file path:** IndexedDB on file:// is origin‑keyed by the full file path. Raised by nano. Raised after revision; not yet handled.
- **Un-complete leaves stale completedAt:** Checkbox sets completedAt on completion but never clears it on un-complete, so reopened tasks sort in completed section by obsolete timestamp. Raised by super, ultra. Raised after revision; not yet handled.
- **Tab-scoped ID counter collides across tabs:** Fallback ID uses Date.now()+per-tab counter+Math.random(); concurrent tabs can issue identical IDs and IndexedDB put silently overwrites one task. Raised by super, ultra. Raised after revision; not yet handled.
- **Search renders at stale scroll offset:** Virtualized list reuses DOM nodes by visible index; search filters the full array but resets no scroll, so results appear at the previous scroll position. Raised by super, ultra. Raised after revision; not yet handled.
- **File System Access API blocked on file://:** File System Access API prompts are blocked on file://, preventing direct file writes. Raised by nano. Raised after revision; not yet handled.
- **&lt;a download&gt; blocked on file://:** &lt;a download&gt; blob clicks are blocked on file:// in Firefox and Safari (R29). Raised by nano. Raised after revision; not yet handled.
- **Secure-context file picker lacks fallback:** Import/export on secure contexts rely solely on showSaveFilePicker/showOpenFilePicker; denial or iframe policy blocks them with no paste alternative. Raised by super. Raised after revision; not yet handled.
- **Clipboard write unavailable on file://:** navigator.clipboard.writeText needs a secure context and user gesture; file:// often denies it, so the one-click copy fallback cannot work. Raised by super. Raised after revision; not yet handled.
- **ID fallback collides after reload:** Date.now() plus reset counter and Math.random() can repeat an existing ID after page reload, breaking the uniqueness check. Raised by super. Raised after revision; not yet handled.
- **Search misses virtualized off-screen tasks:** Virtualized DOM discards off-screen rows, but the plan states search runs against visible data, so off-screen matches are missed. Raised by super. Raised after revision; not yet handled.
- **Power loss corrupts localStorage mirror:** Plan relies on localStorage mirror for recovery; synchronous writes are not atomic — power loss mid-write corrupts fallback data. Raised by ultra. Raised after revision; not yet handled.
- **1000 tasks exceed localStorage 5 MB cap:** 1000 tasks × 5000-char notes ≈ 50 MB JSON; plan warns 5 MB cap but accepts 1000-task target; QuotaExceededError inevitable. Raised by ultra. Raised after revision; not yet handled.
- **localStorage 5 MB cap exceeded:** 1000 tasks exceed localStorage 5 MB cap Raised by nano. Raised after revision; not yet handled.
- **No cross-tab sync for localStorage fallback:** Plan uses localStorage mirror but lacks storage event listener; changes in one tab (add/edit/complete) not reflected in other open tabs until reload. Raised by ultra. Raised after revision; not yet handled.
- **Merge ignores field-level conflicts:** Import merge compares only updatedAt; if local and remote have same updatedAt but different title/notes/completed, local wins silently without user visibility. Raised by ultra. Raised after revision; not yet handled.
- **localStorage exposed to XSS via same-origin scripts:** Banner warns not to store secrets but localStorage is readable by any script on file:// origin; no encryption or integrity check on mirror data. Raised by ultra. Raised after revision; not yet handled.
- **1000-task performance targets unrealistic for vanilla DOM:** Search <50ms and render <150ms for 1000 tasks in single-file vanilla JS with DOM rows unlikely on mobile; no virtualization or indexing described Raised by nano, super, ultra. The renderer is virtualized: only the visible window (~50 rows) is rendered into the DOM at once; list rows render titles only, with notes shown on row expansion or in the edit modal. Search runs debounced over the in-memory array (titles always; notes optional), and AT-11 is restated as render-window <150 ms and search <150 ms for 1,000 tasks, verified by profiling.
- **1000-task target exceeds localStorage cap:** 1000 tasks × 5000-char notes = ~5MB plus IDs/timestamps; localStorage's ~5MB cap is exceeded, breaking AT-11 in fallback mode. Raised by super. Raised after revision; not yet handled.
- **Blob URL leak on repeated exports:** exportJSON creates blob URLs via URL.createObjectURL for &lt;a download&gt; but never calls revokeObjectURL; repeated exports leak memory in long sessions. Raised by ultra. Raised after revision; not yet handled.
- **Timestamp sane range undefined:** Plan validates timestamps as finite numbers in 'sane range' but never defines the range; year 9999 or negative epochs pass validation and break sorting. Raised by ultra. Raised after revision; not yet handled.
- **Debounced search race condition:** 150ms debounce with no request cancellation; rapid keystrokes queue multiple filter renders that can complete out of order, showing stale results. Raised by ultra. Raised after revision; not yet handled.

##### Single-source done items

- Open fresh task.html; list shows empty and 'No tasks yet' message.
- Import invalid JSON, missing fields, or duplicate IDs; toast lists up to 3 errors; database unchanged.
- IndexedDB disabled/private mode; app falls back to localStorage; banner warns; add/edit/complete still work.
- QuotaExceededError caught; toast 'Storage full — export & clear completed' with action; export then clears completed.
- On file://, export shows copyable textarea/clipboard; import paste textarea restores versioned backup.
- Import merge same ID equal updatedAt keeps local task; greater updatedAt wins within valid range.
- Import valid JSON in Merge mode; verify changed task updated, others unchanged; invalid JSON shows toast.
- Load 1000 tasks; measure virtualized render window and search debounce under 150ms each.

##### Checks

- Every line maps to DoD: true
- Every DoD item served: true
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: None

##### Task source reference map

References below name final tasks; source identifiers are retained for tracing. Ambiguous source references list candidate tasks; verify the owning source tree before using them as prerequisites.

- `risk`: Task 15

##### Supplied PRD prose

The following evidence preserves the supplied prose before reference/count presentation changes.

````markdown
Creates: README.md usage, backup, browser support, file:// path limitation, export/import migration, surviving risk notes.
Needs: Consumes: test results.
Risk: Docs out of sync with surviving findings.
````

##### Original request, dependency and review checks

Named request terms are covered by requirements or tasks. This lexical check does not establish semantic completeness.

##### PRD stage accounting

Accounted cost for this PRD stage at save: $0.00. Provider-reported: $0.00. Conservative estimates awaiting receipts: $0.00. Source: settled attempt ledger; excludes earlier chain stages. Unresolved receipts: 1.

##### Provenance

- Core local-first tracker: ultra, super, nano — Merged T1-T3; patched plan baseline; surviving findings remain open.
- Backup failure recovery release: ultra, super, nano — Merged T1-T3; patched plan baseline; open risks retained.

##### Changes after review

- R2:gap-critical-path-skips-task5 (super): Adds verification sequencing search and offline tasks before Done item 1.
- R2:gap-atomic-replace-unsupported-on-localstorage (super): Adds localStorage pre-import snapshot or staged write safeguard.
- R2:gap-at11-exceeds-localstorage-cap (super): Clarifies AT-11 IndexedDB assumption or fallback quota guard.
- R2:gap-uncomplete-stale-completedat (super): Adds explicit un-complete test for completedAt clearing and resort.
- R3:c1 (ultra): Defines fallback interface and persistent dismissible cap-warning banner.
- R3:c2 (ultra): Consolidates comparator pseudocode in Task 4.
- R3:c3 (ultra): Specifies debounce, case-insensitive title search, and render cancellation.
- R3:c4 (ultra): Defines scroll reset triggers and modal-close preservation.

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-05
- **Session:** 01a245d9-fd91-7638-af55-82e6e3a65c2e

- **Contest ID:** `01a245f0-f32a-702c-bfc5-79a9758f1f27`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a245f0-f32a-702c-bfc5-79a9758f1f27`.
