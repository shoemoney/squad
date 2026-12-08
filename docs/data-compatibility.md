# Data compatibility across Squad versions

The released **0.9.0-beta.1 uses SQLite schema 26**. It is the only released
version. Historical source formats, including schema 27, do not establish that
another application version was released. Schema compatibility alone does not
mean older code understands every newer mode or event. Copy your data before
trying another version, or use `--data-dir /path/to/separate-folder` for separate
data.

Updated builds record the highest application version opening a data directory
for writing in `writer-version.json`. An older updated build shows one advisory
line naming that version, explaining that newer sessions may not display fully,
and giving the separate-data-folder option. The notice does not block read
access. Listing/exporting data does not update the marker. Writes from an older
updated build preserve the highest version; a newer writer advances it. This
metadata is independent of schema migrations and is not a strict downgrade ban.

This cannot retrofit behavior into the released 0.9.0-beta.1 executable: it
neither writes nor inspects this new marker. Unmarked legacy directories have an
unknown application writer version until an updated build opens them for
writing. A corrupt/unreadable marker produces an advisory on read paths rather
than preventing access to otherwise readable data.

## Candidate format 28

Unshipped migration 0028 also creates the admission run, job-hold, approval and
provider-start tables. They contain financial identities, fingerprints and
amounts, never prompt or output text. Run ceilings survive quitting and resuming;
retained billing rows cannot authorize new work in a deleted session. They are
created atomically with the migration, after the same recovery copy.

The candidate writes SQLite schema **28**. Schema 27 added session lifecycle
metadata; 28 adds `attempts.settled_cost_micros`, an integer amount used by daily,
plan-cap and fallback accounting. It distinguishes an accounted estimate from a
provider receipt. Existing `reported_cost_micros` values take precedence during
migration, including historical zero values that older code could infer without
a provider receipt. Nonnegative reported integers retain their full supported
signed 64-bit range.

Eligible finalized estimates are rounded to microdollars without charging them
again. The estimate backfill accepts only scaled values from zero through
`2^50 - 1` microdollars; out-of-range or non-finite estimates leave the new
settlement field NULL. This bound limits floating-point conversion risk; it
cannot recover integer precision already lost when older code stored a charge
as a floating-point dollar estimate. Migration does not reconstruct an exact
historical charge from that lost information. Such finalized legacy estimates consume cap totals conservatively at the saturating integer maximum; an incoming receipt cannot automatically replace an irrecoverable integer baseline. The existing daily charge remains intact while explicit ledger/recovery-copy reconciliation is required. Unresolved estimates remain NULL.
Conversation rows, queued work, open holds, daily totals and plan caps remain
unchanged by this migration.

Schema-27 writers (including 0.9.0-beta.1) refuse schema-28 data at their store schema
guards. This protects conversation and ledger writes, but is not a promise that
opening an incompatible session changes no files: permissions, SQLite auxiliary
files, locks, session-open metadata or the sessions index may change before that
guard. Older schema-27 accounting can double-count a late receipt when it does
not recognize an already-accounted estimate. Optional JSON fields alone cannot
fence that different accounting meaning. Do not lower `PRAGMA user_version` to
bypass the guard. The released beta may display a generic storage error rather
than explaining that the format is newer; retrying it does not make schema 28
compatible.

Before the first incompatible SQL statement, the store publishes one private,
standalone recovery image beside the session database for that upgrade attempt.
A direct 26 → 28 upgrade creates
`<database>.recovery-v26-before-v28-<nonce>.db` before either pending migration;
a 27 → 28 upgrade creates `<database>.recovery-v27-before-v28-<nonce>.db`.
The image includes committed WAL data and is verified and synced before migration
proceeds. Reopening an already-current session creates no new image; retrying a
failed upgrade can retain another image. If recovery-copy creation fails, the
upgrade stops without changing conversation or ledger rows. The automatic image
covers this session's SQLite database, not external saved files, configuration,
other sessions or the sessions index. Keep a full data-directory copy too.
Normal listing/exporting does not perform the session schema upgrade.

Schema 28 also narrows the tournament-seat unique index to rows without a
`replacedBy` key, so repeated same-seat replacements work while two live replies
remain forbidden. **Any present `replacedBy` key counts as replaced, including
`{"replacedBy":null}`.** SQL NULL or malformed scheduling metadata is
conservatively live, as is valid JSON with the key absent. Old rows are retained;
the recovery image covers this index change as well as the settled-cost column.

## Session deletion and retained data

Ordinary session deletion removes the active conversation and work rows and
retires the session from the session index. It keeps billing totals, attempt
identities, provider receipts, model and usage billing details, selected price
class/model evidence, reservations and unresolved holds for later billing
corrections. On successful cleanup, that ledger is archived at
`<data-dir>/deleted-sessions/<session-id>/ledger.db`; a deletion tombstone
prevents the retired session from reopening. If cleanup is interrupted after the
deletion commits, the retained ledger can still be at the original session path.

Ordinary deletion keeps the session directory's saved files and recovery images.
Those images can contain the full earlier conversation, so deleting the active
conversation does not remove every saved copy of its text. `--with-files`
removes the entire session directory, including those saved files and recovery
images, **while retaining the archived billing ledger**. Exports or copies saved
elsewhere are never removed by either option. Row deletion is not a secure-erasure
guarantee.

