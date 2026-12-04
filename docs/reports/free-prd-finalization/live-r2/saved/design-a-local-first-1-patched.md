# Patched plan

# Local-First Task Tracker (v1) — Revised

## Scope
One person, one device, fully offline. No account, no server, no sync.

**In v1:** add, edit, mark complete/incomplete, search, export backup, restore backup.

**Out of v1:** reminders, recurring tasks, projects, attachments, multi-device sync, themes, dark mode, backup encryption.

## Data model
Same JSON document. Every task item must satisfy: `id` string, `title` non-empty string, `description` string, `status` ∈ {todo, done}, `dueAt` ISO-8601 or null, `tags` string array, `createdAt`/`updatedAt` ISO-8601.

## Storage (one consistent path)
One IndexedDB object store `tasks`, key `db` holds the document.

**Write protocol:**
1. Open one `readwrite` transaction.
2. Copy current live doc to `tasks.db.json.bak.<timestamp>`.
3. Write new doc to `tasks.db.json.tmp`.
4. Commit transaction.
5. Open a second `readwrite` transaction: `put` temp over live key `db`, delete temp key.
6. Commit.

**Crash recovery on startup:**
- If `.tmp` exists: if temp is newer and validates, promote it to live and delete temp; otherwise delete temp.
- If live doc is missing/truncated/invalid: archive it to `.corrupt.<timestamp>`, load newest `.bak.<timestamp>`.
- If no valid copy exists: start empty and show recovery notice.
- Keep last 7 backups plus a `tasks.db.json.good` snapshot that is only replaced after a document passes full validation.

**Read protocol:**
1. Read live document.
2. Run strict schema validation (version, tasks array, per-item fields/types/enums/timestamps).
3. Invalid or missing → load newest backup.
4. Nothing valid → start empty, show notice.

## Core operations
Same as before, plus: edit/import reject unknown or duplicate ids; all writes update `updatedAt` only.

## Export backup and restore
**Export:** download plaintext JSON with `version`. Include a warning: “Backup is plaintext; anyone with file access can read it.”

**Restore:**
1. Pick JSON file; parse and validate (no duplicate ids, strict schema, version 1).
2. Preview: list up to five imported titles/dates and a diff summary (added/changed/removed).
3. Confirmation: user must type the imported task count and click confirm.
4. On confirm: rotate current file to `.bak.<timestamp>`, atomically write imported doc, show “Undo restore” until next successful write.
5. On cancel/failure: current data untouched, specific error shown.

## Acceptance tests
Tests 1–10 from the current version, plus: restore with duplicate ids is rejected; restore preview shows titles not just counts; invalid status/tags fail to load; rendering task content with `<script>` does not execute; startup with corrupt live doc loads newest backup and notifies.

## Failure recovery
Same table, updated: write interruption detected via `.tmp`; corrupt live archived to `.corrupt`; backup retention increased to 7 generations plus known-good snapshot.

## Implementation plan (one week)
Days 1–2: strict schema/validation, transactional IndexedDB swap, 7-backup + good snapshot rotation.  
Days 3–4: UI shell, add/edit/complete, escape-all rendering.  
Day 5: search, empty state, recovery notice.  
Days 6–7: export/import with preview, count-typed confirmation, undo restore, automate acceptance tests 1–11.

## Finding dispositions


Note: lowercase internal ledger IDs (f1–f8) were ignored; only server IDs F1–F8 received dispositions.

## Risks addressed
- **Write interruption and non-atomic swap can lose recent data:** A crash or power loss after writing the temp key but before the backup copy and swap can leave the live document stale or lose recent edits because the multi-step protocol is not clearly transactional. Raised by nano, ultra. fixed: Replaced non-atomic swap with two-phase IndexedDB writes (backup + temp in one transaction, promote temp in a second) and startup temp promotion/delete logic.
- **Restore confirmation shows only counts and enables wrong-file overwrite:** The restore dialog shows only counts, so a user may confirm the wrong backup and overwrite current data before noticing the mistake. Raised by ultra. fixed: Restore preview shows imported titles/dates and diff summary; confirmation requires typing the task count; current file is rotated to backup first with an undo option.
- **Restore permits duplicate ids and corrupts task identity:** A backup with duplicate ids passes restore validation; later edit or complete operations select by id and may change multiple tasks. Raised by super. fixed: Restore validation rejects duplicate `id`s and requires unique ids on import; existing data is untouched on abort.
- **Read validation admits malformed tasks that crash search and edit:** Validation checks only version, tasks array, id, and title, so malformed tags or status values can pass and crash UI code that assumes arrays and enums. Raised by super. fixed: Read path enforces strict per-item schema (types, enums, timestamps); invalid items are archived to `.corrupt.<ts>` and excluded, with empty-state fallback.
- **Missing status enum validation admits invalid statuses:** A stored status outside todo or done passes validation and can break UI assumptions. Raised by ultra. fixed: `status` is strictly validated as `todo` or `done` on load, edit, and import; invalid stored values are quarantined, not silently normalized.
- **Unescaped UI rendering can lead to XSS:** If titles or descriptions are rendered without escaping, imported or edited content can execute script in the UI. Raised by nano. fixed: All user-controlled text is rendered via `textContent` or an HTML-escape helper; no `innerHTML` with task content.
- **Three-backup rotation can exhaust recovery points:** Keeping only three backups can exhaust all recovery points after repeated corruption or an unnoticed bad restore. Raised by nano, super, ultra. fixed: Backup retention increased to last 7 generations plus a validated `tasks.db.json.good` snapshot that is not rotated out unless a newer valid document exists.

## Risks still open
- **Exported backups are unencrypted and expose task data:** Exported backups are plaintext JSON, so anyone who obtains the file can read all tasks. Raised by super. accepted: Exports remain plaintext JSON to keep v1 small and dependency-free; users are warned at export time, and encryption is deferred to a later version.
