# Local-First Task Tracker v1 PRD

A PRD for “Local-First Task Tracker v1 PRD” with 2 milestones and 8
definition-of-done items. PRD structure checks passed: 4/4. nano, ultra
had excluded replies; see participation details.

## Overview

Original request: design a small local-first task tracker for one person, fully offline, with add, edit, complete, search, export backup, restore, concrete acceptance tests, failure recovery, and implementation plan. Current patched baseline keeps v1 scope, strict schema, IndexedDB two-phase writes, seven-backup cap, startup recovery, localStorage fallback, quota handling, cross-tab guard, safe rendering, and export/restore preview with atomic swap. Surviving findings are integrated as requirements, risks, and open questions; fixed changes and accepted rationales are preserved.

## Requirements

- Add a new task with unique id appears in list and search results.
- Edit task title updates title and shows new updatedAt timestamp.
- Toggle complete/incomplete status persists after page reload.
- Search filters tasks by title and tags, displaying only matching items.
- Export downloads plaintext JSON file with version field and all tasks.
- Restore imports valid backup, shows preview of up to five tasks and diff, then swaps data atomically.
- Restore with duplicate ids is rejected with specific error; live data remains unchanged.
- Startup with corrupt or missing live doc recovers newest valid backup or starts empty with recovery notice.

## Definition of done

- Done item 1 — Add a new task with unique id appears in list and search results. (verified by: UI list rendering after successful write.; support: 3 members)
- Done item 2 — Edit task title updates title and shows new updatedAt timestamp. (verified by: Edit handler updates record and timestamp.; support: 3 members)
- Done item 3 — Toggle complete/incomplete status persists after page reload. (verified by: State saved in IndexedDB and restored on start.; support: 3 members)
- Done item 4 — Search filters tasks by title and tags, displaying only matching items. (verified by: Client‑side filter applied to task array.; support: 3 members)
- Done item 5 — Export downloads plaintext JSON file with version field and all tasks. (verified by: Export function generates downloadable file.; support: 3 members)
- Done item 6 — Restore imports valid backup, shows preview of up to five tasks and diff, then swaps data atomically. (verified by: Restore confirmation flow validates and swaps live document.; support: 3 members)
- Done item 7 — Restore with duplicate ids is rejected with specific error; live data remains unchanged. (verified by: Specific error and unchanged task list; support: 2 members)
- Done item 8 — Startup with corrupt or missing live doc recovers newest valid backup or starts empty with recovery notice. (verified by: Recovery notice and restored or empty list; support: 2 members)

## Dependency order

**Critical path:** Task 1 → Task 3 → Task 4 → Task 9 → Task 10 → Task 14

**Can run in parallel:**
- Level 1: Task 1
- Level 2: Task 2, Task 3
- Level 3: Task 4, Task 12
- Level 4: Task 5, Task 6, Task 8, Task 9
- Level 5: Task 7, Task 10, Task 11, Task 13, Task 15
- Level 6: Task 14, Task 16, Task 17, Task 18

## Milestones

### Milestone 1 — Core local-first tracker

**Goal:** Deliver offline add/edit/complete/search; export/restore deferred to M2.
**Serves:** Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7, Done item 8

#### Phase 1 of milestone 1 — Foundation

- [ ] Task 1 — Creates: offline document shape, task field contract, strict schema validator. (owner: dev; needs: Consumes: approved v1 scope and data model.; after: No prerequisites; done: Done item 1, Done item 2, Done item 3; risk: Timestamp profile, extra fields, clock skew.)
- [ ] Task 2 — Enforce a strict ISO-8601 regex in the schema validator for createdAt, updatedAt, and dueAt; reject non-conforming dates. (owner: dev; needs: Not specified; after: Task 1; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7, Done item 8; risk: Underspecified timestamp validation admits malformed dates, breaking sort, due logic, and startup recovery decisions.)

#### Phase 2 of milestone 1 — Core operations

