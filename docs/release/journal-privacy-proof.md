# Supplied-binary journal privacy proof

Run the complete screen matrix against the extracted shipping executable. The
script derives required screen IDs from the journal producers, not from its list
of journeys. An unmapped or unreached screen fails. `--only` is diagnostic and
always exits nonzero; it cannot establish complete coverage.

Requirements: Python with pyte/Pillow, tmux, and the offline provider helper plus
its receipt prepared from the candidate source commit. Obtain the machine's
normal shared Cargo turn before preparing helpers; use its build guard, nice 15
and a private CARGO_TARGET_DIR. The test itself invokes no Cargo command.

```sh
nice -n 15 python3 scripts/release/journal_screen_privacy.py /path/to/extracted/squad \
  --provider "$CARGO_TARGET_DIR/debug/examples/mock_openrouter" \
  --tools-manifest "$CARGO_TARGET_DIR/debug/squad-e2e-tools.json" \
  --output /var/tmp/squad-journal-screen-proof-new
```

The executable's strict embedded commit must equal the helper receipt commit,
and the supplied provider's SHA-256 must match that receipt. Both are recorded
in results.json. Every run uses fresh private homes and owned pseudo-terminals,
only fixture credentials and loopback provider responses. It does not load a
personal credential file or send a real provider request.

On each observed screen the test delivers one bracketed paste containing five
distinctive sentinels: question, session name, search, absolute path and fake key.
Read-only menus may ignore the paste or leave their screen; the before/after
structural states record that outcome. F1 provides a real UI event after the
paste, rather than assuming a read-only menu must produce a changed-state log.
Transient scan/running/key-check screens are held by a loopback response barrier.
The existing journal-privacy controller check additionally exercises the actual
session rename, search, export-path and help-filter editors.

Each screen scans both state and frame journals for every six-character window
of every sentinel, then closes its owned processes, waits for shutdown records to
settle, scans again and records final file hashes. Missing journals and missing
observations fail. Unit tests plant every such fragment in each journal to prove
the scanner refuses it. The script never injects or fabricates a journal record.

An output directory must be new; retain its results.json and logs as evidence.
This screen matrix supplements the full publication-candidate controller; a
passing matrix alone does not establish release acceptance.

Run the companion overlay matrix with the same binary, provider and helper
receipt. Give it a separate output directory.

```sh
nice -n 15 python3 scripts/release/journal_overlay_privacy.py /path/to/extracted/squad \
  --provider "$CARGO_TARGET_DIR/debug/examples/mock_openrouter" \
  --tools-manifest "$CARGO_TARGET_DIR/debug/squad-e2e-tools.json" \
  --output /var/tmp/squad-journal-overlay-proof-new
```

It covers export, actions, completion, human input, participant selection,
readiness, recovery, patch progress, acknowledgement and save failure.
