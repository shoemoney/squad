# Read-only review of `e36149f56`

## 1. Closure of earlier-review findings

### Carried forward from review 3

| # | Verdict | Evidence at HEAD |
|---|---|---|
| 1 | Partly closed | `crates/squad-core/src/export/mod.rs:587` still quotes the frozen plan; structured leaves still fail the string projection at `:551` and are removed at `:574`; the fallback at `:434` still omits numeric/boolean leaves. |
| 2 | Partly closed | `crates/squad-tui/src/plan_chain.rs:642` still includes frozen inputs in Patch; `crates/squad-core/src/export/result.rs:3118` still includes them in the direct answer; both inherit the evidence loss from finding 1. |
| 3 | Closed fully | `crates/squad-core/src/export/mod.rs:611` bounds evidence to the admission sequence; `:519` filters unrelated artifacts. |
| 4 | Closed fully (cited cases) | `crates/squad-protocol/src/followup.rs:390-398` excludes literal blocks; `crates/squad-tui/src/plan_chain.rs:621` requires a known finding. The new comment-boundary case is closed below under review-5 #2 / review-6 new defect 2. |
| 5 | Closed fully | `crates/squad-core/src/export/readable.rs:345` limits passthrough to the hex slot shape; `crates/squad-core/src/export/mod.rs:396` and `:413` quote short and truncated Probe labels. |
| 6 | Partly closed | `crates/squad-core/src/export/readable.rs:330` visibly escapes controls; the hostile-field fixture still calls the renderer at `crates/squad-cli/tests/save_artifacts.rs:1100`; the CLI publication fixture at `crates/squad-cli/tests/export.rs:47` adds status cases but leaves the hostile corpus untested through both writers. |
| 7 | Closed fully | `crates/squad-core/src/export/owned.rs:991` emits the attributed excerpt for an absent slot; `:1123` tests identical text under another author's heading. |
| 8 | Closed fully | `crates/squad-core/src/export/result.rs:3301` supplies document status for attempt or budget exhaustion. |
| 9 | Closed fully | Neutral observation remains at `crates/squad-core/src/export/debugging.rs:300`; document status at `crates/squad-core/src/export/blow_it_up.rs:14`; the empty plan guard at `crates/squad-core/src/export/mod.rs:587`. |
| 10 | Partly closed | `crates/squad-core/src/export/result.rs:3319` omits a blank main body; generic candidate identity at `crates/squad-core/src/export/forge.rs:39` and scoring evidence without a recorded entry at `crates/squad-core/src/export/decide.rs:364` remain. |
| 11 | Partly closed | The shareable room projection suppresses usage diagnostics and replaces WorkState details at `crates/squad-core/src/export/mod.rs:983` and `:1466`; the full transcript still prints error text and provider messages at `:1491` and `:1502`; the full PRD still exposes a local path at `crates/squad-core/src/export/bass_ackwards_prd.rs:543`. |
| 12 | Partly closed | `crates/squad-core/src/export/readback.rs:159` falls back on malformed reports; `:168` retains accepted interpretations; the legacy PRD path still starts at Overview when present at `crates/squad-core/src/export/result.rs:2927`. |
| 13 | Closed fully | `crates/squad-core/src/export/result.rs:3322` composes nonempty supporting evidence. |
| 14 | Closed fully | `crates/squad-core/src/export/result.rs:1131` makes the champion answer literal. |
| 15 | Closed fully | `crates/squad-core/src/export/mod.rs:1431` quotes the plan; `:1448` retains attributed Q&A. |
| 16 | Closed fully | `crates/squad-core/src/export/forge.rs:29` resolves typed references; `:45` quotes the bodies. |
| 17 | Closed fully | `crates/squad-core/src/export/result.rs:2872` limits cleanup to generated text; `crates/squad-core/src/export/survey.rs:245` keeps the first-ballot explanation. |
| 18 | Closed fully | `crates/squad-core/src/export/result.rs:1998` retains the cycles body; `crates/squad-core/tests/rank_saved_result.rs:84` covers the warnings and interpretation. |
| 19 | Closed fully | `crates/squad-core/src/export/result.rs:3421` and `:3426` distinguish estimate and ceiling; `crates/squad-core/tests/saved_document_review.rs:133` checks recorded charges. |
| 20 | Closed fully | `crates/squad-tui/src/plan_chain.rs:639` quotes the original revision; `crates/squad-core/src/export/mod.rs:587` quotes the frozen plan; `crates/squad-core/src/export/owned.rs:991` restores the attributed source; `crates/squad-core/src/export/result.rs:3054` appends literal input. |
| 21 | Closed fully | `crates/squad-core/src/export/result.rs:3261` selects the status-specific title. |
| 22 | Closed fully | `crates/squad-core/src/export/debugging.rs:293` describes a pending observation; `:300` describes continuing without one. |
| 23 | Closed fully | `crates/squad-core/src/export/result.rs:1165` includes literal entrant answers. |
| 24 | Closed fully | `crates/squad-core/src/export/tune.rs:43` records the unselected final prompt; `:77` explains damaged lineage. |
| 25 | Closed fully | `crates/squad-cli/src/export.rs:58` defaults to keeping both files; `:69` requires option 2 to replace; `:70` exits before writing; `:39` prints cancellation. |
| 26 | Closed fully | `crates/squad-core/tests/saved_document_review.rs:46` checks duplicate snapshots and downward corrections in both orders. |
| 27 | Closed fully | `crates/squad-core/src/export/result.rs:152` uses typed usage and the returned judge identity. |
| 28 | Closed fully | `crates/squad-core/src/export/mod.rs:308` recognizes completion; `crates/squad-core/src/export/result.rs:899` records the absence of a ruling. |
| 29 | Partly closed | `crates/squad-cli/tests/save_artifacts.rs:603` covers standalone routes; the hostile mutation still skips selected records at `:1072`, calls the renderer at `:1100`, and lacks field-by-field attribution assertions at `:1128`; the new CLI assertions at `crates/squad-cli/tests/export.rs:115` cover failure prose. |
| 30 | Closed fully | `crates/squad-cli/src/send.rs:555` streams without document price lookups; `crates/squad-cli/src/output.rs:343` keeps provenance out of the live stream. |

