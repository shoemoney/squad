# Bass ackwards prd: Design a local-first task tracker for one person. It must work offline, let users add, edit, complete and search tasks, and export a backup they can restore. Keep the first version small. Include concrete acceptance tests, failure recovery, and an implementation plan.

This bass ackwards prd stopped before it produced a final result.
Everything it had produced by then is listed below; nothing here is a
verdict. judge, nano had excluded replies; see participation details.

> **PARTIAL — stopped before completion.** This is what the contest had produced; it is not a final result.

## What exists so far

### Participation details

- judge returned an unusable reply; that reply did not contribute to the result.
- nano returned an unusable reply; that reply did not contribute to the result.
### Local-First Task Tracker v1 PRD

A PRD with 2 milestones and 7 acceptance checks.
PRD structure checks passed: 4/4.

#### Overview

Original request: design a small local-first task tracker for one person, working offline, supporting add, edit, complete, search, backup export, restore, concrete acceptance tests, failure recovery, and an implementation plan. Current patched baseline is a single Go binary storing one checksummed JSON file. The plan covers atomic writes, UUID/date validation, complete CLI CRUD/search, prefix errors, import/export with confirmation and merge, validate repair, optimistic concurrency, stale temp cleanup, failure recovery, acceptance suite, and release docs. Surviving atomic-filesystem, integrity, retry, partial-read, and merge risks remain open for verification.

#### Requirements

- Search matches case-insensitive substrings across titles and tags.
- Export produces valid backup; import restores tasks after deletion with confirmation.
- User adds, lists, completes, and reopens a task while offline.
- Edit task title and tags via prefix ID, verify atomic update in list --json
- Import rejects malformed JSON, duplicate IDs, bad dates, and temporal violations.
- Validate --repair recovers a corrupt tasks.json from pre-import backup.
- Zero-match and ambiguous ID prefixes produce explicit errors, not silent no-ops.

#### Definition of done

- Done item 1 — Search matches case-insensitive substrings across titles and tags. (verified by: task search returns matching tasks case-insensitively; support: 3 members)
- Done item 2 — Export produces valid backup; import restores tasks after deletion with confirmation. (verified by: task export and task import round-trip succeeds; support: 3 members)
- Done item 3 — User adds, lists, completes, and reopens a task while offline. (verified by: CLI add/list/done/undone commands run offline successfully; support: 2 members)
- Done item 4 — Edit task title and tags via prefix ID, verify atomic update in list --json (verified by: jq JSON query; support: 2 members)
- Done item 5 — Import rejects malformed JSON, duplicate IDs, bad dates, and temporal violations. (verified by: task import rejects invalid payloads with errors; support: 2 members)
- Done item 6 — Validate --repair recovers a corrupt tasks.json from pre-import backup. (verified by: task validate --repair restores file; task list works; support: 2 members)
- Done item 7 — Zero-match and ambiguous ID prefixes produce explicit errors, not silent no-ops. (verified by: bad prefix commands return explicit errors; support: 2 members)

#### Dependency order

**Critical path:** Task 1 → Task 2 → Task 3 → Task 8 → Task 9 → Task 13 → Task 14

**Can run in parallel:**
- Level 1: Task 1
- Level 2: Task 2
- Level 3: Task 3, Task 4, Task 6
- Level 4: Task 5, Task 7, Task 8
- Level 5: Task 9, Task 10
- Level 6: Task 11, Task 12, Task 13
- Level 7: Task 14

#### Milestones

##### Milestone 1 — Core offline task tracker

**Goal:** Deliver an offline single-user Go task binary with atomic storage, complete CRUD, search, and integrity checks.
**Serves:** Done item 1, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7

###### Phase 1 of milestone 1 — Foundation and storage