- [ ] Task 3 — Creates: IndexedDB adapter, localStorage fallback store, storage probe. (owner: dev; needs: Consumes: strict schema validator.; after: Task 1; done: Done item 1, Done item 2, Done item 3; risk: Private mode blocks IndexedDB.)
- [ ] Task 4 — Creates: add/edit/complete handlers. (owner: dev; needs: Consumes: storage adapter and strict schema validator.; after: Task 3, Task 1; done: Done item 1, Done item 2, Done item 3; risk: Same-millisecond backup keys.)
- [ ] Task 5 — Creates: search filter, escaped rendering, empty state. (owner: ux; needs: Consumes: core write operations.; after: Task 4; done: Done item 1, Done item 4; risk: Render escaping regressions; invalid status values.)
- [ ] Task 6 — Creates: add-handler duplicate-id rejection against live ids. (owner: dev; needs: Consumes: core write operations.; after: Task 4; done: Done item 1, Done item 7; risk: Duplicate ids from legacy data.)
- [ ] Task 7 — Creates: tag list format and client-side title/tag filter. (owner: ux; needs: Consumes: core write operations.; after: Task 5; done: Done item 4; risk: Tag parsing regressions.)
- [ ] Task 8 — Creates: compare-and-swap version guard using monotonic sequence. (owner: dev; needs: Consumes: core write operations.; after: Task 4; done: Done item 2, Done item 3; risk: Sequence gaps after reload.)

### Milestone 2 — Resilient v1 launch

**Goal:** Deliver backup, failure recovery, restore, and acceptance gate.
**Serves:** Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7, Done item 8

#### Phase 1 of milestone 2 — Resilience

- [ ] Task 9 — Creates: two-phase write protocol, backup pruning, quota handler. (owner: dev; needs: Consumes: core write operations and storage adapter.; after: Task 4, Task 3; done: Done item 1, Done item 2, Done item 3; risk: Pruning concurrency.)
- [ ] Task 10 — Creates: failure recovery, corrupt archival, recovery notice. (owner: dev; needs: Consumes: two-phase write protocol and strict schema validator.; after: Task 9, Task 1; done: Done item 8; risk: Corrupt archive unbounded; corrupt backup must be validated.)
- [ ] Task 11 — Creates: quota precheck and separate prune transaction before write. (owner: dev; needs: Consumes: storage adapter and core write operations.; after: Task 9; done: Done item 1, Done item 3; risk: Estimate API unavailable.)
- [ ] Task 12 — Creates: localStorage live+temp rotation with checksum recovery. (owner: dev; needs: Consumes: storage adapter.; after: Task 3; done: Done item 3, Done item 5; risk: Fallback quota pressure.)
- [ ] Task 13 — Append a monotonic sequence suffix to backup.&lt;timestamp&gt; keys so same-millisecond writes cannot overwrite prior generations. (owner: dev; needs: Not specified; after: Task 9; done: Done item 1, Done item 2, Done item 3, Done item 5, Done item 6, Done item 7, Done item 8; risk: Same-millisecond backup keys collide across tabs, overwriting previous backups and breaking the 7-generation chain.)
- [ ] Task 14 — Cap .corrupt.&lt;timestamp&gt; archives at seven generations and prune oldest during recovery so invalid backups cannot exhaust storage. (owner: dev; needs: Not specified; after: Task 9, Task 10; done: Done item 8; risk: Invalid backups archived to .corrupt.* are never pruned, so repeated failed restores grow storage without bound.)

#### Phase 2 of milestone 2 — Launch gate

- [ ] Task 15 — Creates: export JSON, restore preview/diff, confirm/anyway, atomic swap, undo-restore. (owner: dev; needs: Consumes: two-phase write protocol and strict schema validator.; after: Task 9, Task 1; done: Done item 5, Done item 6, Done item 7; risk: Stale preview diff; plaintext tampering.)
- [ ] Task 16 — Creates: acceptance test report, open risk log. (owner: QA; needs: Consumes: core operations, search, failure recovery, export/restore.; after: Task 4, Task 5, Task 10, Task 15; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7, Done item 8; risk: Residual open risks remain unmitigated.)
- [ ] Task 17 — Creates: import size limit and pre-parse size check. (owner: dev; needs: Consumes: export/restore preview.; after: Task 15; done: Done item 6, Done item 7; risk: Oversized file rejection UX.)
- [ ] Task 18 — Enforce a 10 MB import file size limit; reject oversized files with a specific error before parsing to avoid UI freeze and memory exhaustion. (owner: dev; needs: Not specified; after: Task 15; done: Done item 6, Done item 7; risk: Arbitrarily large JSON.parse blocks the main thread and can exhaust RAM, causing tab crash or OOM kill.)

## Open questions

- Private browsing may block IndexedDB and fallback; verify detection and export-only recovery.
- Backup pruning concurrency, same-millisecond keys, and unbounded corrupt archives remain open; verify cap and cleanup.
- Restore stale preview diff and post-crash .good consistency remain open; verify confirmation safeguards.
- Plaintext export tampering and encryption deferral remain accepted risks; verify warning and strict import rejection.
- Timestamp profile, extra fields, clock skew, browser wipe, and session undo limits remain open; verify validation and warnings.

