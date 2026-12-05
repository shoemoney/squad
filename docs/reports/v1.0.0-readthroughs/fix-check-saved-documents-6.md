# Saved documents follow-up review 6

Changes required before release. Saved room guidance can suggest retrying paid work whose outcome and possible charge are still unknown. The Patch parser removes the reported multiline hidden example, but joining text around a comment can create a new disposition. Room export now gives a cause and next step for the reported HTTP 401 and ordinary 429 cases.

Reviewed `origin/fix/v1.0.0-saved-documents-billing-rc` at `abb959d8b3f688e0b9896cd5a09ed819055a64ed` against `44fc7d31f`. References are repository-relative and point to the reviewed head. Closure applies to the cases described in review 5.

## Findings carried forward from review 3

| # | Finding | Verdict and evidence |
|---|---|---|
| 1 | Frozen plan and evidence fidelity | **Partly closed.** The plan remains quoted at `crates/squad-core/src/export/mod.rs:587`. Structured values under named fields still fail the string projection at :551 and are removed at :574. The fallback still omits numeric and boolean leaves at :434. |
| 2 | Patch and direct-answer inputs | **Partly closed.** Patch includes frozen inputs at `crates/squad-tui/src/plan_chain.rs:642` and the direct answer includes them at `crates/squad-core/src/export/result.rs:3118`. Both inherit the evidence loss in finding 1. |
| 3 | Later attribution | **Closed fully.** `crates/squad-core/src/export/mod.rs:611` bounds evidence to the admission sequence and :519 filters unrelated artifacts. |
| 4 | Example lines alter Patch ledger | **Closed fully for the cited code, quote and unknown-ID cases.** `crates/squad-protocol/src/followup.rs:392` excludes literal blocks and `crates/squad-tui/src/plan_chain.rs:621` requires a known finding. See the new comment-joining case below. |
| 5 | Active Markdown in accepted text | **Closed fully for the cited bypasses.** `crates/squad-core/src/export/readable.rs:345` limits passthrough to the hex slot shape. `crates/squad-core/src/export/mod.rs:396` and :413 quote short and truncated Probe labels. |
| 6 | Terminal controls and HTML | **Partly closed.** `crates/squad-core/src/export/readable.rs:330` visibly escapes controls. The hostile-field fixture still calls the renderer at `crates/squad-cli/tests/save_artifacts.rs:1100`. The CLI publication fixture at `crates/squad-cli/tests/export.rs:47` adds status cases and leaves the hostile corpus untested through both writers. |
| 7 | Registered source loss or substitution | **Closed fully for identical-text suppression.** `crates/squad-core/src/export/owned.rs:991` emits the attributed excerpt for an absent slot and :1123 tests identical text under another author's heading. |
| 8 | Negative Nancy terminal instructions | **Closed fully for the cited failure.** `crates/squad-core/src/export/result.rs:3301` supplies document status for attempt or budget exhaustion. |
| 9 | Debug, Blow it up and rematch copy | **Closed fully for the cited cases.** Neutral observation copy remains at `crates/squad-core/src/export/debugging.rs:300`, document status at `crates/squad-core/src/export/blow_it_up.rs:14`, and the empty plan guard at `crates/squad-core/src/export/mod.rs:587`. |
| 10 | Empty sections and placeholders | **Partly closed.** `crates/squad-core/src/export/result.rs:3319` omits a blank main body. Generic candidate identity at `crates/squad-core/src/export/forge.rs:39` and scoring evidence without a recorded entry at `crates/squad-core/src/export/decide.rs:364` remain. |
| 11 | Diagnostics, local paths and secrets | **Partly closed.** The shareable room projection suppresses usage diagnostics and replaces WorkState details at `crates/squad-core/src/export/mod.rs:983` and :1466. The full transcript still prints error text and provider messages at :1491 and :1502. The full PRD still exposes a local path at `crates/squad-core/src/export/bass_ackwards_prd.rs:543`. |
| 12 | Old sessions and original detail | **Partly closed.** `crates/squad-core/src/export/readback.rs:159` falls back on malformed reports and :168 retains accepted interpretations. The legacy PRD path still starts at Overview when present at `crates/squad-core/src/export/result.rs:2927`, skipping sections before it. |
| 13 | JSON suppressed the entire appendix | **Closed fully for the cited veto.** `crates/squad-core/src/export/result.rs:3322` composes nonempty supporting evidence. |
| 14 | Tournament unquoted the champion | **Closed fully.** `crates/squad-core/src/export/result.rs:1131` makes the champion answer literal. |
| 15 | Grill truncated the final plan | **Closed fully for the cited heading.** `crates/squad-core/src/export/mod.rs:1431` quotes the plan and :1448 retains attributed Q&A. |
| 16 | Forge rewrote candidate constants | **Closed fully for the cited replacement.** `crates/squad-core/src/export/forge.rs:29` resolves typed references and :45 quotes the bodies. |
| 17 | Failure cleanup removed unrelated evidence | **Closed fully for the cited literals and ballot disclosure.** `crates/squad-core/src/export/result.rs:2872` limits cleanup to generated text and `crates/squad-core/src/export/survey.rs:245` keeps the first-ballot explanation. |
| 18 | Rank lost warnings and interpretation | **Closed fully.** `crates/squad-core/src/export/result.rs:1998` retains the cycles body. `crates/squad-core/tests/rank_saved_result.rs:84` covers the warnings and interpretation. |
| 19 | Money lost its meaning | **Closed fully for the cited wording.** `crates/squad-core/src/export/result.rs:3421` and :3426 distinguish estimate and ceiling. `crates/squad-core/tests/saved_document_review.rs:133` checks recorded charges. |
| 20 | Exact quoted bytes | **Closed fully for the cited omissions.** `crates/squad-tui/src/plan_chain.rs:639` quotes the original revision. `crates/squad-core/src/export/mod.rs:587` quotes the frozen plan, `crates/squad-core/src/export/owned.rs:991` restores the attributed source, and `crates/squad-core/src/export/result.rs:3054` appends literal input. |
| 21 | Generic partial status erased failed or running state | **Closed fully for Forge.** `crates/squad-core/src/export/result.rs:3261` selects the status-specific title. |
| 22 | Debug human wait | **Closed fully for the cited copy.** `crates/squad-core/src/export/debugging.rs:293` describes a pending observation and :300 describes continuing without one. |
| 23 | Tournament dropped entrants | **Closed fully for the typed-answer omission.** `crates/squad-core/src/export/result.rs:1165` includes literal entrant answers. |
| 24 | Tune Esc and live retry advice | **Closed fully for the cited messages.** `crates/squad-core/src/export/tune.rs:43` records the unselected final prompt and :77 explains damaged lineage. |
| 25 | Overwrite rules | **Closed fully for in-place CLI truncation.** `crates/squad-cli/src/export.rs:58` defaults to keeping both files and :69 requires option 2 to replace the existing file. |
| 26 | Duplicate and corrected costs | **Closed fully for the reported receipts.** `crates/squad-core/tests/saved_document_review.rs:46` checks duplicate snapshots and downward corrections in both orders. |
| 27 | Judge and planned participation | **Closed fully for the reported mismatch.** `crates/squad-core/src/export/result.rs:152` uses typed usage and the returned judge identity. |
| 28 | Complete unjudged Debate | **Closed fully.** `crates/squad-core/src/export/mod.rs:308` recognizes completion and `crates/squad-core/src/export/result.rs:899` records the absence of a ruling. |
| 29 | Tests, snapshots and authorship | **Partly closed.** `crates/squad-cli/tests/save_artifacts.rs:603` covers standalone routes. The hostile mutation still skips selected records at :1072, calls the renderer at :1100, and lacks field-by-field attribution assertions at :1128. The new CLI assertions at `crates/squad-cli/tests/export.rs:114` cover failure prose. |
| 30 | Scope and snapshot review | **Closed fully for the cited live-path concern.** `crates/squad-cli/src/send.rs:555` streams without document price lookups. `crates/squad-cli/src/output.rs:343` keeps provenance out of the live stream. This delta changes no snapshots. |

