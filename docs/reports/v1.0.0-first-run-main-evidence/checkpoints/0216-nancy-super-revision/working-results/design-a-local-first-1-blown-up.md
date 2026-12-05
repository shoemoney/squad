# Blow it up: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

7 retained consolidated findings: 2 Unruled, kept · 4 survived · 1
weakened; the worst is critical / likely · CSP blocks inline module
script and prevents startup · risk score 12 points.

## Full result

**What survived**

Usable answers: 3/3 attackers (quorum 2); 3/3 rebuttals. Missing replies did not vote.

### critical / likely · CSP blocks inline module script and prevents startup · risk score 12 points

The CSP declares script-src 'self' while the implementation inlines a module script. Without unsafe-inline, a nonce, or a hash, browsers refuse to execute the inline module.

Blast radius: Every user opening task.html may find the app does not run; no tasks can be added, viewed, searched, or exported.

Mitigation: Allow inline scripts with a hash or nonce, move JavaScript to an external same-origin file, or adjust CSP accordingly.

Rebuttal: survived. Residual: Some duplicate sources are unchallenged additions; fewer than two verdicts means the false-positive filter did not run for them.

Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.

Blind finders: 1 · Lone finding: the other attackers missed this · Includes challenge-stage addition (no finder count for additions)

### high / likely · File System Access API unavailable on file:// breaks backup/restore · risk score 9 points

The target promises file:// operation and File System Access API backup/restore, but that API is unavailable or errors on file:// origins in major browsers. Export and Import therefore fail on the simplest deployment path.

Blast radius: Any user running the app via file:// cannot export or import backups, defeating restore and trapping data in one browser profile.

Mitigation: Use a file:// compatible download/upload fallback, or explicitly require localhost/static hosting for backup and restore.

Rebuttal: survived. Residual: Some duplicate sources are unchallenged additions; fewer than two verdicts means the false-positive filter did not run for them.

Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.

Blind finders: 1 · Lone finding: the other attackers missed this · Includes challenge-stage addition (no finder count for additions)

### high / possible · Unsigned backups allow forged future timestamps to overwrite tasks · risk score 6 points

Backups are unsigned and lack integrity or authorship binding. A person with device access can craft a .tasks.json with spoofed IDs and future updatedAt values, then import in Merge mode; the newer timestamp rule lets forged records overwrite legitimate tasks.

Blast radius: The single user's task data integrity; imported backups cannot be trusted and fabricated tasks are indistinguishable from real ones.

Mitigation: Sign or authenticate backups, validate timestamp bounds, and record provenance or an audit trail for imported records.

Rebuttal: survived. Residual: Even with validation, a trusted local user may still modify backup files before import.

Blind finders: 1 · Lone finding: the other attackers missed this

### high / possible · Replace import can wipe data before completion · risk score 6 points

Replace mode can clear existing rows before bulk import completes. If validation passes but bulkPut later fails, no atomic transaction spans replacement and import, leaving an empty or partial database.

Blast radius: The single local user can lose the entire task history with no rollback if import fails after replacement begins.

Mitigation: Stage imports in a temporary store or transaction and swap only after all writes succeed; retain an automatic pre-import snapshot.

Rebuttal: survived. Residual: A pre-existing export may reduce loss, but the target does not guarantee one exists.

Blind finders: 1 · Lone finding: the other attackers missed this

### high / possible · Backup schema version inconsistency breaks migration · risk score 6 points

The migration path says backups include schemaVersion, but the stated backup format is only a JSON array of Task objects. Import version detection is therefore undefined and may misapply migrations or reject valid files.

Blast radius: Users may be unable to restore backups across versions, causing upgrade-time data loss or rejection of valid backups.

Mitigation: Define a versioned wrapper format and specify import detection and migration behavior for missing or unknown versions.

Rebuttal: Unruled, kept. Residual: Unchallenged addition; fewer than two verdicts means the false-positive filter did not run.

Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

### medium / likely · Service Worker cache-first without versioning serves stale HTML · risk score 6 points

A cache-first service worker for task.html without versioning or update checks can keep serving stale HTML after deployment. clients.claim() does not invalidate the cached page.

Blast radius: Users may run outdated code with bugs or missing features until manual cache clearing.

Mitigation: Add a cache version, update check, or navigation bypass so new deployments replace cached HTML.

Rebuttal: Unruled, kept. Residual: Unchallenged addition; fewer than two verdicts means the false-positive filter did not run.

Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

### medium / possible · IndexedDB quota overflow requires manual recovery · risk score 4 points

IndexedDB quota overflow can occur after many tasks are added. The app detects the error and offers export plus Clear completed, but recovery depends on user action and does not automatically reduce storage pressure.

Blast radius: User data may become temporarily inaccessible until manual export and deletion of completed tasks.

Mitigation: Add automatic cleanup prompts, quota preflight checks, and clearer recovery guidance before writes fail.

Rebuttal: weakened. Residual: The target provides detection and recovery controls, so demonstrated data loss is not established.

Blind finders: 1 · Lone finding: the other attackers missed this

Addition · Backup schema version inconsistency breaks migration: Migration Path states backup includes `schemaVersion` but Data Model and backup format show only Task array. Export writes schema version but format is undefined — could be wrapper object or array property. On import, version detection fails, causing migrator to misapply transformations or reject valid backups.

Addition · Service Worker cache-first without versioning serves stale HTML: Cache-first strategy with no version key or update check means updated task.html stays cached until SW lifecycle evicts it. User sees old version indefinitely. `self.clients.claim()` on activate only takes control, doesn't invalidate cache. No `fetch` handler logic to check for updates or skip cache on navigation.

Addition · Inline module script violates declared CSP and blocks execution: The file is assembled with inline `<script type=module>` while CSP declares `script-src 'self'`; without `'unsafe-inline'`, a nonce, or a hash, browsers refuse to execute the inline module, so the tracker never starts.

Addition · File System Access API backup/restore unavailable on file://: The overview promises file:// operation plus File System Access API backup/restore, but that API is unavailable or errors on file:// origins in major browsers. Export and Import fail for the simplest deployment path.

Addition · File System Access API unavailable on file://: User opening task.html directly cannot use Export/Import because API unavailable on file://, making backup/restore impossible.

Addition · CSP blocks inline script, app cannot start: Inline module script blocked by CSP, preventing app execution.

Unchallenged vectors (6): the false-positive filter did not run on these.
Backup schema version inconsistency breaks migration, Service Worker cache-first without versioning serves stale HTML, Inline module script violates declared CSP and blocks execution, File System Access API backup/restore unavailable on file://, File System Access API unavailable on file://, CSP blocks inline script, app cannot start

Killed appendix · 0 vectors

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
- **Date:** 2026-12-05
- **Session:** 01a245d9-fd91-7638-af55-82e6e3a65c2e

- **Contest ID:** `01a245dd-410e-740d-b3d0-613c703800f8`
- **Complete transcript and evidence:** in the original room, run `/export blow_it_up 01a245dd-410e-740d-b3d0-613c703800f8`.



### Verbatim source


````markdown
Saved follow-up: {"mode":"blow_it_up","question":"01a245da-cad7-74be-9658-ae4310adbf8d","plan":"01a245db-94c7-77f9-84d7-981a4a2c9073","finalEntries":[],"findings":[],"participants":["super","ultra","nano"],"leader":"ultra","summary":false}
````