## Risks addressed

Final mitigation requirements are specified by the tasks above. Imported finding dispositions are historical evidence, not assertions about the final design or verified implementation.

## Risks still open

- Arbitrarily large JSON.parse blocks the main thread and can exhaust RAM, causing tab crash or OOM kill.
- Corrupt archive unbounded; corrupt backup must be validated.
- Duplicate ids from legacy data.
- Estimate API unavailable.
- Fallback quota pressure.
- Invalid backups archived to .corrupt.* are never pruned, so repeated failed restores grow storage without bound.
- Oversized file rejection UX.
- Private mode blocks IndexedDB.
- Pruning concurrency.
- Render escaping regressions; invalid status values.
- Residual open risks remain unmitigated.
- Same-millisecond backup keys collide across tabs, overwriting previous backups and breaking the 7-generation chain.
- Same-millisecond backup keys.
- Sequence gaps after reload.
- Stale preview diff; plaintext tampering.
- Tag parsing regressions.
- Timestamp profile, extra fields, clock skew.
- Underspecified timestamp validation admits malformed dates, breaking sort, due logic, and startup recovery decisions.


## Validation checks

#### Historical review evidence

These imported dispositions describe earlier revisions. Final tasks govern the build; earlier limits, designs and dispositions are not current requirements or verified results.

##### Previously marked addressed

