# Plain mode follow-up dispositions

Review: `fix-check-plain-mode-2.md` on `origin/review/v1.0.0-readthroughs`, reviewing `357caa1df`. This lane remains a post-1.0 candidate. The previous report and its run artifacts retain their tested revisions.

| Row | Disposition |
|---|---|
| 1. Initial price review | Waiting for native preflights to expose the shared admission decision for both fresh and restored quotes. The current Run default remains open. |
| 2. Other paid operations | Waiting for shared contract preparation for startup, chat, collection, retries and scans. The remaining-budget disclosure alone does not establish threshold compliance. |
| 3. Follow-up ceiling | Waiting for the shared decision on the actual maximum. The existing likely-price guard remains open. |
| 4. Recovery default | Plain recovery excludes Submit from the first default and gives every Submit a fresh review with Back recommended. The typed choice uses the existing recovery handler. Core integration for amount and class remains part of rows 1–3. |
| 5. Whole-chain review | Plain reads the actual shared Tournament forecast and shows total and per-stage bounds, remaining budget and qualifications. Its review keeps the roster and authorizes the Tournament only. The two roster-switch options have an explicit full-terminal route. |
| 6. Runtime quota hold | Waiting for the runtime quota protocol and recovery owner from main. Plain startup now names the limitation and the full-terminal route on a version that supports it. |
| 7. Recovery disclosure | Displays the selected frozen disclosure before the fresh approval choice and repeats it through Help. |
| 8. Cost figures | Plain preserves up to six decimal places and uses shared participant, warning, source and call details. The native Enter issue remains row 1. |
| 9. Paid setup test | Switched to funded `wizard-paid` and checks both ping and readiness traffic. The original archived failure stopped before paid consent. The corrected test reaches consent and fails when Enter sends paid checks. |
| 10. Save/Export | Stands. Exact headless commands implement the accepted replacement route and the provider-count test covers local handling. |
| 11. Full-screen actions | Stands. Named sessions, lifecycle commands, settings-aware resume and specific alternatives cover the recorded non-money gaps. |
| 12. Prompt and failure contract | Stands. Numbered choices and their keys repeat at retries. Work and fatal paths list their available actions. |
| 13. Census plan | Stands. Both entry steps name the saved-plan default. |
| 14. Coverage count | Stands. The archived 89 checks consist of 82 PTYs, four units and three pipes. Row 9 corrects the distinction between the eight failures and seven demonstrated unsafe defaults. |
| 15. EOF and limit | Stands with the existing qualification. Ctrl+D cancels the native quote on resume. Actual terminal hangup demonstrates bounded exit and zero generation. |
| 16. Ordered output | Stands for byte-level evidence. Screen-reader operation requires separate qualification. |
| 17. Shared files and credits | Stands for the reviewed delta. This follow-up extracts preflight disclosures while preserving full-screen text order. The two Tournament widget files are outside this change. |
| 18. Forge red test | Waiting with row 1. The archived failure reached the generation count. |
| 19. Tournament red test | Waiting with row 1. Row 5 has a separate forecast journey. |
| 20. Chat red test | Waiting with row 2. |
| 21. Debate collection red test | Waiting with row 2. |
| 22. Grill collection red test | Waiting with row 2. |
| 23. Startup red test | Waiting with row 2. |
| 24. Paid setup red test | Funded fixture and traffic assertions corrected in row 9. Safe default still waits with row 2. |
| 25. Follow-up red test | Waiting with row 3. The fixture already proves the likely and ceiling are on opposite sides of the threshold. |
| 26. Saved quote | Stands. The shared result controller supplies quote data and an explicit Run route. The amount used to decide Enter remains row 3. |
| 27. Recovery options | Stands for shared options and explicit RaiseLimit. Rows 4 and 7 cover the separate Submit decision and disclosure. |
| 28. Setup class | Stands for explicit class changes and retained selection. Paid Check threshold and runtime quota remain rows 2 and 6. |
| 29. Operation bound | Stands as a disclosed conservative session-cap bound. Actual per-operation preparation and policy remain row 2. |
| 30. Dependencies | Shared branch `7aed8b8b7` exposes a transactional function taking typed request, run, policy and token. `d82d68542` adds read-only native preparation, which still needs to be joined to quote review, approval and dispatch. The legacy plain preflights and scans have no compatible authority to forward. |
| 31. Test expectations | Stands. Existing deadlines and assertions remain. Row 9 replaces the unrelated free-tier refusal with a funded path. |
| 32. EOF, pipes and fresh input | Stands for input and transport behavior. Fresh input and EOF handling are independent of the paid defaults tracked above. |

