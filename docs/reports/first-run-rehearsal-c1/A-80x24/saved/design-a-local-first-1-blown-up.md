# Blow it up: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

8 retained consolidated findings: 2 Unruled, kept · 4 survived · 2
weakened; the worst is critical / likely · Malicious insider file
substitution leading to data tampering · risk score 12 points.

## Full result

**What survived**

Usable answers: 3/3 attackers (quorum 2); 3/3 rebuttals. Missing replies did not vote.

### critical / likely · Malicious insider file substitution leading to data tampering · risk score 12 points

A malicious insider can replace tasks.json with crafted JSON that passes schema validation but contains altered task data, leading to unauthorized task modifications or loss.

Blast radius: Compromised task data can be altered or destroyed, affecting the user's productivity and potentially causing loss of important information.

Mitigation: Treat local file substitution as outside the trust boundary or add integrity checks if tamper resistance is required.

Rebuttal: weakened. Residual: The contested source was weakened by the single-user local-file scope challenge.

Blind finders: 1 · Lone finding: the other attackers missed this

### high / likely · Import overwrites without confirmation and backup is manual · risk score 9 points

Operator error: `task import < backup.json` immediately replaces the data file with no prompt, no dry-run, no schema version field, and no timestamp comparison; a stale or wrong file silently destroys current tasks.

Blast radius: Single user who accidentally imports the wrong backup; irreversible overwrite of current tasks with no confirmation, dry-run, or version check.

Mitigation: Add confirmation, dry-run diff, schema version checks, and automatic pre-import backup.

Rebuttal: survived. Residual: Manual weekly export remains dependent on user discipline.

Blind finders: 1 · Lone finding: the other attackers missed this

### high / likely · Atomic rename assumption fails on non-POSIX filesystems · risk score 9 points

The design assumes temp-file fsync plus rename is atomic; on network or some FUSE filesystems rename may not be atomic, so a crash can leave a partial or missing file, and a leftover temp file can consume space on disk-full.

Blast radius: All tasks on non-POSIX filesystems such as NFS, SMB, Windows, or some FUSE mounts; crash mid-write can lose or corrupt tasks.json.

Mitigation: Detect filesystem capabilities, reject unsafe mounts, or use a recovery journal and fallback write strategy.

Rebuttal: survived. Residual: The added atomic-rename vector was unchallenged, so the false-positive filter did not run.

Blind finders: 1 · Lone finding: the other attackers missed this · Includes challenge-stage addition (no finder count for additions)

### high / possible · Schema-valid malicious import can replace or corrupt all tasks · risk score 6 points

A schema-valid backup file delivered by email, USB, or shared drive can be imported with `task import < backup.json`; import replaces the whole file and validates only required fields and types, allowing deletion of real tasks or insertion of convincing fake tasks.

Blast radius: All tasks on the device; importing replaces the entire task list, enabling bulk data loss, injected fake tasks, and missed deadlines.

Mitigation: Require explicit confirmation or dry-run for import, validate stronger invariants, and preserve a pre-import backup.

Rebuttal: weakened. Residual: The added malicious-import vector was unchallenged, so the false-positive filter did not run.

Blind finders: 1 · Lone finding: the other attackers missed this · Includes challenge-stage addition (no finder count for additions)

### high / possible · Last-write-wins discards concurrent task edits · risk score 6 points

The target documents last-write-wins; two simultaneous CLI invocations can both read-modify-write the same JSON file, and the later replace discards earlier changes without warning or merge.

Blast radius: All active task data for the single user; a concurrent second process can silently discard recent changes.

Mitigation: Add locking or compare-and-swap with retry, or explicitly detect concurrent modification.

Rebuttal: survived. Residual: The added last-write-wins vector was unchallenged, so the false-positive filter did not run.

Blind finders: 1 · Lone finding: the other attackers missed this · Includes challenge-stage addition (no finder count for additions)

