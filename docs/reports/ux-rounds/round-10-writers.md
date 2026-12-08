# Round 10 — mode summaries and saved-file labels

Result menus use the saved document’s outcome summary. The empty generic chain ledger no longer claims that a finished Crosscheck, Rank, PRD or other mode has zero findings. Legacy files without a title/summary get neutral text; Negative Nancy can fall back to its own typed surviving reasons.

Each mode has a test comparing its headline number with its rendered body, in healthy and one-member-failed offline runs. A separate test per mode checks that the menu shows that same saved outcome. Crosscheck counts gap rulings, excluding closed checks and residual notes; Probe counts distinct remaining possibilities across branches and uses list items so commas inside titles cannot inflate the count. Rank counts numbered items even in older exports without identity separators. Tune, Decide, Forecast and Debug count both table rows and the labelled lists used when tables are too wide; a data item named “Option” is not mistaken for a table header. Census distinguishes zero confirmed gaps from unresolved entries.

The prose guard rejects enum-style snake_case and zero-based “case 0”, in addition to the existing ID/HTML/title/table checks. Literal source code and commands remain copyable. Crosscheck fixture labels use human lens names and one-based cases. Tune distinguishes its original prompt from numbered generations and labels held-out/training cases as such. Identifiers remain restricted to the final **Run details** section.

## Before / after by mode

Before excerpts are from the merged offline export fixtures. After excerpts are from the same fixtures rendered through the revised save composer. The result-menu regression checks use those saved outcomes directly.

### Survey

Before: 6 source answers retained. COMPLETE · all required survey participation accepted. Claim map: 1 consensus · 0 contested · 1 lone insight · 0 lone dissents. Strongest consensus: “Testing catches regressions.”

After: 6 members on the survey roster. Complete: all required survey participation accepted. Claim map: 1 consensus · 0 contested · 1 lone insight · 0 lone dissents.

### Debate

Before: member0 won the debate, ruled by fixture/judge. Reason: Tie breaker. Read the result and its supporting evidence below.

After: member0 won the debate, ruled by fixture/judge; 8 contributions assessed. Reason: Tie breaker.

### Tournament

Before: member2 won the tournament after 5 elimination rounds (5 accepted rankings, including replays). Champion's final answer: SOURCE_fixture/member2

After: member2 won the tournament after 5 elimination rounds (5 accepted rankings, including replays). Champion's final answer: SOURCE_fixture/member2

### Grill

Before: The final plan was revised through 10 attributed questions. Review the answers before using it.

After: The final plan was revised through 10 attributed questions. Review the answers before using it.

### Census

Before: CENSUS · pass 2 · plan version 1. Found 1 gap; estimated 0.0 to 0.0 gaps still unfound.

After: CENSUS · pass 2 · plan version 1. Found 1 gap; estimated 0.0 to 0.0 gaps still unfound.

### Crosscheck

Before: 153 gaps ruled on the grid; the audit was clean. Read the result and its supporting evidence below.

After: 153 gaps found on the coverage grid; the closure audit passed. Read the result and its supporting evidence below.

### Probe

Before: Decision tree: Reopen diagnostic brief; predictions cannot distinguish explanations. No checks performed.

After: 3 possibilities remaining in the decision tree. Follow its checks within the diagnostic brief. No checks performed.

### Forge

Before: Fusion by @member4 beat the best draft. Read the result and its supporting evidence below.

After: 1 winning draft selected. Fusion by @member4 beat the best draft. Read the result and its supporting evidence below.

### Forecast

Before: Will the project launch by 2027-12-31? Pooled probability: 55.0%. Spread of the room: 55.0%–55.0%; individual range: 55%–55%.

After: 6 member forecasts pooled. Will the project launch by 2027-12-31? Pooled probability: 55.0%. Spread of the room: 55.0%–55.0%; individual range: 55%–55%.

### Decide

Before: Winner: Build. robust · margin 3.00 points · 6 members rank the leader first

After: 2 options ranked. Winner: Build. robust · margin 3.00 points · 6 members rank the leader first

### Negotiate

Before: A rehearsal across 3 tables against modelled counterparts; the playbook opens: Ask about priorities. These are hypothetical counterparts, not facts.

After: A rehearsal across 3 tables against modelled counterparts; the playbook opens: Ask about priorities. These are hypothetical counterparts, not facts.

### Blow It Up

Before: 1 vector survived the attack; the worst is high / likely · Unauthenticated arbitrary requests · risk score 9 points.

