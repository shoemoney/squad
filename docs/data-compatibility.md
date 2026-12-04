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

## Tournament recovery actions

The tagged 0.9.0-beta.1 build supports schema 26 and refuses stores written by this schema-27 trunk (and later schema-28 builds). Unreleased schema-27 builds can open recovery sessions but omit mapped round feedback; persisted recovery choices use saved-followup references that older cores reject before allocating work, rather than ordinary prompts. Use the updated build to resume these sessions.