- [ ] Task 1 — Creates: Go module, data-dir path. complete the stdlib-only single-binary scaffold and resolve ~/.local/share/task. (owner: dev; needs: Consumes: none. Go toolchain and writable data directory available.; after: No prerequisites; done: Done item 3; risk: Missing toolchain blocks build.)
- [ ] Task 2 — Creates: atomic tasks.json writer, per-task checksums. Implement same-dir temp, fsync, rename, Windows MoveFileEx, startup probe, SHA256 for failure recovery. (owner: dev; needs: Consumes: Go module, data-dir path.; after: Task 1; done: Done item 3, Done item 4; risk: Atomic rename may fail on non-POSIX or multi-volume filesystems.)
- [ ] Task 3 — Creates: task schema, UUID v4, date rules. Define schemaVersion v1, RFC3339 UTC timestamps, local due dates, temporal checks. (owner: dev; needs: Consumes: atomic tasks.json writer.; after: Task 2; done: Done item 5, Done item 6; risk: Date or UUID validation gaps can corrupt state.)
- [ ] Task 4 — Creates: same-filesystem temp verification and cross-volume fallback checks. Use os.CreateTemp(dataDir), probe actual write path, MoveFileEx fallback, document limits. (owner: dev; needs: Consumes: atomic tasks.json writer.; after: Task 2; done: Done item 3, Done item 4; risk: Probe may pass on wrong filesystem if write path differs.)

###### Phase 2 of milestone 1 — CLI and resilience

- [ ] Task 5 — Creates: core CLI, prefix errors, JSON output. complete add/list/done/undone/edit/search, case-insensitive search, 8-char prefix errors, --json. (owner: dev; needs: Consumes: task schema, atomic tasks.json writer.; after: Task 2, Task 3; done: Done item 1, Done item 3, Done item 4, Done item 7; risk: Prefix ambiguity or stale reads can mutate wrong task.)
- [ ] Task 6 — Creates: checksum concurrency, retry policy, stale-temp cleanup. Replace advisory locks with optimistic compare-and-swap, exponential backoff with jitter, parse retry, startup temp cleanup for failure recovery. (owner: dev; needs: Consumes: atomic tasks.json writer, per-task checksums.; after: Task 2; done: Done item 4; risk: Optimistic retries may be too aggressive on network filesystems.)
- [ ] Task 7 — Creates: adaptive retry policy. Make cap configurable, detect filesystem latency, scale backoff, document high-latency mount behavior. (owner: dev; needs: Consumes: checksum concurrency, retry policy.; after: Task 6; done: Done item 4; risk: High-latency mounts may still cause spurious concurrent modification errors.)

##### Milestone 2 — Recovery, verification, and release

**Goal:** Complete backup restore, repair, acceptance verification, and v1 release with surviving risks documented.
**Serves:** Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7

###### Phase 1 of milestone 2 — Backup and recovery

- [ ] Task 8 — Creates: export command, import command, pre-import backups. Validate schema, UUID, dates, temporal order; add dry-run, confirmation, merge, rotation max 5 for recovery. (owner: dev; needs: Consumes: task schema, atomic tasks.json writer.; after: Task 2, Task 3; done: Done item 2, Done item 5; risk: Import can discard post-export tasks unless merge is used.)
- [ ] Task 9 — Creates: validate repair. Detect corrupt tasks.json, restore from pre-import backup, verify per-task checksums; complete failure recovery. (owner: dev; needs: Consumes: import command, pre-import backups.; after: Task 8; done: Done item 6; risk: Repair fails if backup missing or checksum mismatch persists.)
- [ ] Task 10 — Creates: import default merge and explicit replace safeguard. Union by ID, newer updated wins, warn before replace, dry-run timestamp comparison. (owner: dev; needs: Consumes: import command, pre-import backups.; after: Task 8; done: Done item 2, Done item 5; risk: Explicit replace can still discard newer tasks if user ignores warning.)
- [ ] Task 11 — Creates: file-level integrity metadata. Store SHA256 of canonical tasks array in schemaVersion object, verify every read, integrate validate --repair. (owner: dev; needs: Consumes: validate repair, task schema.; after: Task 9, Task 3; done: Done item 6; risk: Canonicalization mismatch may cause false integrity failures.)
- [ ] Task 12 — Creates: startup validation hook. Run optional schema, checksum, date validation at start; offer --repair from backup. (owner: dev; needs: Consumes: validate repair.; after: Task 9; done: Done item 6; risk: Startup validation may block commands if repair unavailable.)