After: 1 vector survived the attack; the worst is high / likely · Unauthenticated arbitrary requests · risk score 9 points.

### Negative Nancy

Before: 1 failure reason remains. Review the findings before using the revised plan.

After: 1 failure reason remains. Review the findings before using the revised plan.

### Rank

Before: 3 items ranked; the top item is Repair data loss. Read the result and its supporting evidence below.

After: 3 items ranked; the top item is Repair data loss. Read the result and its supporting evidence below.

### Readback

Before: Complete with 3 open items. 3 open questions to settle before building from this spec.

After: Complete with 3 open items. 3 open questions to settle before building from this spec.

### Debug

Before: Result: isolated. Investigated the failure Read the result and its supporting evidence below.

After: 2 hypotheses assessed. Result: isolated. Investigated the failure Read the result and its supporting evidence below.

### Trace

Before: Trace complete: 1 claim checked against the source packet. Records are retained for thirty days. [Claim 1]

After: Trace complete: 1 claim checked against the source packet. Records are retained for thirty days. [Claim 1]

### Tune

Before: Tuned: 0.50 to 1.00 on held-out cases. Read the result and its supporting evidence below.

After: 3 held-out cases scored. Tuned: 0.50 to 1.00 on held-out cases. Read the result and its supporting evidence below.

### Bass Ackwards Prd

Before: A PRD for “Status page” with 2 milestones and 3 definition-of-done items. Checks have findings; review the checks below.

After: A PRD for “Status page” with 2 milestones and 3 definition-of-done items. Checks have findings; review the checks below.

## Reader follow-up for F2

The writer emits a standard fenced `diff` block and now guarantees a separate closing-fence line even when the stored diff has no final newline. The export test parses the Markdown and requires a `diff` code-block event with the exact diff content.

The worker identified synthetic opening-fence labels in both `parse_styled_blocks` and `render_events`. Integration now omits those labels while retaining `FenceHighlighter::render`, language metadata and `code_source`. Regressions cover fenced/indented diff content, nested highlighting, unknown-language fallback and literal triple-backticks inside copyable code. The reader-focused sweep passes 36 tests with four existing manual ignores, and strict workspace all-target Clippy exits 0. The full TUI sweep passed every target except two requiring the expected snapshot changes; their reruns pass all eight tests. Five snapshot diffs were read before acceptance: the structural snapshot, three transcript sizes and the composed answer view. They remove synthetic fence rows and their resulting scroll shift. Historical/safety wrapping oracles, property domains, regression seeds and deadlines remain unchanged. This resolves the small reader fence-label handoff; the final union gate remains separate.

Tune’s UUID and targeted export command remain inside the final **Run details** section, as requested. The strengthened guard checks that no ID appears in the body; displaying this section is a reader/action policy separate from writer placement.

## Validation

Focused checks passed for the 19 mode count tests, 19 menu-summary tests, existing menu behavior, readability guard, Probe export and Tune diff parsing. Menu/Probe snapshot diffs were read before acceptance. The exact full workspace gate passed with exit code **0** on `fdec45084cd2cb691e30dba4471ea7d8b43292ff`, after refreshing integration through `9d2c9d314f91cd9103a7b5aec9fc0b5bba6d1522`.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The gate used eight build jobs and four test threads in the dedicated `r9-writers` target directory. Formatting, clippy with warnings denied, workspace tests and documentation tests passed. This includes the 24 count checks, 19 menu-summary checks and the healthy/failed-member live writer sweep. The large workflow passed with its original assertions and 45-second per-step deadline; test concurrency was reduced to limit contention on the shared host. No tests or deadlines were weakened. The Census empty-result headline remains available alongside its explicit zero-confirmed-gap count.

See the [validation receipt](round-10-writers-gate.json) and [compressed full log](round-10-writers-gate.log.gz). The reader fence-label follow-up above is separate from the writer gate and remains for its owner.

## Integration preservation repair

Two parent regressions reproduced global underscore replacement in links, paths, email addresses and identifiers, and unrelated case-number changes when a document mentioned case 0. Removed those document-wide rewrites; typed case formatting and the one-based human fixture labels remain. Both regressions now pass, as do all incoming readability/count checks. Parent focused validation: 208 passes, zero failures, strict workspace all-target Clippy exit 0. This is scoped integration evidence; the final union gate and CI remain separate. No snapshot was regenerated and no assertion or deadline was weakened.
