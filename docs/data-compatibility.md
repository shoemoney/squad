# Data compatibility across Squad versions

The published **0.8.0 and 0.9.0-beta.1 both use SQLite schema 26**. Opening an
0.8.0 session with the beta does not perform a forward-only schema upgrade.
The published 0.8.0 binary can still open and write that session; it does not
refuse merely because the beta touched it. Schema compatibility does not mean
older code understands every newer mode or event. Copy your data before trying
another version, or use `--data-dir /path/to/separate-folder` for separate data.

Updated builds record the highest application version opening a data directory
for writing in `writer-version.json`. An older updated build shows one advisory
line naming that version, explaining that newer sessions may not display fully,
and giving the separate-data-folder option. The notice does not block read
access. Listing/exporting data does not update the marker. Writes from an older
updated build preserve the highest version; a newer writer advances it. This
metadata is independent of schema migrations and is not a strict downgrade ban.

This cannot retrofit behavior into already-published 0.8.0 or 0.9.0-beta.1
executables: they neither write nor inspect this new marker. Unmarked legacy
directories have an unknown application writer version until an updated build
opens them for writing. A corrupt/unreadable marker produces an advisory on
read paths rather than preventing access to otherwise readable data.

The older schema-23-to-26 migration from 0.7.0 to 0.8.0 is a separate change.
Do not generalize that migration's incompatibility to the 0.8.0/beta pair.

## Candidate format 28

The candidate writes SQLite schema **28**. Schema 27 added session lifecycle
metadata; 28 adds `attempts.settled_cost_micros`, an integer amount used by daily,
plan-cap and fallback accounting. It distinguishes an accounted estimate from a
provider receipt: `reported_cost_micros` remains empty until a receipt arrives.
Existing reported costs and finalized estimates are backfilled without charging
anything again. Conversation rows, queued work, open holds and plan caps remain
unchanged.

A schema-27 writer must refuse schema-28 data using its normal newer-data guard.
This is necessary because older schema-27 builds can double-count a late receipt
when they do not recognize an already-accounted estimate. Optional JSON fields
alone cannot fence that different accounting meaning. Do not lower
`PRAGMA user_version` to bypass the guard.

Keep a full copy of your data before trying another version, or use a separate
`--data-dir`. Before the first incompatible SQL statement, the store publishes a private,
standalone sibling named `<database>.recovery-v27-before-v28-<nonce>.db` for a
version-27 session (the version numbers reflect the actual source and target).
It includes committed WAL data and is synced before migration proceeds. A compatible recovery copy restores the earlier
format, not changes made after that copy. Normal listing/exporting remains
separate from writing/upgrading a session.

Schema 28 also narrows the tournament-seat unique index to rows without a
`replacedBy` marker, so repeated same-seat replacements work while two live
replies remain forbidden. Old rows are retained; the recovery copy covers this
index change as well as the settled-cost column.

## Tournament recovery actions

The tagged 0.9.0-beta.1 build supports schema 26 and refuses stores written by this schema-27 trunk (and later schema-28 builds). Unreleased schema-27 builds can open recovery sessions but omit mapped round feedback; persisted recovery choices use saved-followup references that older cores reject before allocating work, rather than ordinary prompts. Use the updated build to resume these sessions.
