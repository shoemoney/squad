# Negative nancy: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

34 failure reasons remain. Review the findings before using the revised
plan. super did not provide a usable reply for a required step; that
reply did not contribute to the result. ultra did not provide a usable
reply for a required step; that reply did not contribute to the result.

## Full result

### Revised plan

No revised plan recorded.

### Risks the author proposes to address

- **Unlimited Backup Growth:** Plan keeps 7 backups plus a good snapshot but never prunes old backups; device storage may fill causing write failures. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Restore Rotation Risk:** Rotating current file to .bak before write; if import fails, data is permanently lost as original is overwritten. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Backup retention unlimited:** Plan keeps 7 backups plus snapshot but provides no pruning logic, allowing unlimited growth and eventual storage quota exhaustion. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Restore write uses two non-atomic puts:** Restore rotates current to backup then writes imported doc as separate puts; crash between steps loses live data Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Duplicate ID Handling:** Core operations state edit and import reject duplicate ids, but adding a task with an existing id is not explicitly rejected, creating ambiguous records. Raised by nano, super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Atomicity of Write Transactions Not Guaranteed:** Crash after step 4 may leave .tmp file and backup without updating live doc, causing data loss or inconsistency. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Restore Overwrites Before Confirmation:** Step 4 rotates current file to .bak then writes imported doc; if import fails after rotation, original data is lost. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Crash During Second Transaction:** If process crashes after .tmp promotion but before deletion, .tmp remains and live doc may be missing, leading to loss of recent changes. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Cross-tab write conflicts:** Multiple tabs share IndexedDB; concurrent readwrite transactions cause aborts or silent overwrites Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Storage quota exhaustion unhandled:** IndexedDB quota exceeded throws; no fallback to localStorage or user notification Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Good snapshot update race:** .good snapshot replaced separately from live write; crash between leaves stale good copy Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Known-good snapshot may never refresh:** The plan never states when `.good` is rewritten, so after the first valid save it can remain permanently stale and useless for recovery. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Duplicate ID not validated:** Import process may insert tasks with duplicate ids because validation is not enforced, causing overwrites and data corruption. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Good snapshot update timing undefined:** Plan says good snapshot updated after validation but validation timing unspecified; crash leaves stale good snapshot Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Corrupt backup fallback skips older backups:** Startup loads only newest .bak; if corrupt, fails to empty instead of trying previous backups Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **IndexedDB two-transaction commit loses data on crash:** Crash between the two commits leaves .tmp orphaned and live stale; no rollback spans both IndexedDB transactions. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Backup retention pruning is never implemented:** Seven backups plus live, temp, good snapshot, and corrupt archives can exceed origin quota, causing writes to fail with QuotaExceededError. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Private browsing blocks IndexedDB with no fallback:** IndexedDB is unavailable or zero-quota in incognito/private modes and some iOS Safari configurations; the plan offers no alternative storage. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Single JSON document invalidates all tasks on one bad item:** One bad task field makes the whole document fail strict schema validation; F4's per-item quarantine cannot isolate valid tasks in a single document. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.

### Risks still open