###### Phase 2 of milestone 2 — Acceptance and release

- [ ] Task 13 — Creates: acceptance script. Run D1-D7 cases for complete CRUD, edit, search, round-trip, invalid import, failure recovery, prefix errors. (owner: qa; needs: Consumes: core CLI, export command, import command, validate repair.; after: Task 5, Task 8, Task 9; done: Done item 1, Done item 2, Done item 3, Done item 4, Done item 5, Done item 6, Done item 7; risk: Acceptance gaps may hide regressions.)
- [ ] Task 14 — Creates: README, completions, release tag, risk register. Document backup philosophy, lock-less limits, accepted local-adversary scope, surviving risks, complete v1.0.0. (owner: lead; needs: Consumes: acceptance script.; after: Task 13; done: Done item 3; risk: Documentation may omit surviving risks or accepted scope.)

#### Open questions

- Verify readers reject partial JSON during crash and retry succeeds; F30.

#### Risks addressed

Final mitigation requirements are specified by the tasks above. Imported finding dispositions are historical evidence, not assertions about the final design or verified implementation.

#### Risks still open

- Acceptance gaps may hide regressions.
- Atomic rename may fail on non-POSIX or multi-volume filesystems.
- Canonicalization mismatch may cause false integrity failures.
- Date or UUID validation gaps can corrupt state.
- Documentation may omit surviving risks or accepted scope.
- Explicit replace can still discard newer tasks if user ignores warning.
- High-latency mounts may still cause spurious concurrent modification errors.
- Import can discard post-export tasks unless merge is used.
- Missing toolchain blocks build.
- Optimistic retries may be too aggressive on network filesystems.
- Prefix ambiguity or stale reads can mutate wrong task.
- Probe may pass on wrong filesystem if write path differs.
- Repair fails if backup missing or checksum mismatch persists.
- Startup validation may block commands if repair unavailable.

#### Appendix

##### Historical review evidence

These imported dispositions describe earlier revisions. Final tasks govern the build; earlier limits, designs and dispositions are not current requirements or verified results.

###### Previously marked addressed