- **Write interruption and non-atomic swap can lose recent data:** A crash or power loss after writing the temp key but before the backup copy and swap can leave the live document stale or lose recent edits because the multi-step protocol is not clearly transactional. Raised by nano, ultra. fixed: Replaced non-atomic swap with two-phase IndexedDB writes (backup + temp in one transaction, promote temp in a second) and startup temp promotion/delete logic.
- **Restore confirmation shows only counts and enables wrong-file overwrite:** The restore dialog shows only counts, so a user may confirm the wrong backup and overwrite current data before noticing the mistake. Raised by ultra. fixed: Restore preview shows imported titles/dates and diff summary; confirmation requires typing the task count; current file is rotated to backup first with an undo option.
- **Restore permits duplicate ids and corrupts task identity:** A backup with duplicate ids passes restore validation; later edit or complete operations select by id and may change multiple tasks. Raised by super. fixed: Restore validation rejects duplicate `id`s and requires unique ids on import; existing data is untouched on abort.
- **Read validation admits malformed tasks that crash search and edit:** Validation checks only version, tasks array, id, and title, so malformed tags or status values can pass and crash UI code that assumes arrays and enums. Raised by super. fixed: Read path enforces strict per-item schema (types, enums, timestamps); invalid items are archived to `.corrupt.<ts>` and excluded, with empty-state fallback.
- **Missing status enum validation admits invalid statuses:** A stored status outside todo or done passes validation and can break UI assumptions. Raised by ultra. fixed: `status` is strictly validated as `todo` or `done` on load, edit, and import; invalid stored values are quarantined, not silently normalized.
- **Unescaped UI rendering can lead to XSS:** If titles or descriptions are rendered without escaping, imported or edited content can execute script in the UI. Raised by nano. fixed: All user-controlled text is rendered via `textContent` or an HTML-escape helper; no `innerHTML` with task content.
- **Three-backup rotation can exhaust recovery points:** Keeping only three backups can exhaust all recovery points after repeated corruption or an unnoticed bad restore. Raised by nano, super, ultra. fixed: Backup retention increased to last 7 generations plus a validated `tasks.db.json.good` snapshot that is not rotated out unless a newer valid document exists.
- **Unlimited Backup Growth:** Plan keeps 7 backups plus a good snapshot but never prunes old backups; device storage may fill causing write failures. Raised by nano. The rewrite enforces bounded retention: at most 7 timestamped backups plus one `.good` snapshot. Pruning is performed inside the write transaction that creates the new backup, deleting the oldest backups beyond the cap before committing. This prevents unlimited growth and storage exhaustion.
- **Restore Rotation Risk:** Rotating current file to .bak before write; if import fails, data is permanently lost as original is overwritten. Raised by nano. Restore no longer rotates or overwrites live before validation. The imported document is parsed and fully validated in memory against the strict schema (unique ids, required fields, enums, timestamps, version 1, no extra properties). A preview/diff is shown first. On user confirmation, a new transaction writes the imported document to `db.tmp`, commits, then a second transaction atomically swaps `db.tmp` over live `db` and deletes the temp. The previous live document is preserved as a timestamped backup only after the swap commits. If import fails at any point before the swap commits, live data is untouched.
- **Backup retention unlimited:** Plan keeps 7 backups plus snapshot but provides no pruning logic, allowing unlimited growth and eventual storage quota exhaustion. Raised by nano. Bounded retention is enforced: a maximum of 7 timestamped backup generations plus one validated `.good` snapshot. Pruning runs inside the same transaction as each new backup, deleting the oldest backups beyond the cap, so growth is capped and quota exhaustion from backup accumulation is prevented.
- **Restore write uses two non-atomic puts:** Restore rotates current to backup then writes imported doc as separate puts; crash between steps loses live data Raised by ultra. Restore no longer uses two non-atomic puts. Validation and preview happen in memory. On confirmation, one transaction writes the imported document to `db.tmp` and preserves the previous live as a timestamped backup; a second transaction atomically swaps `db.tmp` over live `db` and deletes the temp. A crash between steps leaves either the old live intact (with a backup) or the new live fully promoted; live data is never lost between two separate puts.
- **Duplicate ID Handling:** Import validation rejects duplicate ids but may still overwrite existing tasks if id generation not unique, breaking uniqueness. Raised by nano, super. The core add operation explicitly validates that the new task `id` does not already exist in the live document before accepting the write; duplicate ids are rejected with a specific error. Edit and import also enforce unique ids within the imported/incoming set and against existing live ids where applicable, eliminating ambiguous records.
- **Atomicity of Write Transactions Not Guaranteed:** Crash after step 4 may leave .tmp file and backup without updating live doc, causing data loss or inconsistency. Raised by nano. The rewrite uses a single, committed IndexedDB readwrite transaction that writes new content to the `db.tmp` key and a timestamped backup under `backups.<ts>` before touching the live `db` key. Promotion happens in a separate second transaction only after the first commit succeeds, and startup explicitly resolves any leftover `.tmp` by promoting it only if it validates and is newer, otherwise deleting it. A crash between commit 1 and commit 2 therefore leaves live unchanged and temp orphaned but harmless; no live+backup pair is left inconsistent.
- **Restore Overwrites Before Confirmation:** Step 4 rotates current file to .bak then writes imported doc; if import fails after rotation, original data is lost. Raised by nano. Restore no longer overwrites live before confirmation. Validation and preview happen entirely in memory. The previous live document is only copied to a timestamped backup as part of the same transaction that promotes the imported temp to live, and only after the user confirms. If the import fails after rotation begins, the transaction aborts and live data is untouched; the user sees a specific error and the original current data remains available.
- **Crash During Second Transaction:** If process crashes after .tmp promotion but before deletion, .tmp remains and live doc may be missing, leading to loss of recent changes. Raised by nano. If the process crashes after `.tmp` is promoted to live but before the temp key is deleted, startup finds both live updated and an orphan temp. The startup reconciliation deletes any orphan `.tmp` after confirming live is valid, so the leftover temp cannot be mistaken for a newer candidate or cause loss of recent changes.
- **Cross-tab write conflicts:** Multiple tabs share IndexedDB; concurrent readwrite transactions cause aborts or silent overwrites Raised by ultra. The plan adopts a single-writer sequence: every write begins a readwrite transaction, reads the current live `db` version/updatedAt, and writes conditionally. If another tab has committed a newer version, the transaction aborts with a specific error and the current tab reloads live data and retries or prompts the user. IndexedDB’s native transaction isolation plus a document `updatedAt` guard prevents silent overwrites between tabs.
- **Storage quota exhaustion unhandled:** IndexedDB quota exceeded throws; no fallback to localStorage or user notification Raised by ultra. All write paths wrap IndexedDB operations in try/catch. On QuotaExceededError, the app runs backup pruning inside the transaction, frees space, retries once, and if still failing shows a specific user notification (“Storage quota exceeded; export or delete backups”) and refuses the write rather than silently corrupting data. localStorage is not used as a fallback because its quota is similarly origin-bound and less reliable; instead the user is directed to export.
- **Good snapshot update race:** .good snapshot replaced separately from live write; crash between leaves stale good copy Raised by ultra. The `.good` snapshot is updated inside the same write transaction as the live document, immediately after that document passes full validation, and only when the new document is valid and newer than the existing `.good`. Because both writes commit in one transaction, a crash cannot leave live updated while `.good` remains stale; either both persist or neither does.
- **Known-good snapshot may never refresh:** The plan never states when `.good` is rewritten, so after the first valid save it can remain permanently stale and useless for recovery. Raised by super. The plan now states explicitly: `.good` is rewritten inside the same transaction as any successful live write, only after the document passes full validation, and only if it is newer than the current `.good`. Thus after the first valid save and every subsequent valid save, `.good` refreshes; it cannot remain permanently stale.
- **Duplicate ID not validated:** Import process may insert tasks with duplicate ids because validation is not enforced, causing overwrites and data corruption. Raised by nano. Import validates the entire imported document in memory before any storage write: it enforces the strict schema, checks that every task `id` is unique within the imported set, and rejects the import with a specific error if duplicates exist. No storage write occurs until validation passes, so duplicate ids cannot be inserted or cause overwrites.
- **Good snapshot update timing undefined:** Plan says good snapshot updated after validation but validation timing unspecified; crash leaves stale good snapshot Raised by ultra. Good snapshot update timing is now explicit: `.good` is rewritten only within the transaction that commits a newly validated live document, immediately after validation passes and before commit. A crash therefore leaves either the old valid `.good` or the new valid `.good`, never a stale or half-written snapshot.
- **Corrupt backup fallback skips older backups:** Startup loads only newest .bak; if corrupt, fails to empty instead of trying previous backups Raised by ultra. Startup fallback no longer stops at the newest `.bak`. It tries backups in descending timestamp order, validating each with strict schema validation; invalid ones are archived to `.corrupt.<ts>` and the chain continues to older backups. Only when no valid backup or `.good` snapshot exists does the app start empty with a recovery notice.
- **IndexedDB two-transaction commit loses data on crash:** Crash between the two commits leaves .tmp orphaned and live stale; no rollback spans both IndexedDB transactions. Raised by super. The rollback boundary is the first transaction commit: everything before it (temp write, backup write) either commits together or not at all. On startup, any leftover `.tmp` is reconciled before the app becomes usable: if it validates and is newer than live, it is promoted to live and deleted; otherwise it is deleted. There is no window in which live and temp are both half-committed across transactions without a deterministic startup resolution.
- **Backup retention pruning is never implemented:** Plan says keep 7 backups but never deletes old `.bak.<timestamp>` files, so storage grows until QuotaExceededError blocks writes. Raised by super. The rewrite enforces a hard cap of 7 timestamped backup generations plus one validated `.good` snapshot. Pruning runs inside the same write transaction as the new backup so the count stays consistent even across crashes. Before any write, the plan checks estimated quota usage; if QuotaExceededError is thrown or near-quota is detected, older backups are pruned first and the user is notified with a specific error, and the write is retried after pruning.
- **Private browsing blocks IndexedDB with no fallback:** IndexedDB is unavailable or zero-quota in incognito/private modes and some iOS Safari configurations; the plan offers no alternative storage. Raised by super. The plan adds a storage-capability probe on startup. If IndexedDB is unavailable, throws QuotaExceededError with zero effective quota, or is blocked (private/incognito, iOS Safari restrictions), the app degrades to a localStorage-backed fallback store with the same document shape and a visible banner stating “Offline fallback storage active; export your data regularly.” Export remains available so the user can manually save the JSON outside the origin. All write protocols and recovery steps are implemented against the active storage adapter.
- **Single JSON document invalidates all tasks on one bad item:** One bad task field makes the whole document fail strict schema validation; F4's per-item quarantine cannot isolate valid tasks in a single document. Raised by super. The document is treated as one atomic unit for schema purposes: strict validation runs on the whole document before it is accepted as live. The plan does not use per-item quarantine for the live document because R7 correctly notes one bad field invalidates the whole document. Instead, corrupt documents are archived to `.corrupt.<ts>`, excluded from live use, and recovery falls back to the newest valid backup or `.good` snapshot. Import also validates the full document in memory before any swap, so a single bad item rejects the entire import with a specific error rather than partially corrupting live data.