### Defects first reported in review 4

| Finding | Verdict | Evidence at HEAD |
|---|---|---|
| A | Closed fully | `crates/squad-core/src/export/mod.rs:455` retains the first sentence; `:488` gathers available evidence; `crates/squad-protocol/src/followup.rs:459` puts the plan picker instructions after the first sentence. |
| B | Closed fully | `crates/squad-protocol/src/followup.rs:395` filters inline comments while retaining other inline markup; the follow-up fixture at `:877` and assertions at `:899` retain the `<br>` marker; the Patch fixture at `crates/squad-tui/tests/polish_e.rs:231` covers the same marker. |
| C | Closed fully | `crates/squad-core/src/export/result.rs:2442` handles rate limits before interpreting diagnostic JSON and gives the provider reset as the point for retry. |
| D | Closed fully | `crates/squad-core/src/export/readback.rs:192` gives the zero-count message; `:197` introduces accepted interpretations only when present. |

### Defects first reported in review 5

| # | Verdict | Evidence at HEAD |
|---|---|---|
| 1 | Closed fully | `crates/squad-protocol/src/followup.rs:390-398` captures the comment range and removes the hidden line before it reaches either consumer. Follow-up checks survival at `:899`; the Patch fixture checks the open risk at `crates/squad-tui/tests/polish_e.rs:221`. The distinct comment-boundary case is closed below. |
| 2 | Closed fully (was partly) | `crates/squad-core/src/export/mod.rs:1468` now delegates to `room_failure_prose` (`:1509-1534`), which emits cause, context-specific next step, and billing/quota-reset guidance. `crates/squad-protocol/src/errors.rs:91-114` still provides the 401/429 base wording; `crates/squad-cli/tests/export.rs:115` still asserts the written room file contains cause and next step for those cases, and the new tests cover the remaining contexts. |

### "New defects" from review 6

| # | Verdict | Evidence at HEAD |
|---|---|---|
| 1 — unknown paid outcome | Closed fully | `crates/squad-core/src/export/mod.rs:1509-1520` detects `recovery.details.resultUnknown: true` and writes "The result is unknown and the provider may still charge ... Review provider billing ...". `crates/squad-cli/tests/export.rs:162-187` asserts the prose and rejects retry/private sentinels. |
| 2 — comment-joined tag | Closed fully | `crates/squad-protocol/src/followup.rs:421` inserts a space when removing an inline comment, so `[F<!-- note -->1]` becomes `[F 1]` and is rejected by the id parser. Tests at `crates/squad-protocol/src/followup.rs:880-902` and `crates/squad-tui/tests/polish_e.rs:237-251` assert F1 stays open and F2 is handled. |
| 3 — recorded quota reset | Closed fully | `crates/squad-core/src/export/mod.rs:1521-1532` calls `free_quota::is_allowance_refusal` and `free_quota::provider_reset_at` (`crates/squad-protocol/src/free_quota.rs:163-174`). When a recorded provider reset exists it is printed in UTC; otherwise the unknown-time wording is used. `crates/squad-cli/tests/export.rs:189-219` covers both the daily-allowance reset case and the ordinary 429 unknown case. |

## 2. New defects in the delta

None identified. The delta closes the three focus areas and adds regression coverage; changes are localized to `squad-core/src/export/mod.rs`, `squad-protocol/src/followup.rs`, `squad-protocol/src/free_quota.rs`, `squad-cli/tests/export.rs`, and `squad-tui/tests/polish_e.rs`.

## Verification

I read `fix-check-saved-documents-6.md` in full and every line of `git diff abb959d8b HEAD -- crates`. I inspected the HEAD versions of the changed files and spot-checked the unchanged files cited by the earlier review. No builds, Cargo commands, edits, commits, or pushes were run.

verified