The admission branch and runtime quota implementation have diverged from this lane. The financial checks remain open until the shared runtime supplies the contracts and decisions at those call sites.

Focused run on the source in this change:
- Passed `fix_paid_tournament_discloses_the_whole_guided_path_before_review`, `fix_price_review_eof_says_cancelled_and_dispatches_nothing`, `member_failure_keeps_results_and_offers_recovery` and `review_failed_result_edit_retains_the_complete_request_and_retries`.
- Failed `fix_paid_setup_enter_cannot_approve_above_ceiling_threshold` at the post-Enter ping assertion. The test first observed paid consent and zero ping or readiness requests.
- The two existing recovery journeys check general navigation and retained results. The exact paid-subset and frozen-disclosure journeys from rows 4 and 7 still need targeted runtime evidence.
- Eight focused CLI library tests passed, including `native_preview_preserves_subcent_precision`. The same name filter matched zero TUI tests.
- Rustfmt on the changed Rust files and `git diff --check` passed.

## Main integration

Main at `bad0fc581` is merged into the published r2 lane. Conflicts in the CLI
module exports, terminal PTYs, preflight text, Fish completions and terminal
inventory were reconciled. Both protected Tournament widgets match main.

| Review rows | Disposition after the merge |
|---|---|
| 1, 18, 19 | Native initial and restored quotes use reserved cost. Above-threshold Enter cancels the quote, and a fresh numbered Run remains available. |
| 2, 20–24, 28, 29 | Startup and preliminary collection use the disclosed cap for conservative default selection. Setup uses the shared scan plan's capped worst case. Ordinary chat and Retry/Regen also pass through the core's bounded Question admission. |
| 3, 25, 26 | Both plain and the reused follow-up controller check the reserved amount. Back is the recommended choice above threshold. |
| 4, 7, 27 | Submit requires a fresh typed choice after the selected frozen recovery disclosure. Recovery checks remain owned by the engine. |
| 5 | The shared whole-chain forecast is spoken before the first stage. Free or cheaper paid roster switching has a stated full-terminal route. |
| 6 | Runtime holds show the recorded reset and offer wait, cancel and an exact paid quote. Scope and quote identity are passed back to core. Waiting or Enter at the paid quote leaves the class unchanged. |
| 8 | Native previews use the same money formatter and disclosures as full-screen. |
| 9 | The funded setup scenario now checks the real paid-consent boundary. |
| 10–17, 31–32 | Existing action routes, text and error choices, counts and evidence qualifications stand. EOF cancels native price reviews and never approves work. |
| 30 | Ordinary requests use native Question admission. The legacy adapters reuse the integer threshold comparator for presentation and retain the native engine as the final authority. Unknown started work is not retried in plain mode. |

Verification on source `0f99b7c09fe66771f20584817719d0445bd34e0a`:

- `plain_interactive` passed all 88 checks, including all eight ceiling regressions and the exact runtime quota switch. The quota journey recorded zero paid POSTs before a typed approval and one after.
- `plain_pipes_r2` passed all three pipe journeys.
- Workspace formatting and all-target Clippy with warnings denied for `squad-cli`, `squad-tui`, and `squad-core` passed.
- The unchanged full-terminal choices remain available for switching the whole-path roster. The exact frozen PRD and paid-subset recovery paths use the shared handler and fresh confirmation. Existing recovery journeys passed, while those two specific variants still lack their own PTY journeys.

## Tournament ceiling alignment

Merged security review commit `107e22cf7`. Tournament preflights show the
worst-case approval ceiling separately from the running reservation. The room
can show a plain preview without changing the configured threshold or deriving
a different core confirmation verdict. The initial and restored preview uses
the shared `PreflightView::enter_runs` decision. Follow-ups use
`App::followup_enter_allowed` with the exact saved-stage authority. Recovery
uses the shared recovery verdict after speaking the selected frozen disclosure
and Tournament ceiling, with a fresh typed Run where required. A missing
initial rolling ceiling offers cancellation and a fresh quote.

Verified source `600fcbe5eca95d9df73dea5f255fd9dbeaa186ba`. The plain-policy
test pins a $4 threshold, $9 ceiling and $3.52 running reservation. The offline
binary journey uses a real $1.54 reservation and $33.85 ceiling at the same
threshold. Enter produces zero generation POSTs and a cancellation event.
Typing Run on a fresh quote produces generation and an explicit confirmation
event matching the displayed plan ID and contest ID.

The final gate passed 89 plain-interactive checks, three pipe journeys, ten
filtered library checks and two upstream Tournament start/rematch runtime
checks. Workspace formatting and all-target Clippy with warnings denied passed
for core, TUI, CLI and protocol.