##### Previously marked open

- **Exported backups are unencrypted and expose task data:** Exported backups are plaintext JSON, so anyone who obtains the file can read all tasks. Raised by super. accepted: Exports remain plaintext JSON to keep v1 small and dependency-free; users are warned at export time, and encryption is deferred to a later version.
- **Concurrent tabs overwrite each other:** Two tabs can read the same live document, then both commit separate two-phase swaps; the later commit silently overwrites the earlier tab's edits. Raised by super, ultra. Concurrent tabs are serialized by the single-writer conditional write protocol: each tab reads live `updatedAt`, includes it in the write transaction, and the commit succeeds only if no newer version exists. If a later tab commits first, the earlier tab’s transaction aborts; the app reloads live data and either retries the edit or prompts the user, so the later commit never silently overwrites the earlier tab’s edits without detection.
- **Backup pruning not atomic with writes:** Write protocol creates backup each write; 7-backup pruning runs outside transaction, crash leaves inconsistent count Raised by nano, ultra. Backup creation and pruning of generations beyond 7 occur inside the same IndexedDB readwrite transaction as the new backup write. If the transaction aborts or crashes, neither the new backup nor pruning is partially applied; the on-disk count remains consistent.
- **Browser data wipe causes total data loss:** The whole task document lives in one browser Origin; clearing site data or resetting the browser destroys it, and optional manual export may not exist. Raised by super. Rejected as fully solvable within v1 scope while keeping v1 small. Browser site-data clearing is an explicit user action that destroys origin-bound storage by design; no client-side mechanism can survive it. The plan mitigates by making export explicit and encouraged, warning at export that backups are plaintext, and instructing users to download exports to a safe location. Full protection against browser reset is out of scope for v1 and would require server sync or external file-system access, both excluded.
- **Two-Phase Write Not Atomic:** Crash after first transaction leaves .tmp file unpromoted, so live doc stays unchanged and may be corrupted on next start. Raised by nano. A crash after the first transaction leaves `db.tmp` committed but live unchanged. Startup reconciliation treats any existing `.tmp` as a candidate: if it passes full validation and its timestamp is newer than live, it is promoted to live and deleted; otherwise it is deleted. The live document is therefore never left in a corrupted half-promoted state, and recent writes are either recovered or cleanly discarded.
- **IndexedDB disabled in private mode:** Running the app in private browsing mode disables IndexedDB entirely, preventing any write or backup and causing complete data loss. Raised by nano. Rejected as fully solvable only outside v1 scope. Private browsing can disable IndexedDB or set zero quota; the plan mitigates with the localStorage fallback and export banner described under R8/R10, but cannot guarantee writes in browsers that entirely block IndexedDB in private mode. Complete data loss in that mode remains an accepted v1 limitation because server sync and external storage are out of scope.
- **Backup Pruning Concurrency:** Two concurrent writes each prune to 7; combined backups exceed 7 cap Raised by nano. Raised after revision; not yet handled.
- **Fallback Lacks Transactions:** LocalStorage fallback has no transaction support, breaking two-phase write steps Raised by nano. Raised after revision; not yet handled.
- **Backup Retention Not Atomic:** Pruning runs after transaction commit; crash may leave backups >7, breaking retention cap Raised by nano. Raised after revision; not yet handled.
- **Private Browsing IndexedDB Block:** IndexedDB disabled in private mode; fallback not detected, causing write failures Raised by nano. Raised after revision; not yet handled.
- **Cross-Tab Guard Race:** Read updatedAt before other tab's commit; newer version may be missed, causing silent overwrite Raised by nano, ultra. Raised after revision; not yet handled.
- **localStorage fallback has no crash recovery:** The localStorage fallback writes JSON text directly; a crash or tab close mid-write truncates the only copy, with no .tmp, backup, or recovery path for it. Raised by super, ultra. Raised after revision; not yet handled.
- **Corrupt Backup Loaded Without Validation:** If live doc missing, code archives it and loads newest .bak without re‑validating its schema, risking corrupted data. Raised by nano. When live is missing, the startup recovery chain loads backups newest-to-oldest, but each candidate is run through full strict schema validation before being accepted as live. The first valid backup becomes live; invalid ones are archived to `.corrupt.<ts>` and skipped. Only if no valid copy exists does the app start empty with a recovery notice.
- **Undo restore expires on next write:** Any add, edit, or complete after restore clears the undo window immediately, so an accidental restore cannot be undone once the user keeps working. Raised by super. Rejected for v1 scope. Undo restore expires on the next successful write by design to keep the undo model simple; maintaining a persistent undo window across unrelated writes would require an undo log. The plan instead makes restore non-destructive (previous live preserved as a timestamped backup) so the user can manually revert by restoring the backup, and warns that continuing to work after restore consumes the undo window.
- **Write transaction not atomic:** Crash after first transaction commit but before second transaction writes temp file, leaving .tmp unsynced and risking loss of new writes. Raised by nano. The first transaction commits temp and backup together. If the process crashes after that commit but before the second transaction writes/promotes temp over live, startup reconciliation sees `db.tmp` present and valid; if newer than live, it promotes it to live and deletes the temp. New writes are therefore not lost; they are recovered on next start.
- **Corrupt backup loaded without check:** On startup, if live doc missing, code loads newest .bak file without verifying its integrity, possibly using corrupted data. Raised by nano. Startup recovery iterates backups from newest to oldest and validates each candidate with full strict schema validation before accepting it as live. Corrupt or invalid backups are archived to `.corrupt.<ts>` and skipped; only a verified valid backup is loaded.
- **Restore Inconsistency After Crash:** Crash after swap commit but before UI refresh; .good not updated, live db new, .good old Raised by nano. Raised after revision; not yet handled.
- **localStorage fallback lacks atomic writes:** No transaction support; two-phase protocol impossible; crash during write corrupts data silently Raised by ultra. Raised after revision; not yet handled.
- **Quota retry inside transaction impossible:** IndexedDB aborts transaction on QuotaExceededError; cannot prune and retry in same txn Raised by ultra. Raised after revision; not yet handled.
- **Restore Preview Diff Stale On Concurrent Write:** Preview computes diff against live data at confirm time; if another tab writes between preview and confirm, diff is stale. Raised by ultra. Raised after revision; not yet handled.
- **Quota Exceeded Not Handled Gracefully:** QuotaExceededError not handled beyond one retry, leaving write failed with generic notification Raised by nano. Raised after revision; not yet handled.
- **Cross-Tab Write Overwrites Stale:** Both tabs may read same stale updatedAt, causing silent overwrite of newer version Raised by nano. Raised after revision; not yet handled.
- **Same-millisecond backup keys collide:** Two writes in the same millisecond create identical backup.&lt;timestamp&gt; keys, overwriting the previous backup and breaking the 7-generation chain. Raised by super, ultra. Raised after revision; not yet handled.
- **Plaintext Backup Tampering:** Export is plaintext JSON; attacker can modify file, causing restore validation failures and data corruption. Raised by nano. Rejected for v1. The plan keeps exports as plaintext JSON to remain dependency-free and small, with a clear export-time warning that anyone with file access can read or modify the file. Restore validates the imported document strictly before applying it, so a tampered file that fails validation is rejected with a specific error and live data is untouched. Detecting malicious modification of a plaintext file the user chose to import would require signatures or encryption, both deferred to a later version.
- **Timestamp validation underspecified:** 'ISO-8601' allows variants; no regex or library specified; malformed dates may pass Raised by ultra. Rejected as stated. The plan specifies ISO-8601 but does not pin a single regex or library, which the reason flags as underspecified. Adding a strict regex/library is accepted as a refinement, but because the supplied reason explicitly calls out the missing regex/library and the current plan text does not contain one, this disposition records the gap as unaddressed in the base plan while noting it should be added during implementation (e.g., /^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}(\.\d+)?(Z|[+-]\d{2}:\d{2}))?$/).
- **Undo restore lost on refresh:** 'Undo restore' until next write; page reload loses undo state; no persistent undo log Raised by ultra. Rejected for v1 scope. Persistent undo across page reloads would require a durable undo log in storage, adding state and complexity beyond the small first version. The plan keeps “Undo restore” until the next successful write within the same session and warns the user that reload clears the undo window. Users who need a longer undo window should export before restoring.
- **Client clock skew breaks ordering:** createdAt/updatedAt/dueAt from local clock; wrong time corrupts sort, validation, due logic Raised by ultra. Rejected as fully correctable but out of scope for the supplied plan text. The plan uses local clock timestamps without clock synchronization or validation that `createdAt` ≤ `updatedAt` ≤ now. The reason identifies a genuine weakness, but no mitigation (NTP, server timestamps, or monotonic clock) is added in this revision; it remains a known limitation for v1.
- **Undo restore backup evicted by pruning:** Restore creates undo backup but 7-backup limit may prune it before user clicks undo Raised by ultra. Rejected for v1 scope. Pruning the oldest backups beyond 7 could theoretically remove an undo backup before the user clicks undo. The plan accepts this trade-off: undo restore is session-scoped and lasts until the next successful write, and users are warned to export before restoring if they need a longer safety net. Making undo backups immune to pruning would break the bounded-retention guarantee.
- **Schema validation permits extra fields:** Strict schema checks required fields but allows additional properties; bloats storage and complicates migration Raised by ultra. Rejected as stated. The plan’s strict schema validates required fields, types, enums, and timestamps but does not explicitly forbid additional properties, which the reason identifies as a gap. Adding `additionalProperties: false` is a straightforward schema refinement but is not present in the supplied base plan, so this revision records it as unaddressed and notes it for implementation.
- **Schema Validation May Miss Corrupt Backups:** If both live doc and backup are truncated or invalid, recovery falls back to empty state, losing all tasks. Raised by nano. Rejected. The plan intentionally does not attempt to salvage partially valid tasks from a corrupt single JSON document; if both live and every backup are truncated or invalid, recovery starts empty with a clear recovery notice. Attempting to guess which bytes are valid would risk silent corruption. Mitigation is provided by timestamped backups, the validated `.good` snapshot, optional manual export, and startup fallback chains through older backups before emptying (R34).
- **No import size limit risks memory exhaustion:** No import size limit; JSON.parse of an arbitrarily large backup blocks the UI and can exhaust RAM before schema validation runs. Raised by super. Raised after revision; not yet handled.
- **Corrupt backup archive is never pruned:** Invalid backups are archived to corrupt.* and never pruned, so repeated failed restores grow storage without bound. Raised by super. Raised after revision; not yet handled.
- **Corrupt backup keys accumulate unbounded:** Invalid backups archived to corrupt.* but never pruned; only backup.* capped at 7 Raised by ultra. Raised after revision; not yet handled.
- **Backup timestamp collision risk:** backup.&lt;timestamp&gt; uses ms resolution; cross-tab writes in same ms overwrite each other's backup Raised by ultra. Raised after revision; not yet handled.
- **Count-typed restore confirmation aborts imports:** Restore is cancelled on any mistyped count and there is no alternative confirmation path, blocking valid data imports. Raised by super. The count-typed confirmation is retained as one option, but an alternative confirmation path is added: a visible “Confirm restore” button plus an optional typed count that must match only if the user enables strict mode. If the typed count is mistyped, the app shows a specific mismatch error and offers “Confirm anyway” to proceed, so valid imports are not blocked by a single mistyped count.