## Recovery-copy lifetime and returning to an older build

Ordinary deletion reports the retained recovery-image count, directory and an interactive removal command. Recovery images have no automatic pruning. Keep them while rollback or billing
reconciliation may be needed. A source-format-26 image from a 26 → 28 upgrade is
beta-compatible; a source-format-27 image from a 27 → 28 upgrade is not. It
requires a schema-27-compatible build. A compatible image restores its snapshot,
not subsequent work or spend.

Use the exact recovery path from the upgrade notice when available. Otherwise
locate the image beside this session's database using the source/target filename
pattern above; preserve every image and choose the snapshot of the upgrade you
intend to undo. Then:

1. Close every Squad process, including MCP servers.
2. Keep the full upgraded data directory unchanged for later results and billing reconciliation; copy it to a separate data directory for rollback.
3. In that separate copy, move this session's squad.db and any squad.db-wal, squad.db-shm and squad.db-journal files into a safety folder.
4. Copy the recovery file named above to that session's squad.db, preserving mode 0600 and keeping the original recovery file. Never lower user_version.
5. Reopen the separate data root with a compatible older build: squad --data-dir /absolute/path/to/rollback-data -r <session-id>. Version 26 copies support the beta; version 27 copies require a version-27-compatible build. Changes after the snapshot are absent from the restored session.

## Limit day and accounting precision

The daily allowance belongs to each session and uses the local calendar date at durable call admission; changing the clock or time zone can select a different day, while an already-used day keeps its existing ledger. Reservations round up and authoritative receipts round to the nearest microdollar once per call, so the stored total can differ from rounding the combined provider costs only once.

## Tournament recovery actions

The tagged 0.9.0-beta.1 build supports schema 26 and refuses current schema-28 stores. Unreleased schema-27 builds also refuse schema 28. Older unreleased cores that support the store version can open it but omit mapped recovery-round feedback; persisted recovery choices use saved-followup references that those cores reject before allocating work, rather than ordinary prompts. Use the updated build to resume these sessions.

- **Retry failed seats** keeps accepted saved answers in the first recovered round and buys new answers for failed seats. Later rounds can buy normal entrant and judge work. Choose this when missing answers are worth the displayed additional cost.
- **Continue with existing answers** uses saved answers throughout recovery, makes no entrant calls, and can buy judging work. It is unavailable without usable saved answers. Choose this when the saved answers are sufficient and you want to avoid buying replacement answers.
- **Stop (recommended: safest; no new calls)** retains saved answers and charges and starts no new calls. This is the preselected option in both recovery and cost confirmation. It preserves fresh Retry and Continue choices on reopen, so you can decide later without buying work now. Choose it when you want to avoid additional spending or review the failure first. Existing unresolved provider charges still need reconciliation.

Recovery choices display a bound on additional cost. If separate cost confirmation is required, **Confirm** approves that shown recovery, **Back** returns to the three recovery choices, and **Stop** remains the safest recommended way out. Moving the selection does not change the recommendation.

A request that started but has no committed local result is never resubmitted automatically. Its result stays unknown. Possible charges remain reserved and counted while unresolved; the billing rules may later record a disclosed conservative estimate rather than pretend the call was free. Waiting can resolve billing, not retrieve an answer that was never saved. Keep the saved results without another call, or Stop and explicitly review a fresh request and its price. A validated natural reset re-arms the saved quota hold once in a durable transaction; killing the process between its writes cannot partly release it. A missing or unusable reset stays a labelled fallback check, not an invented provider reset.

A tournament seat has one live reply row, not only one replacement over its lifetime. Replaced rows stay as history. Automatic replacements use the original accepted quote's remaining fallback allowance and each provider start is checked against that allowance and the current daily limit. Free-account retry episodes are bounded to three automatic replacements or 25 hours; a validated new allowance reset or an explicit reviewed action starts a new episode. A free pause never accepts a paid model without its labelled quote and approval.

Tournament answer admission uses structured provider refusal, cutoff/filter finish reasons or empty output. A normally finished nonempty reply is an answer regardless of wording; acknowledgements and deferrals do not buy a reminder or cause a forfeit. Admitted byte-limit and patch-schema repairs remain separate structured checks. It does not infer refusal from prose: a valid translation such as “Sorry.” and text such as “I can’t assist with this request.” are retained without a structured refusal signal. Prose refusal detection is deferred to a possible 1.1 design.

A contestant’s own declined, cut-off or filtered answer remains readable in that contestant’s Forfeit card, including its original response and reason. Validation-rejected judge output, score sheets and repair evidence stay private; they must not become a Forfeit, public usage diagnostic or exported result.

The private Account proof carrier retains at most 4,096 UTF-8 bytes across raw output and terminal error per attempt, plus original lengths, digests, structured status, identifiers and cost facts. The separate private `judge_repairs` and `mode_repairs` tables retain rejected text for the authorized repair prompt under that work’s output allowance; they do not share the Account carrier’s 4,096-byte prefix limit and their SQL tables have no independent byte constraint. Public snapshots, replay and exports do not read those repair tables. Accepted answers remain readable through normal result events. The Account carrier was introduced only on the unreleased repair branch (`63199e255`), not fetched trunk (`0dd4b95f5`); this repair adds no saved-data migration.