## Defects first reported in review 3

| Finding | Verdict and evidence |
|---|---|
| A. Missing inputs copy picker instructions | **Closed fully for the cited resolver messages.** `crates/squad-core/src/export/mod.rs:455` retains the first sentence and :488 gathers available evidence. `crates/squad-protocol/src/followup.rs:459` puts the plan picker instructions after the first sentence. |
| B. Inline HTML suppresses valid dispositions | **Closed fully for the inline br marker.** `crates/squad-protocol/src/followup.rs:395` filters inline comments while retaining other inline markup. The follow-up fixture at :879 and its assertions at :899 retain the br marker in handling. The Patch fixture at `crates/squad-tui/tests/polish_e.rs:231` covers the same marker. |
| C. Provider diagnostic overrides rate-limit cause | **Closed fully for the cited single 429 in contest export.** `crates/squad-core/src/export/result.rs:2442` handles rate limits before interpreting diagnostic JSON and gives the provider reset as the point for retry. |
| D. Empty partial Readback contradicts itself | **Closed fully.** `crates/squad-core/src/export/readback.rs:192` gives the zero-count message and :197 introduces accepted interpretations only when present. |

## Defects first reported in review 4

| # | Finding | Verdict and evidence |
|---|---|---|
| 1 | Standalone room files publish provider diagnostics | **Closed fully for the reported WorkState and usage records.** `crates/squad-core/src/export/mod.rs:709` skips the raw fallback, :983 skips usage diagnostics, and :1466 emits public wording. The CLI fixture reads the written files and checks both sentinels at `crates/squad-cli/tests/export.rs:101`. |
| 2 | Standalone files drop exact user input | **Closed fully for the normalized-body case.** Room export collects original text at `crates/squad-core/src/export/mod.rs:180` and supplies it at :231. Contest export supplies it at `crates/squad-core/src/export/result.rs:217` and appends it at :3067. `crates/squad-cli/tests/export.rs:102` checks spaces and literal spelling. |
| 3 | Source restoration breaks GFM table columns | **Closed fully for the pipe case.** `crates/squad-core/src/export/owned.rs:953` identifies cell ranges and :967 escapes substitution pipes. The parsed-cell regression remains at :1097. |
| 4 | Cancel is reported as a write failure | **Closed fully.** `crates/squad-cli/src/export.rs:70` exits before writing and :39 prints cancellation. The PTY regression is now at `crates/squad-cli/tests/export.rs:529`. |