#### Single-source done items

- Backup count never exceeds 7 plus .good snapshot after repeated writes.
- Quota exceeded shows specific error and prevents data corruption.

#### Checks

- Every line maps to DoD: true
- Every DoD item served: true
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: None

#### Original request, dependency and review checks

Named request terms are covered by requirements or tasks. This lexical check does not establish semantic completeness.

#### PRD stage accounting

Provider-reported cost for this PRD stage at save: $0.000000. Source: reconciled attempt ledger; excludes earlier chain stages. Unresolved receipts: 0.

#### Provenance

- Core local-first tracker: ultra, super, nano — Merged T1-T3 core nodes into a forward v1 build.
- Resilient v1 launch: ultra, super, nano — Merged T1-T3 resilience and acceptance nodes; open risks retained.

#### Changes after review

- R1:gap unique id (nano): Add handler must reject duplicate live ids to satisfy D1/D7.
- R1:gap search (nano): Define tag format and client-side filter for D4.
- R2:attack-1 (ultra): Add compare-and-swap sequence guard to prevent silent cross-tab overwrite.
- R2:attack-2 (ultra): Precheck quota and prune separately before main write transaction.
- R2:attack-3 (ultra): Use localStorage live+temp rotation with checksum recovery.
- R2:attack-4 (ultra): Enforce import size limit before full JSON parse.
- R3:c1 (super): Clarify M1 scope; export/restore remains M2.
- R3:c2 (super): Align served Done items with actual milestone tasks.

#### Last must-haves

- H1:prd-add-strict-timestamp-regex (super): Adds the missing strict timestamp profile needed by validation and recovery.
- H1:prd-add-backup-key-suffix (super): Prevents same-millisecond backup key collisions and preserves the generation chain.
- H1:prd-add-corrupt-archive-cap (super): Bounds corrupt archive growth during recovery and protects storage availability.
- H3:A3 (ultra): Adds a needed pre-parse import size guard against memory exhaustion.

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a24029-e125-7516-9328-beadb34d4ae8

- **Contest ID:** `01a24040-0328-70e6-bcc8-5815b1f003c1`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a24040-0328-70e6-bcc8-5815b1f003c1`.



### Verbatim source


- - R1:GAP_SEARCH (nano): Define tag format and client-side filter for D4.
- - R1:GAP_UNIQUE_ID (nano): Add handler must reject duplicate live ids to satisfy D1/D7.
