# Squad pre-1.0 upgrade-path review

Read-only review, 2026-12-04. No build, Cargo invocation, test execution, application launch, provider request, repository edit, or push was performed. The only authored deliverable is this report. “Verified” below means every migration step was read, not that fault-injection tests passed.

Reviewed immutable snapshots:

- `origin/wip/batch-next`: `4b6730e4bb1d87ff75f1d402648d10afa35fd95d` (the detached checkout in `/home/shoemoney/squad-review3/repo`).
- `origin/docs/v1.0.0-final-sync`: `def2d3239071031b6057ee14d1f44744acf4ca48`.
- `origin/fix/v1.0.0-spend-admission`: `50869891e5f9b747e1652be83c7684098cf7df9e`.
- Newest published beta tag: `v0.9.0-beta.1`; newest stable: `v0.8.0`. Both write schema 26. Internal milestone tags such as `wave11-integrated` are not numbered published releases.

Four material findings/limitations: **4 certain, 0 likely, 0 possible**. They are ordered by saved-data recovery exposure first, then monetary exposure, then interruption of pending work. There is **no demonstrated automatic deletion or half-schema corruption** in the migration itself. The first finding is an acknowledged design limitation, not a contradiction of the corrected docs.

## Findings, ordered by loss/exposure

### 1. Opening an existing beta session makes it incompatible with the beta without creating a recovery copy — certain

**Source:** [writer.rs:56](crates/squad-store/src/writer.rs:56), [schema.rs:178](crates/squad-store/src/schema.rs:178), [0027_session_lifecycle.sql:1](crates/squad-store/migrations/0027_session_lifecycle.sql:1), [main.rs:633](crates/squad-cli/src/main.rs:633).

**Sequence:** a beta already using `sessions/<UUID>/squad.db` is resumed with the candidate; the writer creates `session_lifecycle`, inserts its singleton, and commits `user_version=27`. It never creates a `.bak`, timestamped copy, or `.pre-sessions` copy of this session. The root writer-version marker is advisory application metadata, not a backup. There is no schema-upgrade/backup notice in this migration. Normal model/setup notices are unrelated. An untouched second session remains schema 26 until opened for writing or managed by a command that migrates it.

**User/on disk:** normal launch can succeed with no migration disclosure. Reopening that same database with the beta fails (finding 4). Data remains available to the candidate. Without an external backup there is no supported automatic way to put the upgraded session back into the beta; restoring an older whole-directory copy necessarily discards intervening sessions, results, ledger entries and changes unless separately retained. This is recoverability exposure, not proof that startup loses conversation rows.

**Should happen:** retain the corrected pre-upgrade documentation and show the compatibility boundary before the first irreversible-for-old-code write; ideally create a durable private snapshot or clearly name the required external backup. Do not imply `squad.db.pre-sessions` exists for a beta session.

**Smallest test:** an offline populated schema-26 session, candidate writer open, assert schema 27 and unchanged conversation/ledger rows; assert an explicit upgrade notice and a readable schema-26 recovery snapshot if automatic backup is the intended policy. Also reopen the recovery copy with the actual beta code. Current source has synthetic v26 lifecycle coverage, but not an automatic-backup contract.

### 2. A saved same-day higher spending limit overrides a newly lowered settings limit on batch-next — certain

**Source:** [config.rs:786](crates/squad-protocol/src/config.rs:786), [router/mod.rs:283](crates/squad-core/src/router/mod.rs:283), [router/mod.rs:611](crates/squad-core/src/router/mod.rs:611), [accounting.rs:1048](crates/squad-store/src/accounting.rs:1048).

**Sequence:** previously approve $5 for today in a session; this persists a `system.notice` code `DAILY_LIMIT_OVERRIDE:<local-day>:5000000`. Close it, change `SQUAD_DAILY_MAX_USD` to $1 (or zero), then reopen the same session on the same local day. The loader reads the new setting correctly, but `effective_daily_max` takes the last persisted override instead of the configured value. Admission can therefore use the old $5 cap. No special warning says the newly configured cap was superseded; ordinary budget output can show the effective higher amount.

