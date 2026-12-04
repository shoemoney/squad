# Saved-source boundaries: incomplete follow-up

Review: `d518cde12`, `fix-check-saved-documents.md`; starting head `e090b6961`.

This is a partial correction, not closure of that review. No disagreement is claimed with its open content findings.

The first batch removes the global JSON-substring veto in shared supporting evidence and PRD validation, keeps exporter-owned long fences/line quotes outside prose cleanup, and preserves source whitespace within those ranges. Failure cleanup now operates on generated prose ranges instead of quoted source. Tournament quotes its champion answer and retains attributed answers from other entrants and earlier rounds.

`debate_json_and_failure_do_not_remove_other_accepted_source` fails before the fix and passes after it: JSON, CRLFs, trailing spaces, consecutive blank lines, failure-shaped literal lines and a separate accepted sentinel survive together. `tournament_keeps_every_answer_and_quotes_hostile_champion` fails before the fix and passes after it: the hostile champion remains within a source fence, other accepted answers remain, and an independent fence-aware scan sees one generated Run details heading. Two old Tournament assertions encoded unquoted output; they now require the source fence and retain their content/stray-quote assertions.

Focused verification: 48 passed across `export`, `rank_saved_result`, `result_readability`, `save_result`, and `saved_source_boundaries`. Logs: `/tmp/source-boundary-red.log`, `/tmp/source-boundary-suite.log`. Formatting and core all-target Clippy with warnings denied also pass (`/tmp/source-boundary-lint.log`). This is not a full standard gate receipt.

## Open review work

- Row 1: Debate suppression regression covered; typed PRD hostile-review/validation regression still needed.
- Rows 2 and 11: Tournament source ownership and accepted-answer retention corrected; typed hostile round fixtures and complete source-event oracle still needed.
- Row 3: Grill selected-final-plan typed quoting/truncation remains open.
- Row 4: Forge winning-body quoting and ownership-specific candidate-reference replacement remain open.
- Rows 5 and 8: shared protected-source cleanup corrected; typed and quoted-field coverage through every mode remains open.
- Row 6: complete Rank warnings, split pairs and cycle interpretations remain open.
- Row 7: charge/estimate/ceiling metadata and shared money formatter integration remain open.
- Row 9: actual partial job status/reason/recovery metadata remains open.
- Row 10: Debug human-wait recorded procedure versus live controls, and late accepted step artifacts, remain open.
- Row 12: Tune damaged-lineage/run-pending copy and quoted winning prompt remain open.
- Row 13: overwrite/atomic publication belongs to the store-robustness owner. No disk writer changed here. That owner must also enforce no live terminal control bytes; content-level visible escaping still needs implementation.
- Row 14: exactly-one corrected amount assertion remains open; previous duplicate/downward-correction test remains intact.
- Row 15: requested versus returned judge model distinction remains open.
- Row 16: existing completed-unjudged test stays green; typed literal JSON/whitespace extension remains open.
- Row 17: the requested independent exhaustive 19-mode hostile-field structure/content test remains open. Current readability and parity tests do not establish it.
- Per-mode omissions described in the review (Census hunts/ratings, Crosscheck reviews/inventories/audits, Probe attribution, Debug late artifacts, Trace extraction/verification, Tune executions/archive) still require accepted-event preservation tests and writer changes.
- Other generated live guidance, conditional supporting-evidence summary copy, and all-mode control escaping remain open.
