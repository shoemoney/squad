# Mode B offline evidence

`index.json` identifies all 72 final-binary journeys, source commit and binary SHA-256, defaults, injected requests, saved artifacts, and supplemental clean quit/resume proofs.

For each journey:

- `<journey>.txt.gz`: every distinct observed terminal pane, in order, with its original frame name and structural state. Captures occur after each dispatched key and every 120 ms while waiting. These are text captures, not screenshots or a claim about every animation paint.
- `<journey>.json.gz`: input/state journal, loopback request statuses, and exact saved Markdown/export documents. No authorization or provider request bodies are recorded.
- `<journey>.resume.txt.gz` and `.resume.json.gz`: reopen the original disposable data, quit using idle Ctrl+C, assert tmux reports process exit status 0, then reopen again. Every proof records zero streaming work requests after resume.

`H*.txt` are uncompressed handoff captures. `*-saved-result.md` are representative healthy documents. `screen-audit.json` inventories JSON, UUID and fence occurrences across the main captures; it does not equate an execution pass with a clean UI.

Read text with `gzip -dc JOURNEY.txt.gz`. Read exact saved documents with `gzip -dc JOURNEY.json.gz | python3 -m json.tool`.

All content is synthetic. Every application/provider ran in a private loopback-only network namespace, with clean HOME/config/data and `--env-file /dev/null`. The frozen reviewed executables are retained on mediabox under `/tmp/modes-b-reviewed/`; Cargo output is removed after validation.