- **Concurrent tabs overwrite each other:** Version guard in first txn but live write in second; Tab A commits v2, Tab B overwrites with stale v2' Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Backup pruning not atomic with writes:** First transaction prunes backups then commits; if second transaction crashes, pruned backups gone but live doc unchanged. Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Browser data wipe causes total data loss:** The whole task document lives in one browser Origin; clearing site data or resetting the browser destroys it, and optional manual export may not exist. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **Two-Phase Write Not Atomic:** Crash after first transaction commit leaves .tmp unsynced, causing live data inconsistency on restart Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **IndexedDB disabled in private mode:** Private browsing blocks IndexedDB; fallback uses localStorage lacking transactional safety and version guard, risking data loss. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Backup Pruning Concurrency:** Crash after live swap commit loses previous live backup and disables undo, causing permanent inconsistency. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Fallback Lacks Transactions:** LocalStorage fallback has no transaction support, breaking two-phase write steps Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Backup Retention Not Atomic:** Pruning runs after transaction commit; crash may leave backups >7, breaking retention cap Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Private Browsing IndexedDB Block:** IndexedDB disabled in private mode; fallback not detected, causing write failures Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Cross-Tab Guard Race:** Snapshot isolation lets two tabs read same version, both pass guard, both write; second commit silently overwrites first. Raised by nano, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **localStorage fallback has no crash recovery:** Fallback claims same shape but omits backup pruning, crash recovery, cross-tab coordination, and quota handling entirely. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Corrupt Backup Loaded Without Validation:** Startup may load invalid backup if no other valid copy exists, leading to corrupted live data Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Undo restore expires on next write:** Any add, edit, or complete after restore clears the undo window immediately, so an accidental restore cannot be undone once the user keeps working. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Write transaction not atomic:** Crash after .tmp write but before commit leaves .tmp orphan and live data inconsistent. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Corrupt backup loaded without check:** Backup files may appear valid per schema but contain corrupted JSON; validation skips deeper integrity checks, allowing bad data to become live. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Restore Inconsistency After Crash:** Crash after swap commit but before UI refresh; .good not updated, live db new, .good old Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **localStorage fallback lacks atomic writes:** No transaction support; two-phase protocol impossible; crash during write corrupts data silently Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Quota retry inside transaction impossible:** QuotaExceededError aborts transaction; pruning rolled back; retry starts new transaction with same quota pressure. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Restore Preview Diff Stale On Concurrent Write:** Preview computes diff against live data at confirm time; if another tab writes between preview and confirm, diff is stale. Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Quota Exceeded Not Handled Gracefully:** QuotaExceededError not handled beyond one retry, leaving write failed with generic notification Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Cross-Tab Write Overwrites Stale:** Both tabs may read same stale updatedAt, causing silent overwrite of newer version Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 3.
- **Same-millisecond backup keys collide:** Timestamp-only keys backup.&lt;ts&gt; collide if two writes occur in same millisecond; second overwrites first backup. Raised by super, ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 2.
- **Plaintext Backup Tampering:** Export is plaintext JSON; attacker can modify file, causing restore validation failures and data corruption. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Timestamp validation underspecified:** 'ISO-8601' allows variants; no regex or library specified; malformed dates may pass Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Undo restore lost on refresh:** 'Undo restore' until next write; page reload loses undo state; no persistent undo log Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Client clock skew breaks ordering:** createdAt/updatedAt/dueAt from local clock; wrong time corrupts sort, validation, due logic Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 2.
- **Undo restore backup evicted by pruning:** Restore creates undo backup but 7-backup limit may prune it before user clicks undo Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 3.
- **Schema validation permits extra fields:** additionalProperties:false not enforced live; restore 'strict schema' ambiguous on extra fields Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Schema Validation May Miss Corrupt Backups:** If both live doc and backup are truncated or invalid, recovery falls back to empty state, losing all tasks. Raised by nano. Author proposes to address: Unresolved; verify before release. Latest evidence: before revision round 1.
- **No import size limit risks memory exhaustion:** No import size limit; JSON.parse of an arbitrarily large backup blocks the UI and can exhaust RAM before schema validation runs. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Corrupt backup archive is never pruned:** Invalid backups are archived to corrupt.* and never pruned, so repeated failed restores grow storage without bound. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Corrupt backup keys accumulate unbounded:** Invalid backups archived to corrupt.* but never pruned; only backup.* capped at 7 Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Backup timestamp collision risk:** backup.&lt;timestamp&gt; uses ms resolution; cross-tab writes in same ms overwrite each other's backup Raised by ultra. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.
- **Count-typed restore confirmation aborts imports:** Even when the typed count mismatches, the app offers “Confirm anyway,” so the count check never blocks a bad import. Raised by super. Author proposes to address: Unresolved; verify before release. Latest evidence: after revision round 1.

## Supporting evidence

## Target snapshot

Negative Nancy: using the saved plan and original question

Saved plan · Enter or F7 to view
Original question: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
Saved plan:

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a24029-e125-7516-9328-beadb34d4ae8

- **Contest ID:** `01a24034-2ebf-75e3-9428-5cfbc8dff010`
- **Complete transcript and evidence:** in the original room, run `/export negative_nancy 01a24034-2ebf-75e3-9428-5cfbc8dff010`.



### Verbatim source


````markdown
Saved follow-up: {"mode":"negative_nancy","question":"01a2402b-369a-7453-a7c7-1e379f0514dd","plan":"01a24031-ce0b-73dc-90b4-6d542b75d99c","finalEntries":[],"findings":[],"participants":["super","ultra","nano"],"leader":"super","summary":false}
````