## Defects first reported in review 5

| # | Finding | Verdict and evidence |
|---|---|
| 1 | Hidden inline HTML can mark a surviving finding fixed | **Closed fully for the cited multiline inline comment.** `crates/squad-protocol/src/followup.rs:395` captures the comment range, and :415 removes the hidden line before it reaches either consumer. The subsequent follow-up checks survival at :899 and the Patch fixture checks the open risk at `crates/squad-tui/tests/polish_e.rs:221`. A distinct comment-boundary case appears below. |
| 2 | Room failure summaries omit the cause and next step | **Partly closed.** `crates/squad-core/src/export/mod.rs:1468` now emits both fields. `crates/squad-protocol/src/errors.rs:91` and :111 cover the cited 401 and ordinary 429, and `crates/squad-cli/tests/export.rs:114` checks the written room file for both. The projection still loses known context for unknown-outcome and daily-allowance failures. |

## New defects

1. **A saved room can direct a user toward repeating paid work with an unresolved charge.** `crates/squad-core/src/export/mod.rs:1468` passes only the code and HTTP status, so the new guidance ignores the recorded unknown-outcome decision. `crates/squad-core/src/router/executor.rs:286` disables retry and explains that the result and possible charge are unknown, and :322 records that distinction. A paid request whose connection drops after dispatch can carry `PROVIDER_NETWORK_ERROR`, as mapped at `crates/squad-agents/src/agents/mod.rs:618`. The room save then tells the user to check the network before retrying at `crates/squad-protocol/src/errors.rs:205`. A reader can start a second paid run while the first charge is unresolved. **Proposed test.** Export a room with a failed paid attempt carrying `recovery.details.resultUnknown: true` and a network failure. Require an unknown-result and possible-charge explanation plus a billing review step. Check that generic retry guidance and raw provider details are absent.

2. **Comment removal can manufacture a finding tag.** `crates/squad-protocol/src/followup.rs:415` concatenates text on both sides of a comment. A revision containing the source line `[F<!-- note -->1] fixed: editorial example` enters both consumers as `[F1] fixed: editorial example`. The original source contains no contiguous `[F1]` tag. The reconstructed tag can move F1 to Risks addressed via `crates/squad-tui/src/plan_chain.rs:613` and :632, then mark F1 fixed in a later follow-up via `crates/squad-protocol/src/followup.rs:527` and :543. **Proposed test.** Use a comment-split F1 tag alongside an intact F2 tag with a trailing comment and inline br marker. Assert that F1 stays open and F2 retains its handling in the saved Patch and resolved follow-up.

3. **A room export says a recorded quota reset is unknown.** The free-tier normalization records the daily allowance source and a validated reset in `crates/squad-core/src/router/quota_pause.rs:29` and :41. The new room projection discards those fields at `crates/squad-core/src/export/mod.rs:1468`. Both rate-limit branches in `crates/squad-protocol/src/errors.rs:111` and :213 say the reset time is unknown. A room saved after OpenRouter refuses the daily free allowance with a valid reset gives the reader no usable time to resume. **Proposed test.** Publish a room containing a normalized free-allowance 429 with a fixed reset timestamp. Require the daily allowance cause and the recorded reset in plain prose without the diagnostic JSON. Include an ordinary 429 with no reset to preserve the unknown-time case.

## Verification scope

I read the task before starting and again before writing, review 5 in full, and all 489 lines of `git diff 44fc7d31f abb959d8b -- crates`, including the changed tests. I traced the saved-room and ledger consumers and checked the delta with `git diff --check`. The verdicts are from static inspection. I ran no builds, Cargo commands or tests and made no repository edits or pushes.
