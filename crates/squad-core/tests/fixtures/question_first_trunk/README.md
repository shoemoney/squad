# Pre-quote QuestionFirst fixtures

These SQL dumps were written by the release trunk build at `d3577a5e9`, using
`generator.rs.txt` as `crates/squad-core/tests/write_legacy_question_first.rs`.
The generator opens a three-member paid fake-provider room in OneShot mode,
submits QuestionFirst and shuts down with three queued works and no attempts.
`VACUUM INTO` captures the database; Python sqlite3 `iterdump()` plus the original
`PRAGMA user_version` makes it portable text. No row was hand-authored or altered.
No credentials are persisted. Tests install these exact dumps before opening the
new build. Both modes and all schema objects come from that actual trunk build.