**User/on disk:** no data is erased. The old notice survives the schema migration unchanged; the configured spending protection is bypassed for that session/day. This is the dangerous “silently ignored limit” case, although it is an accounting precedence bug, not a renamed setting. It is inherited behavior exposed by upgrade/reopen.

**Should happen:** a persisted choice may lower today's configured cap, but a raise above the current configuration needs approval in this open connection. The spend-admission branch implements precisely that with a temporary `approved_daily_limits` table and `.min(configured)` for historical overrides ([fix accounting.rs:1168](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/crates/squad-store/src/accounting.rs#L1168)); it is not in reviewed batch-next.

**Smallest test:** save the $5 override, close/reopen with a $1 configuration, and try admitting a $2 reservation without making a provider call. It must refuse; a new explicit raise must then work. The fix branch already contains this regression ([daily_limit_reopen.rs:54](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/crates/squad-core/tests/daily_limit_reopen.rs#L54)); read, not run here.

### 3. Spend-admission introduces a scheduling compatibility boundary at the same schema number — certain

**Source:** [fix work.rs:194](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/crates/squad-store/src/work.rs#L194), [fix accounting.rs:465](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/crates/squad-store/src/accounting.rs#L465), [fix accounting.rs:520](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/crates/squad-store/src/accounting.rs#L520), [branch report:26](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/docs/reports/v1.0.0-spend-admission.md#L26).

**Sequence:** beta/batch-next queues work, but exits before its provider attempt starts. Its `scheduling_meta` lacks `selectedPriceClass` and `selectedPriceModel`. Start the spend-admission build and resume. There is **no backfill migration and no version bump**; current schema remains 27. New insertion records the class/model, but existing rows are not reinserted. `start_priced` checks the class before a new attempt and returns `COST_UNKNOWN`: “This saved work has no verified selected price class. Review a fresh quote (recommended), choose a free model, or cancel; no provider call was started.” A matching explicit `quota.paid` approval is an exception. An attempt already recorded for the same work/attempt bypasses this particular new-start check; a later new attempt is checked.

**User/on disk:** existing completed results and ledger remain. Old unstarted work cannot transparently continue; the store rejects dispatch and asks for review. The check rolls its savepoint back, avoiding a new attempt/charge. This is deliberately conservative, not silent paid execution. The docs upgrade note does not mention this branch's new interruption, and the branch's “no second upgrade note is required” is too strong for a behavioral saved-data boundary.

**Should happen:** do not guess historical authorization from today's catalog. Preserve the refusal and document/review a fresh-quote recovery path for pre-upgrade queued work. A SQL version bump is not mechanically required for optional JSON fields plus fail-closed reads, but a behavioral compatibility test and upgrade note are required. Older schema-27 candidate builds can still open this data and ignore the new JSON safeguards; schema 27 alone cannot advertise that older dispatch is unsafe.

**Smallest test:** persist an actual old-format queued row and plan, close/reopen under the fix build, assert no new attempt/reservation mutation and the exact recovery message, then obtain a fresh approval and finish the retained work. Include a genuinely free old row and an already-started attempt. Existing branch tests cover newly inserted free work becoming paid, delayed plan allocation, and replacement, but the reviewed store regression file does not exercise an old row with the two fields absent ([spend_admission.rs:70](https://github.com/shoemoney/squad/blob/50869891e5f9b747e1652be83c7684098cf7df9e/crates/squad-store/tests/spend_admission.rs#L70)). End-to-end recovery of this old-row case is not execution-verified here.

### 4. Published old binaries refuse newer schemas safely, but the beta's error is not actionable — certain

**Source at the old tag:** [beta schema.rs:28](https://github.com/shoemoney/squad/blob/v0.9.0-beta.1/crates/squad-store/src/schema.rs#L28), [beta error.rs:93](https://github.com/shoemoney/squad/blob/v0.9.0-beta.1/crates/squad-store/src/error.rs#L93); stable [v0.8.0 schema.rs:28](https://github.com/shoemoney/squad/blob/v0.8.0/crates/squad-store/src/schema.rs#L28) has the same guard.

**Sequence:** candidate commits schema 27; user resumes that session with beta or stable without restoring. The old writer configures SQLite, starts an immediate transaction, reads 27, returns `InvalidQuery`, and drops/rolls back the transaction before migration statements or normal runtime recovery. The beta displays the generic storage remedy: “the database could not complete the operation. Keep your draft, check the data directory and reopen the session to retry.” A store path is attached. Repeated retry cannot resolve the version mismatch. It does not panic or silently rewrite the schema to 26. Selection may update recency metadata before writer refusal; “no schema damage” does not mean absolutely no file writes.

Every numbered published tag has a `version > CURRENT_VERSION` guard. The earliest tags show just “Storage operation failed” ([v0.1.0 error.rs:14](https://github.com/shoemoney/squad/blob/v0.1.0/crates/squad-store/src/error.rs#L14)). Builds predating session discovery, pointed at the original root after layout conversion, instead create a fresh empty root room because the original `squad.db` was retired; they do not discover `sessions/`.

**Should happen:** clearly identify newer schema and tell the user to use the newer binary or restore the complete pre-upgrade copy. Published executables cannot be retroactively fixed; document their actual generic failure. The candidate itself now supplies a clear newer-schema remedy ([error.rs:68](crates/squad-store/src/error.rs:68)), which helps future downgrades, not existing beta binaries.

**Smallest test:** open a schema-27 fixture through the actual beta writer, capture failure, and compare all application tables and user_version before/after. Separately assert the candidate's future-schema error contains the upgrade remedy.

## Exact first-start sequences

### Existing beta session directory

1. Load settings/environment and resolve the effective data root. `squad -r` selects newest; `squad -r <id>` selects that session. Bare `squad` starts a **new** session, so it does not automatically open/upgrade every saved beta session. `send` and MCP reuse newest unless given an explicit resume ([main.rs:589](crates/squad-cli/src/main.rs:589)).
2. Selection checks writability and acquires `<root>/sessions.lock`, retrying contention for up to five seconds. It opens/checks the rebuildable `sessions.db`, handles any pending legacy migration, validates the selected folder/store identity, and checks the schema is readable. Interactive selection updates `session_meta.opened` and index recency; this is outside the later room-schema transaction ([sessions.rs:403](crates/squad-cli/src/sessions.rs:403), [sessions.rs:589](crates/squad-cli/src/sessions.rs:589)).
3. A writing launch records the highest app version in root `writer-version.json` under a separate lock, then restores the selected saved roster while credentials/limits come from this launch ([main.rs:629](crates/squad-cli/src/main.rs:629)). This marker is not the SQLite version, is not a backup, and does not normally warn on an upgrade.
4. Actual room opening takes `sessions/<UUID>/main.lock` before its writer/recovery, then opens the DB privately: database and existing `-wal`, `-shm`, `-journal` get Unix mode **0600**. Connections set a five-second busy timeout, WAL, synchronous FULL, and foreign keys ON ([room.rs:382](crates/squad-core/src/room.rs:382), [open.rs:14](crates/squad-store/src/open.rs:14)). MCP opens its room lazily on a tool operation; mere MCP discovery is not necessarily an upgrade ([backend.rs:160](crates/squad-cli/src/mcp/backend.rs:160)).
5. `schema::migrate` configures the connection, turns FKs off outside the transaction, begins **one IMMEDIATE transaction**, reads `PRAGMA user_version`, rejects unknown future/development schemas, captures dependent work objects/views, drops captured views, runs missing steps, restores dependents, and checks foreign keys. For 26, historical rebuilds are skipped. It creates `session_lifecycle`, inserts `(singleton=1, name=NULL, deleted=0)`, sets user_version 27, commits, then re-enables FKs ([schema.rs:15](crates/squad-store/src/schema.rs:15)).
6. Writer initialization and model resolution/startup recovery follow. The schema transaction does not include model resolution, index updates, saved roster files, or all startup writes. There is no automatic backup or schema-27 success notice.

**Crash/full disk:** all schema steps and the final user_version update are in that one SQLite transaction; none of the included SQL files contains a COMMIT that splits it. A failed statement/commit drops the transaction and rolls it back. Under SQLite's ordinary functioning-filesystem durability contract, next start recovers the WAL and sees either the old complete schema (retry migration) or the new complete schema (skip missing steps). There is no code-supported half-26/half-27 state that neither version can open. A committed 27 is intentionally unreadable by beta, even if the candidate crashed immediately after commit. Disk-full writer errors say to free space and retry ([error.rs:76](crates/squad-store/src/error.rs:76)). No power-cut, ENOSPC or faulty-hardware experiment was run.

### Older root `squad.db` layout (normal for v0.1.x/v0.2.x)

Read in full: [sessions.rs:690](crates/squad-cli/src/sessions.rs:690) through `validate_copy` ending at 847.

1. While holding `sessions.lock`, also acquire root `main.lock`. Before archiving source, write/sync a private marker `session-migration` containing one newly allocated UUID, via `session-migration.tmp` + rename + root-directory sync. The session index/lock and marker already change the root before any archive exists.
2. If source exists and archive does not, open source, wait up to five seconds, `wal_checkpoint(TRUNCATE)`, reject a busy checkpoint, close and sync source. **Rename**, not copy, `squad.db` to the exact fixed name `<root>/squad.db.pre-sessions`, and rename remaining `-wal`/`-shm` sidecars with that prefix. Sync root. This checkpoints/modifies the original SQLite file before retirement, but does not upgrade its schema.
3. The archive retains the source inode's **existing mode**; this path never chmods it to 0600. Normally old Squad created it 0600, but that is not a newly enforced backup guarantee. There is no timestamp or version suffix. Session parent/child directories are created 0700; copied target and marker are set 0600 ([sessions.rs:223](crates/squad-cli/src/sessions.rs:223), [sessions.rs:964](crates/squad-cli/src/sessions.rs:964)).
4. Create `sessions/<same-UUID>/`, discard any unfinished destination DB/sidecars for that marker, open archive **without CREATE**, `VACUUM INTO sessions/<UUID>/squad.db`, integrity-check it, chmod target, add `session_meta`. Sync target → child directory → sessions directory → root, then atomically mark `<UUID>\ndone`. Rebuild/publish index afterward. Actual room writer subsequently applies all missing schema steps in one transaction.
5. Successful human output says “Your previous room is now session <id> — resume it with: squad -r <id>” and warns an older binary would start a fresh empty room. **It does not announce the backup name/mode**. Notices print after selection, and are suppressed with quiet/JSON ([sessions.rs:805](crates/squad-cli/src/sessions.rs:805), [main.rs:644](crates/squad-cli/src/main.rs:644)).

This filesystem conversion is **not one transaction**, but is restartable. Before retirement, source is available. After retirement, the complete checkpointed archive remains. A pending marker retries the same destination and recopies it; it does not allocate duplicates or fabricate an empty missing archive. After `done` but before index publication, discovery rebuilds the index from folders. Empty abandoned original sidecars are removed; a nonempty original WAL is preserved and startup refuses with “legacy squad.db-wal contains data; restore its database before retrying migration.” An ENOSPC copy/metadata/sync failure can leave an incomplete unpublished destination, but the next start removes/retries it from the retained archive. If actual schema migration later fails, its transaction rolls back in the working copy; the archive remains old-format.

Existing source tests cover committed-WAL preservation ([sessions tests:211](crates/squad-cli/tests/sessions.rs:211)), rename interruption, missing source, copy validation and sync/publication ordering ([sessions.rs:1898](crates/squad-cli/src/sessions.rs:1898)). They were not run. A smallest additional failure test would interrupt each filesystem boundary and fill the copy destination, then retry and compare event/ledger rows and the original UUID. Also set the source mode to 0644 to make the archive-mode behavior explicit.

## Every published starting version and test coverage

Schema numbers come from **each tag's own** `crates/squad-store/src/schema.rs:5`, not package versions or `room_meta.schema_version`. All historical SQL files present at each numbered release were compared byte-for-byte with this checkout: **none changed**. `room_meta.schema_version` is a separate historical field; the migration dispatcher uses `PRAGMA user_version`.

| Published tag(s), each explicitly enumerated | Stored schema | Missing steps to 27 | Existing source coverage |
| --- | ---: | --- | --- |
| v0.1.0, v0.1.1, v0.1.2, v0.1.3 | 8 | 9–27 | Populated upgrade loop includes 8 |
| v0.2.0, v0.2.1, v0.2.2, v0.3.0, v0.4.0, v0.5.0, v0.6.0 | 20 | 21–27 | Explicit populated v0.6/schema-20 upgrade |
| v0.7.0 | 23 | 24–27 | Populated v23 work/index/trigger/FK preservation |
| v0.8.0 | 26 | 27 | Synthetic v26 lifecycle migration |
| v0.9.0-beta.1 | 26 | 27 | Same schema coverage as stable |

Evidence: [mode_migrations.rs:4](crates/squad-store/tests/mode_migrations.rs:4) loops 1–8; [mode_migrations.rs:199](crates/squad-store/tests/mode_migrations.rs:199) builds schema 20; [followup_migration.rs:3](crates/squad-store/tests/followup_migration.rs:3) starts at 23; [session_lifecycle.rs:199](crates/squad-cli/tests/session_lifecycle.rs:199) removes lifecycle and stamps 26 before rename/delete. These are reconstructed fixtures, not a test matrix executing all historical release binaries with realistic complete sessions. Thus coverage is **not only latest beta**, but also not proof of every historical application-level payload or recovery state. Two development schema-24 layouts are additionally covered ([guided_nancy_migration.rs:32](crates/squad-store/tests/guided_nancy_migration.rs:32)); incompatible development 21 lacking `room_questions` is explicitly refused with a keep-backup/start-fresh remedy. No numbered published tag writes that incompatible 21.

A much older released user normally sees automatic root-layout conversion, the resume notice, then the missing SQL steps. There is no “too old; upgrade through intermediate releases” rule. A bare launch creates a new room after retaining/converting the old one; use the printed `squad -r <id>` to return to it. The smallest stronger coverage is one frozen populated fixture per distinct released schema (8/20/23/26), including active/failed work and ledger, plus old JSON payloads through full replay. No need to test identical patch tags independently at the SQL level.

### Migration inventory actually read, line by line

All files are under [crates/squad-store/migrations](crates/squad-store/migrations). All 2,858 SQL lines were read, plus the entire [schema.rs](crates/squad-store/src/schema.rs) dispatcher/helper. There is deliberately no `0024_*.sql`.

| Step | Operation |
| --- | --- |
| 1 | Initial strict carrier/history/work/contest/accounting/model schema and indexes |
| 2 | Copy/rebuild events/work to admit tournament kinds; tournament labels/rounds/results and slot indexes |
| 3 | Copy/rebuild events/work for Census; pass/finder/run/input tables; restore tournament slots |
| 4 | Copy/rebuild events/work for Crosscheck; cell/audit tables; historical room_meta update |
| 5 | Copy/rebuild events/work for Survey; source/claim/vote tables and identity/member triggers |
| 6 | Copy/rebuild events/work for Grill; plan/turn tables and contest-kind triggers |
| 7 | Copy/rebuild events/work for Probe; role table and kind trigger |
| 8 | Add alias_cache |
| 9 | Copy/rebuild contests/events/work/vars for new modes and human review; artifact/human-step/repair tables |
| 10 | Add forge_inputs |
| 11 | Add forecast_runs, forecast_records, forecast_work_inputs |
| 12 | Add decide_records |
| 13 | Add negotiate_inputs and negotiate_journal |
| 14 | Add blow_it_up_runs and ballots |
| 15 | Add readback_runs |
| 16 | Add debugging_runs |
| 17 | Add trace_runs |
| 18 | Add rank_runs |
| 19 | Copy/rebuild contest/event/work/var registries for Tune; tune_runs/executions |
| 20 | Copy/rebuild registries for PRD; records table; hold-ordinary-reply trigger |
| 21 | Add room_questions; intermediate user_version=21 remains inside outer transaction |
| 22 | Replace tournament work uniqueness with reply slot + case-scoped jury slot |
| 23 | Add insert/update judge-round triggers and question-reply index |
| 24 | Rust helper rebuilds `work` from its own saved CREATE SQL, extends follow-up contexts, restores indexes/triggers; detects already-extended context |
| 25 | Detect Nancy-layout v24; either extend its follow-up contexts or rebuild registries/add Nancy tables and reconstruct work dependents |
| 26 | Replace judge slot indexes/triggers to exclude `replacedBy`; enforce failed-only replacement history |
| 27 | Add lifecycle singleton with nullable name and deleted default 0 |

Dispatcher captures work indexes/triggers and views before rebuilds, replays missing objects afterward, leaves migration-owned replacements authoritative, and aborts on FK violations before lifecycle/commit. Standard released carrier rows are copied with `INSERT … SELECT *`, not discarded. This is why immutable historical SQL comparison matters.

## Documented rollback, followed against code

Reviewed the docs branch, not the stale README in the detached code checkout:

- [README.md:45 at docs snapshot](https://github.com/shoemoney/squad/blob/def2d3239071031b6057ee14d1f44744acf4ca48/README.md#L45) links to the beta upgrade heading.
- [release draft:95–100](https://github.com/shoemoney/squad/blob/def2d3239071031b6057ee14d1f44744acf4ca48/docs/release/notes-v1.0.0.md#L95) says to stop all Squad processes, copy the complete actual data root to a separately chosen folder such as `~/squad-beta-backup`, and restore that complete copy before reopening the beta.
- [data-compatibility.md:27](https://github.com/shoemoney/squad/blob/def2d3239071031b6057ee14d1f44744acf4ca48/docs/data-compatibility.md#L27) describes actual session/archive/index paths and acknowledges published binaries do not inspect writer-version metadata.

**Works as written, by static code trace.** Linux default `~/.local/share/squad` and macOS `~/Library/Application Support/squad` match [config.rs:375](crates/squad-protocol/src/config.rs:375). `--data-dir` beats `SQUAD_DATA_DIR`; a configured relative data path resolves relative to the selected env file; Linux absolute XDG_DATA_HOME affects the default. The instructions explicitly tell users to use their actual override path. The user-chosen backup name is not a code-generated name. `squad.db.pre-sessions` and `sessions/<UUID>/squad.db` match the code exactly, and the text correctly says the former is not a complete rollback copy. There are **no literal cp/mv shell commands** in those four upgrade steps to compare or execute.

Restoring must mean replacing the candidate data root with the saved complete tree, not merely copying `sessions.db`, overlaying selected old DB pages, lowering user_version, or renaming the legacy archive. Close MCP as well as TUI. Retain newer results separately first, as the note says. Restored root/index/session UUID metadata, DBs and sidecars then describe the pre-upgrade schema-26 state the beta understands. Settings/themes can live outside the data root; the upgrade does not automatically change their format, so no settings-format rollback is needed. If the user edits those separately, a data-root restore naturally does not undo those edits.

## Outside the main database

| Surface | What changes / old-form behavior | Evidence and smallest relevant check |
| --- | --- | --- |
| Env settings/key names | No released setting-key rename/removal found. Existing `OPENROUTER_API_KEY`, model/persona/reasoning, budget and presentation keys still load. Earlier literal round keys moved to an inventory-generated `SQUAD_<name>` lookup, not to new names. Unknown unrelated keys are retained in the input map but not validated/used; this is not a new removal. The material cap-precedence exception is finding 2. | [config.rs:493](crates/squad-protocol/src/config.rs:493), [config.rs:682](crates/squad-protocol/src/config.rs:682), [parser/types.rs:517](crates/squad-protocol/src/parser/types.rs:517). Load an old env fixture and assert all effective values, especially zero spending cap. |
| Settings location/key storage | Still literal `.env`: explicit `--env-file`, otherwise project `.env` then platform user `squad/.env`; process environment overrides exact names. Linux user config normally `~/.config/squad/.env`, macOS Application Support. Key is not moved to a keychain or DB. Setup credential save replaces just the key in a private 0600 sibling/rename; session-only key is not persisted. | [config.rs:991](crates/squad-protocol/src/config.rs:991), [wizard/credential.rs:18](crates/squad-cli/src/wizard/credential.rs:18). Existing preservation test at line 85; load/save/load old settings. |
| Default models | Without explicit member settings, Claude/Fable/OpenAI/Grok defaults change from aliases to pinned IDs. Without explicit judge config, free Ernie replaces default Fable. Explicit aliases are still parsed, not silently rewritten; resume restores saved roster/startup bindings. The corrected upgrade note discloses defaults. MCP already rejects aliases requiring unbounded generation probes with an explicit pin-ID remedy; this refusal is also present in the beta. | [config.rs:417](crates/squad-protocol/src/config.rs:417), [config.rs:866](crates/squad-protocol/src/config.rs:866), [sessions.rs:124](crates/squad-cli/src/sessions.rs:124), [mcp/backend.rs:178](crates/squad-cli/src/mcp/backend.rs:178). Compare implicit/explicit config and saved-roster resume without providers. |
| Saved Markdown/results | Existing exports are ordinary Markdown; no startup conversion/rewriting. New renders improve links/fences, findings and cost presentation. TUI numbered saves use create-new and do not overwrite existing files. Explicit CLI `export -o` intentionally overwrites its chosen destination; not an upgrade migration. | [save.rs:423](crates/squad-tui/src/save.rs:423), [export.rs:39](crates/squad-cli/src/export.rs:39). Retain an old result file across startup and compare bytes. |
| Plan-chain JSON and stored Forecast reports | `plan-chains.json` stays manifest version 1; new `failure_progress` defaults when absent, old fields retain their names. Bad manifest is surfaced with preserve/inspect/fresh-chain recovery, not silently accepted. Forecast report adds defaulted as-of/constraint fields, so old JSON remains accepted by new code. Old report types deny unknown fields, so arbitrary new JSON should not be promised readable by old code; restore the whole tree for downgrade. | [plan_chain.rs:318](crates/squad-tui/src/plan_chain.rs:318), [plan_chain.rs:341](crates/squad-tui/src/plan_chain.rs:341), [forecast.rs:193](crates/squad-protocol/src/forecast.rs:193). Deserialize exact beta manifest/report fixtures and resume retained intent. |
| Themes/menu preferences | No beta theme-format/key/location migration. TOML semantic roles, inheritance and member array still parse; unknown roles fail visibly. Built-in selection colors/contrast mapping change. Root `menu-preferences.json` retains guided/expertOfferAnswered/completedContests. Invalid menu JSON reports a notice; missing optional preference fields use defaults. | [theme/data.rs:185](crates/squad-tui/src/theme/data.rs:185), [theme/data.rs:231](crates/squad-tui/src/theme/data.rs:231), [guided.rs:84](crates/squad-tui/src/guided.rs:84). Parse a beta custom theme/preferences fixture. |
| MCP config in other tools | Existing executable + `args:["mcp"]`, explicit data/resume/env flags, `/mcp` HTTP endpoint, token-file/OAuth arguments retain their meaning. Squad does not rewrite client config files. HTTP generated token stays `mcp-http.token` in selected session, 0600; now prints the file path rather than the secret. Existing private tokens are reused. Invalid tokens get explicit refusal, not silent replacement. Session targeting matters: unqualified MCP still selects newest; use `-r <id>` for a fixed room. | [args.rs:335](crates/squad-cli/src/args.rs:335), [http.rs:365](crates/squad-cli/src/mcp/http.rs:365), [http.rs:419](crates/squad-cli/src/mcp/http.rs:419), [main.rs:589](crates/squad-cli/src/main.rs:589). Parse a beta MCP launch config and verify discovery/token path offline. |
| CLI/mode names and flags | No removed beta command/flag found. `sessions` still lists with no subcommand; list/rename/delete are additions. `export -o` remains; `--output` is added. `--skip-ping`/`--force-ping` aliases remain, now visible. MCP `--mcp-http` alias/shortcut remains. `$debug`, `$bass_ackwards_prd`, `$blow_it_up`, `$negative_nancy` remain machine verbs despite friendlier labels; `$why_it_fails` remains an alias. New completions/man are additive. Earlier single-room versions change default bare-launch behavior through sessions, with the printed legacy resume notice. | [args.rs:303](crates/squad-cli/src/args.rs:303), [args.rs:444](crates/squad-cli/src/args.rs:444), [parser/types.rs:645](crates/squad-protocol/src/parser/types.rs:645). Parse recorded old command lines; no provider needed. |

## TUI and MCP starting together on old data

**No material schema race found.** Both CLI entry paths go through selection's root `sessions.lock`. One converts a legacy root DB; the other waits up to five seconds or gets “session index is busy; retry shortly.” Fixed UUID/marker and archive operations are under that lock and root `main.lock`. If an old root-room process already holds main.lock, layout migration refuses instead of retiring its live DB.

After selection, each actual writer's migration takes an SQLite IMMEDIATE write lock **before reading user_version**. The second connection sees the committed new version or waits/fails busy; it cannot independently decide to repeat an already committed migration using a stale version. Room `main.lock` permits only one running runtime for the same session, and the loser gets “Room main is already open in another squad process (pid …).” MCP discovery can succeed before a tool attempts that lock. Metadata/recency selection may precede the runtime lock, so a losing startup can still update recency; that does not duplicate migration or run two schedulers.

Bare TUI launches create a fresh session; MCP chooses newest at **its selection time**. Depending on ordering, it can choose the newly allocated TUI session and later fail its room lock, or choose the previous session and run independently. Two different sessions are not a lock violation. Pin the UUID when testing same-room behavior. This default-selection behavior predates 1.0.

Evidence: [sessions.rs:417](crates/squad-cli/src/sessions.rs:417), [schema.rs:23](crates/squad-store/src/schema.rs:23), [room_lock.rs:39](crates/squad-store/src/room_lock.rs:39), [room.rs:383](crates/squad-core/src/room.rs:383). The existing [concurrent selection test:359](crates/squad-cli/tests/sessions.rs:359) covers index serialization on fresh data, not two real processes upgrading a populated legacy DB. Smallest additional test: barrier-start TUI-resume and MCP-tool-open processes against one old fixture, assert one migrated UUID/archive and one successful same-room runtime, then stop/reopen and compare complete ledger/event rows. No such experiment was run here.

## Decision

The corrected docs provide a viable whole-directory way back and accurately reject the automatic-full-backup assumption. The schema migration chain is atomic and covers every distinct published starting schema in test source. Before release, integrate/verify the lower-cap fix, disclose the spend branch's old-queued-work interruption, and make the first schema-27 write visible to users. No repository changes were made in this review.

verified