### medium / possible · Duplicate 8-character ID prefix can mutate the wrong task · risk score 4 points

The CLI accepts 8-character UUID prefixes; with random UUID v4 IDs, two tasks can share a prefix near 10,000 tasks, so a prefix command may resolve ambiguously and mutate the wrong task.

Blast radius: Task records on the device; the user may complete or edit the wrong task, corrupting personal task state with no event log to undo.

Mitigation: Detect ambiguous prefixes and require a longer unique prefix or full ID.

Rebuttal: survived. Residual: Collision handling is not specified.

Blind finders: 1 · Lone finding: the other attackers missed this

### medium / possible · Import accepts duplicate IDs causing ambiguous future mutations · risk score 4 points

Import validates required fields and types but not UUID format or uniqueness; a backup with duplicate IDs passes validation, and later prefix commands can resolve to the wrong task.

Blast radius: All tasks after a malicious or corrupt import; subsequent edits or deletions may hit wrong records.

Mitigation: Validate UUID format and uniqueness during import.

Rebuttal: Unruled, kept. Residual: This is an addition with no challenge verdicts; the false-positive filter did not run.

Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

### low / unlikely · No file locking allows silent corruption during concurrent read/write · risk score 1 points

A long-running read such as `task list --json` may see a partially written file while another process performs atomic rename on some filesystems, returning corrupt JSON.

Blast radius: Transient read corruption for commands running during a write; no persistent damage.

Mitigation: Use read retry on parse failure or file locking where supported.

Rebuttal: Unruled, kept. Residual: This is an addition with no challenge verdicts; the false-positive filter did not run.

Source quality note: this residual was supplied unchanged for multiple findings. It is generic repeated material, not a verified per-finding explanation; review its relevance.

Blind finders: 0 · Includes challenge-stage addition (no finder count for additions)

Addition · Import accepts duplicate IDs causing ambiguous future mutations: Import validates required fields and types but not UUID format or uniqueness. A backup with duplicate IDs passes validation; later prefix commands resolve to the wrong task.

Addition · No file locking allows silent corruption during concurrent read/write: A long-running `task list --json` reading the file while another process does atomic rename can see a partially written file on some filesystems (e.g., NFS), returning corrupt JSON.

Addition · Malicious import injects fake tasks: An attacker can craft a schema-valid JSON that deletes all tasks or inserts fake tasks with incorrect due dates.

Addition · Atomic rename is not atomic on network or FUSE filesystems: The target promises atomic temp-file fsync-rename, but rename is not atomic on NFSv3, SMB, and some FUSE mounts; a crash mid-write can leave a partial or missing tasks.json, and a leftover temp file can consume space when the disk is full.

Addition · Last-write-wins discards concurrent task edits: The target documents concurrent edits as last-write-wins; two simultaneous CLI invocations both read-modify-write the same JSON file, and the later atomic replace discards the earlier changes with no warning or merge.

Unchallenged vectors (5): the false-positive filter did not run on these.
Import accepts duplicate IDs causing ambiguous future mutations, No file locking allows silent corruption during concurrent read/write, Malicious import injects fake tasks, Atomic rename is not atomic on network or FUSE filesystems, Last-write-wins discards concurrent task edits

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
- **Date:** 2026-12-04
- **Session:** 01a23fd0-8882-7282-b9a6-dede2138e6ca

- **Contest ID:** `01a23fd3-4619-730a-adc8-1a63f2b7cfaa`
- **Complete transcript and evidence:** in the original room, run `/export blow_it_up 01a23fd3-4619-730a-adc8-1a63f2b7cfaa`.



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


### Verbatim source


````markdown
Saved follow-up: {"mode":"blow_it_up","question":"01a23fd1-5130-7115-a4a9-3d1488e876f0","plan":"01a23fd2-27af-7252-89c5-19be5d18e910","finalEntries":[],"findings":[],"participants":["super","ultra","nano"],"leader":"ultra","summary":false}
````
