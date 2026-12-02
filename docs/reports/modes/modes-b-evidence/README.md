# Mode B offline evidence

`index.json` identifies all 72 canonical journeys, source commit and binary SHA-256, defaults, injected requests, saved artifacts, and supplemental clean quit/resume proofs.

For each journey:

- `<journey>.txt.gz`: every distinct observed terminal pane, in order, with its original frame name and structural state. Captures occur after each dispatched key and every 120 ms while waiting. These are text captures, not screenshots or a claim about every animation paint.
- `<journey>.json.gz`: input/state journal, loopback request statuses, and exact saved Markdown/export documents. No authorization or provider request bodies are recorded.
- `<journey>.resume.txt.gz` and `.resume.json.gz`: reopen the original disposable data, quit using idle Ctrl+C, assert tmux reports process exit status 0, then reopen again. Every proof checks the expected result headline and records zero streaming work requests after resume.

`H*.txt` are uncompressed handoff captures. `*-saved-result.md` are representative healthy documents. `screen-audit.json` inventories JSON, UUID and fence occurrences across the main captures; it does not equate an execution pass with a clean UI.

Read text with `gzip -dc JOURNEY.txt.gz`. Read exact saved documents with `gzip -dc JOURNEY.json.gz | python3 -m json.tool`.

All content is synthetic. Every application/provider ran in a private loopback-only network namespace, with clean HOME/config/data and `--env-file /dev/null`. The frozen reviewed executables are retained on mediabox under `/tmp/modes-b-final-reviewed/`, `/tmp/modes-b-rank-reviewed/`, and `/tmp/modes-b-survey-reviewed/` (exact per-case sources/hashes are in the index); Cargo output is removed after validation.

A blank frame marked `pane_dead=true` records a successful process exit, not an empty application screen. Runtime sources are selectively rechecked by mode after mode-local writer fixes; the index distinguishes every source pin.

`validation-*.log.gz` preserve gate attempts and isolated rechecks. `validation-gate.log.gz` is the initial complete failure; `validation-gate-final.log.gz` is an explicitly interrupted, superseded attempt, not a completed gate. The report identifies the authoritative final gate and all unresolved findings.

`validation-final-gate.log.gz` and `validation-final-gate.json` are the authoritative final receipt: format/Clippy pass, 3,051 tests pass, one shared palette snapshot failure. `validation-gate-census-search.log.gz` preserves the complete pre-fix run. The Census search/export rechecks pass without changing the shared test. The dedicated Cargo target was removed and its absence checked after all builds/tests finished.