- **Import overwrites without confirmation and backup is manual:** Operator error: `task import < backup.json` immediately replaces the data file with no prompt, no dry-run, no schema version field, and no timestamp comparison; a stale or wrong file silently destroys current tasks. Raised by ultra. fixed: `import` now requires `--yes` or interactive confirmation; `--dry-run` shows diff; automatic pre-import backup `tasks.json.pre-import-<timestamp>` created before replace.
- **Atomic rename assumption fails on non-POSIX filesystems:** The design assumes temp-file fsync plus rename is atomic; on network or some FUSE filesystems rename may not be atomic, so a crash can leave a partial or missing file, and a leftover temp file can consume space on disk-full. Raised by super, ultra. fixed: Startup probes `rename` atomicity via test write. On non-POSIX, uses write-to-new-file + `fsync` + `rename` fallback and warns once. Documented in README.
- **Schema-valid malicious import can replace or corrupt all tasks:** A schema-valid backup file delivered by email, USB, or shared drive can be imported with `task import < backup.json`; import replaces the whole file and validates only required fields and types, allowing deletion of real tasks or insertion of convincing fake tasks. Raised by nano, super. fixed: Same as F2: confirmation, dry-run, pre-import backup. Plus schema validates UUID format and uniqueness (F7), preventing injected fake tasks with duplicate IDs.
- **Last-write-wins discards concurrent task edits:** The target documents last-write-wins; two simultaneous CLI invocations can both read-modify-write the same JSON file, and the later replace discards earlier changes without warning or merge. Raised by nano, super. fixed: File locking (`flock`/`LockFileEx`) held for entire read-modify-write cycle. Retry 3× with 50 ms backoff on contention; then fail with "concurrent modification". Last-write-wins eliminated.
- **Duplicate 8-character ID prefix can mutate the wrong task:** The CLI accepts 8-character UUID prefixes; with random UUID v4 IDs, two tasks can share a prefix near 10,000 tasks, so a prefix command may resolve ambiguously and mutate the wrong task. Raised by super. fixed: Prefix resolution scans all tasks; if >1 match, errors "ambiguous prefix, use more characters or full ID". No silent wrong-task mutation.
- **Import accepts duplicate IDs causing ambiguous future mutations:** Import validates required fields and types but not UUID format or uniqueness; a backup with duplicate IDs passes validation, and later prefix commands can resolve to the wrong task. Raised by ultra. fixed: Import validates each `id` is valid UUID v4 (regex) and unique across the array. Duplicate or malformed IDs reject with clear error.
- **No file locking allows silent corruption during concurrent read/write:** A long-running read such as `task list --json` may see a partially written file while another process performs atomic rename on some filesystems, returning corrupt JSON. Raised by ultra. fixed: Readers acquire shared lock; writers exclusive lock. On filesystems without locking, readers retry parse up to 3× on JSON failure. No silent corruption.
- **File locking fails on network/cloud filesystems:** Plan uses flock/LockFileEx for RMW; NFS/SMB often ignore or break locks, causing silent concurrent corruption Raised by super, ultra. Removed advisory locks entirely. Uses optimistic concurrency with per-task SHA256 checksums which works on NFS, SMB, and synced folders without filesystem locking.
- **No integrity check on tasks.json:** tasks.json contains no hash or signature; a local adversary can edit the file silently, altering task data without detection. Raised by nano, super. Each task stores SHA256 checksum of its canonical JSON. Verified on every read; mismatch causes error with task ID.
- **Non-atomic rename on non-POSIX filesystems:** Rename after fsync is assumed atomic only on POSIX; on non‑POSIX it may not be atomic, causing partial writes and data loss. Raised by nano. Same as R5 — Windows uses MoveFileEx; non-POSIX fallback documented. Probe resolves symlinks to test actual filesystem.
- **Lock retry timeout too short for network filesystems:** 3 retries × 50 ms = 150 ms max wait; NFS/SMB latency spikes exceed this, causing false 'concurrent modification' errors Raised by super, ultra. Retry increased to 5 attempts with exponential backoff (50ms base, 2s cap) plus 0-50ms jitter.
- **No startup validation of existing tasks.json:** Corrupted or hand-edited file causes parse error on every command; no recovery except import from backup Raised by super, ultra. Added `task validate` command that runs schema validation, checksum verification, and date logic checks at startup (opt-in) or on demand. `--repair` flag auto-recovers from backup.
- **Python is not a stdlib-only single binary:** §1 promises a single binary and §9 gives a Python LoC count, but stdlib-only Python is an interpreted script requiring an interpreter, not a binary. Raised by super. Implementation is Go single binary (~550 LoC). Python removed entirely.
- **No writer fallback on lock-less filesystems:** §5 gives readers a no-lock retry fallback but no writer fallback; concurrent writers on NFS-like filesystems suffer lost updates. Raised by super. Writer fallback is optimistic checksum concurrency — no locks needed on any filesystem.
- **Timezone-dependent due-date logic yields wrong results:** Due stored as YYYY-MM-DD; --due-today/--overdue compare to system date; travel or TZ change shifts boundaries silently Raised by ultra. Due dates stored as YYYY-MM-DD local date; compared using user's locale at runtime. Created/updated/completed stored as RFC3339 UTC. No midnight/DST ambiguity.
- **File locking unavailable on lock‑less filesystems:** Plan relies on flock/LockFileEx; on filesystems without advisory locks readers and writers can interleave, corrupting the JSON. Raised by nano. Same as R8 — no filesystem locks required; optimistic checksums work everywhere.
- **Shared-lock readers starve exclusive writers:** Readers acquire shared lock for entire read; writers need exclusive lock. Continuous reads block writers indefinitely with no fairness. Raised by ultra. No reader/writer locks at all. Readers never block writers; writers use checksum compare-and-swap.
- **Stale crash temp files never cleaned:** Crash mid-write leaves a temp file; startup performs atomicity probe but never scans or removes orphaned temp files, which accumulate. Raised by super, ultra. Startup cleanup deletes `tasks.json.tmp.*` files older than 1 hour in the data directory.
- **Pre-import backups accumulate indefinitely:** tasks.json.pre-import-&lt;timestamp&gt; created on every import; no rotation/cleanup; disk fills over time Raised by super, ultra. Pre-import backups rotated with maximum of 5 kept; oldest deleted when new backup created.
- **No schema versioning or migration path:** Single JSON array with fixed fields; any future field addition breaks load or requires manual edit of all tasks Raised by nano, ultra. Added `schemaVersion` field at file root (v1) with migration skeleton for future versions.
- **Zero-match ID prefix behavior unspecified:** §4/F6 only errors when a prefix matches >1 task; what happens when it matches zero tasks is undefined, risking silent no-ops. Raised by super. Zero-match prefix returns explicit error "no task matches" instead of silent no-op.
- **Import accepts malformed date strings:** Import schema checks types, UUID v4 and uniqueness but not ISO date format; due/created/updated values like not-a-date are accepted. Raised by super. Import validates all date fields against RFC3339 (timestamps) and YYYY-MM-DD (due) formats; rejects malformed dates.
- **Import allows completed before created:** Schema validates fields, types, UUID v4, and uniqueness but not that completed is not earlier than created. Raised by super. Import validates `completed` ≥ `created` and `updated` ≥ `created`; rejects temporal violations.
- **Search misses mixed-case matches:** Search is substring match on title and tags with no case folding; query oat milk misses Oat Milk. Raised by super. Search uses case-insensitive substring match on title and tags (Unicode-aware).
- **Dry-run shows diff counts without validating import data:** --dry-run reports added/removed/changed but doesn't run full schema validation (UUID, date formats) on the import payload. Raised by ultra. `--dry-run` runs complete schema validation (UUID, dates, temporal order, checksums) before computing diff.
- **Atomicity probe leaves test files uncleaned:** Probe writes test files to check rename atomicity but plan specifies no cleanup on success, failure, or interruption. Raised by ultra. Atomicity probe uses `defer os.Remove(testFile)` to clean up test files on success, failure, and interruption.

