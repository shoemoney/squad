# Modes A review

## Shared defects handed off (do not edit in this branch)

| Screen / capture | Cause | Suggested fix |
|---|---|---|
| All healthy result menus, especially Forecast and Negotiate: `before/forecast-happy-80x24.txt`, `result-menu` | `crates/squad-tui/src/now_what.rs` builds the tournament chain and selects Blow it up for unrelated completed modes. | Use each mode's next useful action; prefer Read for forecasts, decisions and rehearsal playbooks. Label the breadcrumb for that mode. |
| Help telemetry versus actual page: `before/decide-happy-80x24.txt`, `input-help` / `result-help` | `review_state.rs::snapshot` records `context`, not the routed/display context. The input page correctly says Decide mode, while telemetry says guided-menus. | Record the actual displayed topic and stage separately. Input help works; the result page describes next-step controls and exposes mode topics through search. |
| Debate's choose-participants screen: `before/debate-happy-80x24.txt`, `pick-default` / `dismiss-empty-pick` | Shared pending-pick controls display two names but do not submit them on Enter; empty submission enters recovery, which restores the original guided draft. | Model a selected pair and submit it on Enter, or say explicitly that the user must type two names; preserve the pending-pick surface during repair. |
| Result reader appendix: `before/tournament-happy-80x24.txt`, `read-result` / `read-page` | Shared Markdown reader displays literal `<details>` and `<summary>` from the saved result. | Support these generated disclosure elements or strip the wrapper in the reader. |
| Negotiate saved title spans the delimiter/counterpart: `before/negotiate-happy-80x24.txt`, `read-result` | Shared result metadata uses the full multiline submission for the title. | Collapse title whitespace and use the first goal line for the title; retain the full prompt in provenance. |
| Forge settled transcript: `before/forge-happy-80x24.txt`, `saved` | Shared `widgets/contest_status.rs::terminal_lines` humanizes internal `fusion_won` into the fragment “fusion won”. | Prefer a complete mode-specific explanation; the Forge report already provides one. |

Capture paths above are relative to [modes-a-evidence](modes-a-evidence/). These are observed failures, not fixes claimed by this branch.

## Checkpoint

The initial healthy fixture journeys completed for all seven modes at 80×24 and 120×36, including Read, /save, /export and quit. The initial resume capture was premature and is not counted as resume proof; the final runner waits for a fresh process state. The Debate journey used the displayed two member names after capturing the failed empty Enter. Initial screen transcripts and structural summaries are retained under `modes-a-evidence/before/`.

Mode-owned fixes and final fault/cancellation journeys are in progress. Full gate is pending. No provider calls leave the private loopback network namespace. Child app environments use a private HOME and `--env-file /dev/null`.
