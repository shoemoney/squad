# Blow it up: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

8 retained consolidated findings: 4 Unruled, kept · 2 survived · 2
weakened; the worst is high / possible · Write interruption and
non-atomic swap can lose recent data · risk score 6 points.

## Full result

**What survived**

Usable answers: 3/3 attackers (quorum 2); 3/3 rebuttals. Missing replies did not vote.

### high / possible · Write interruption and non-atomic swap can lose recent data · risk score 6 points

A crash or power loss after writing the temp key but before the backup copy and swap can leave the live document stale or lose recent edits because the multi-step protocol is not clearly transactional.

Blast radius: Single user's task database; possible loss of recent edits.

Mitigation: Use one IndexedDB transaction for backup, temp write, and swap; verify the newest valid backup before deleting the temp file; test crash points.

Rebuttal: weakened. Residual: Quota errors or browser crashes may still interrupt recovery.

Blind finders: 2

### medium / likely · Restore confirmation shows only counts and enables wrong-file overwrite · risk score 6 points

The restore dialog shows only counts, so a user may confirm the wrong backup and overwrite current data before noticing the mistake.

Blast radius: Single user's current tasks; accidental overwrite with limited recovery.

Mitigation: Show identifying details and a diff, require explicit confirmation, and provide an undo path.

Rebuttal: weakened. Residual: Current data is backed up first, but rotation may still remove the needed recovery point.

Blind finders: 1 · Lone finding: the other attackers missed this

### high / possible · Restore permits duplicate ids and corrupts task identity · risk score 6 points

A backup with duplicate ids passes restore validation; later edit or complete operations select by id and may change multiple tasks.

Blast radius: Single user's full task database after import.

Mitigation: Reject duplicate ids during restore validation and enforce unique ids on import.

Rebuttal: survived. Residual: Other malformed fields may still pass if validation remains narrow.

Blind finders: 1 · Lone finding: the other attackers missed this

### medium / possible · Read validation admits malformed tasks that crash search and edit · risk score 4 points

Validation checks only version, tasks array, id, and title, so malformed tags or status values can pass and crash UI code that assumes arrays and enums.

Blast radius: Single local user; task list or edit flow can crash until storage is repaired.

Mitigation: Validate status enum, tags array, timestamps, and item types before loading or editing.

Rebuttal: survived. Residual: Already stored malformed documents may still need repair.

Blind finders: 1 · Lone finding: the other attackers missed this

### medium / possible · Missing status enum validation admits invalid statuses · risk score 4 points

A stored status outside todo or done passes validation and can break UI assumptions.

Blast radius: Single user's task list may be filtered or misclassified.

Mitigation: Add strict status enum validation and normalize legacy values.

Rebuttal: Unruled, kept. Residual: Legacy data may still contain invalid statuses until repaired.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

### medium / possible · Unescaped UI rendering can lead to XSS · risk score 4 points

If titles or descriptions are rendered without escaping, imported or edited content can execute script in the UI.

Blast radius: Single local user's data and session.

Mitigation: Escape all user-controlled text during rendering and avoid raw HTML insertion.

Rebuttal: Unruled, kept. Residual: Unsafe rendering in future UI changes could reintroduce injection.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

### medium / possible · Exported backups are unencrypted and expose task data · risk score 4 points

Exported backups are plaintext JSON, so anyone who obtains the file can read all tasks.

Blast radius: All exported task data; readable by anyone with file or device access.

Mitigation: Warn users about plaintext exports and offer optional encryption or passphrase protection.

Rebuttal: Unruled, kept. Residual: Device or file access remains a risk even with encryption if keys are exposed.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

### high / unlikely · Three-backup rotation can exhaust recovery points · risk score 3 points

Keeping only three backups can exhaust all recovery points after repeated corruption or an unnoticed bad restore.

Blast radius: All task data for the single user if corruption is unnoticed.

Mitigation: Retain more generations or a known-good snapshot and validate before rotating out old backups.

Rebuttal: Unruled, kept. Residual: If corruption remains undetected across all retained copies, recovery may be impossible.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

Addition · Missing status enum validation admits invalid statuses: Validation does not restrict `status` to `todo` or `done`. A task with `status: "deleted"` passes validation but breaks UI filters that assume only those two values, hiding or misclassifying tasks until manual IndexedDB repair.

Addition · Three-backup rotation can exhaust all recovery points: If corruption occurs four times before the user notices, all three rotated backups and the live file are corrupt. The app starts empty per recovery table, losing all history. No mechanism preserves a known-good snapshot beyond the rotation window.

Addition · Unescaped UI rendering leads to XSS: Unescaped title or description rendered in UI can allow script injection.

Addition · Backup rotation limit risks recent data loss: Retaining only three backups may overwrite recent task data during restore, causing irreversible loss.

Addition · Exported backups are unencrypted and expose all task data: Exported backup is plaintext JSON with no encryption; anyone with access to the device or exported file can read all tasks.

Addition · Three-backup rotation can delete all good generations before corruption is noticed: Backup rotation keeps only the last 3 generations; older good copies are deleted, so undetected corruption can cycle through all backups and leave nothing to restore.

Unchallenged vectors (6): the false-positive filter did not run on these.
Missing status enum validation admits invalid statuses, Three-backup rotation can exhaust all recovery points, Unescaped UI rendering leads to XSS, Backup rotation limit risks recent data loss, Exported backups are unencrypted and expose all task data, Three-backup rotation can delete all good generations before corruption is noticed

Killed appendix · 1 vectors

- Invalid backup version causing restore abort · False positive: 2 of 2 accepted votes; weak votes: 0

  Defeating quote: On cancel or validation failure, current data is untouched

  Defeating quote: Reject bad JSON, wrong `version`, or missing `tasks`/`id`/`title`.

Status: complete

## Supporting evidence

## Target snapshot

Blow it up: using the saved plan and original question

Saved plan · Enter or F7 to view
Original question: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.
Saved plan:

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a24029-e125-7516-9328-beadb34d4ae8

- **Contest ID:** `01a2402e-6297-77c9-819a-993fb369615d`
- **Complete transcript and evidence:** in the original room, run `/export blow_it_up 01a2402e-6297-77c9-819a-993fb369615d`.



### Verbatim source


````markdown
Saved follow-up: {"mode":"blow_it_up","question":"01a2402b-369a-7453-a7c7-1e379f0514dd","plan":"01a2402c-dbb3-77e2-8a41-7aaf7cb375f1","finalEntries":[],"findings":[],"participants":["super","ultra","nano"],"leader":"super","summary":false}
````