###### Previously marked open

- **Malicious insider file substitution leading to data tampering:** A malicious insider can replace tasks.json with crafted JSON that passes schema validation but contains altered task data, leading to unauthorized task modifications or loss. Raised by nano. accepted: Malicious insider with local filesystem access is outside the trust boundary for a single-user local-first tool. No integrity checks added; documented in README that `tasks.json` is trusted user data.
- **Atomicity probe may test wrong filesystem via symlinks:** Startup probe writes test file in data dir; if ~/.local/share/task is a symlink/mount, probe tests target FS not actual storage FS Raised by nano, super, ultra. Atomicity probe writes to `filepath.EvalSymlinks(dataDir)` to test actual filesystem, not symlink target.
- **Windows rename fallback not atomic:** Plan fallback write-to-new-file + fsync + rename; on Windows rename over existing file not atomic, crash mid-rename loses data Raised by nano, super, ultra. Windows atomic write uses `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH` for true atomic replace.
- **Temp file may cross filesystem boundary breaking atomic rename:** Plan says 'temp file → fsync → rename' but doesn't mandate same-directory temp; if $TMPDIR differs from data dir, rename not atomic. Raised by nano, ultra. Temp file created via `os.CreateTemp(dataDir, "tasks.json.tmp.*")` guaranteeing same filesystem.
- **Atomic rename may fail on non‑POSIX:** Temp file may cross filesystem boundary breaking atomic rename Raised by nano. Raised after revision; not yet handled.
- **Windows rename fallback not atomic on multi‑volume:** Windows rename fallback not atomic on multi‑volume filesystems Raised by nano. Raised after revision; not yet handled.
- **Import discards tasks added after export:** import replaces the whole live file with the imported array; any tasks created between export and import are lost with no merge or warning. Raised by nano, super. Added `import --merge` mode that unions tasks by ID, keeping newer `updated` timestamp. Default replace requires confirmation.
- **Fixed 50ms lock backoff causes thundering herd:** Retries 3× with 50ms fixed delay; contended processes synchronize retries, increasing contention instead of resolving it. Raised by nano, ultra. Exponential backoff with jitter (0-50ms) prevents synchronized retries/thundering herd.
- **File locking not universally available:** `flock`/`LockFileEx` may be missing or advisory on some OS, so concurrent writers can overwrite the file without detection. Raised by nano, ultra. No advisory locks used. Optimistic checksum concurrency works without any filesystem locking, including lock-less filesystems.
- **Windows rename fallback not atomic on multi‑volume filesystems:** Windows MoveFileEx may fail to replace existing file atomically on multi‑volume or locked files, causing partial writes Raised by nano. Raised after revision; not yet handled.
- **Optimistic checksum locking too aggressive:** Lock retry timeout too short for network filesystems Raised by nano. Raised after revision; not yet handled.
- **No overall integrity check on tasks.json:** No integrity check on tasks.json Raised by nano. Raised after revision; not yet handled.
- **Partial JSON reads during crash:** If a crash occurs after writing but before atomic rename, readers may load an incomplete JSON file, leading to parse errors or corrupted state. Raised by nano. Readers verify per-task checksums on every parse. Parse failure triggers 3 retries with 10ms delay. Partial/corrupt reads rejected.

##### Single-source done items

- Editing a task updates title, tags, and due date; list shows mutated values.
- Concurrent writers cause checksum conflict failure instead of silent overwrite.
- Import --dry-run shows diff counts, answering n aborts without modifying current tasks
- Import creates pre-import backup rotated to max 5 files in data directory
- task add "Offline test" --due 2025-01-01; task list --all | grep -q "Offline test"
- echo 'bad json' | task import 2>&1 | grep -q "invalid JSON"

##### Checks

- Every line maps to DoD: true
- Every DoD item served: true
- No missing dependency: true
- No dependency cycle: true
- Uncovered DoD: None

##### Original request, dependency and review checks

Named request terms are covered by requirements or tasks. This lexical check does not establish semantic completeness.

##### PRD stage accounting

Provider-reported cost for this PRD stage at save: $0.000000. Source: reconciled attempt ledger; excludes earlier chain stages. Unresolved receipts: 0.

##### Provenance

- Core offline task tracker: nano, super, ultra — Merged core, storage, CLI, and resilience nodes from all trees.
- Recovery, verification, and release: nano, super, ultra — Merged import, repair, acceptance, documentation, and release nodes from all trees.

##### Changes after review

- R1:A1 (ultra): Adds explicit same-filesystem temp and actual-write-path probe fallback verification.
- R1:A2 (ultra): Adds adaptive or configurable retry cap for high-latency network filesystems.
- R1:A3 (ultra): Makes merge default with explicit replace warning and timestamp dry-run.
- R1:A4 (ultra): Adds file-level checksum and removes answered integrity/retry/import/atomic open questions.
- R3:gap startup validation (nano): Adds optional startup validation with repair recovery hook.

## Run details

### How this was produced

- **Members:** nano, super, ultra
- **Cost:** $0.00
- **Date:** 2026-12-04
- **Session:** 01a23fd0-8882-7282-b9a6-dede2138e6ca

- **Contest ID:** `01a23fea-2941-7307-93cb-868e0c77f47e`
- **Complete transcript and evidence:** in the original room, run `/export bass_ackwards_prd 01a23fea-2941-7307-93cb-868e0c77f47e`.



### Verbatim source


- - **Windows rename fallback not atomic:** Plan fallback write-to-new-file + fsync + rename; on Windows rename over existing file not atomic, crash mid-rename loses data Raised by nano, super, ultra. Windows atomic write uses `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH` for true atomic replace.
- - R3:GAP_STARTUP_VALIDATION (nano): Adds optional startup validation with repair recovery hook.

### Verbatim source

- - **Windows rename fallback not atomic:** Plan fallback write-to-new-file + fsync + rename; on Windows rename over existing file not atomic, crash mid-rename loses data Raised by nano, super, ultra. Windows atomic write uses `MoveFileEx` with `MOVEFILE_REPLACE_EXISTING|MOVEFILE_WRITE_THROUGH` for true atomic replace.
