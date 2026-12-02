# Mode B review

## Shared-code handoffs

| Screen | Capture | Cause | Suggested fix |
|---|---|---|---|
| Rank and Survey completed result menu, 80×24 | Initial probes `/tmp/mb-rank-2/021-running.txt`, `/tmp/mb-survey-1/` resumed result | `crates/squad-tui/src/now_what.rs` applies the plan-chain menu/default and Tournament breadcrumb to these modes | Default to Read the result for analytical results; use a mode-specific breadcrumb and follow-up description. Rank has no final plan, yet Blow it up is selected. |

## Work in progress

Text-only journeys use `scripts/review-kit/modes_b.py`, built with `squad-tui/review-state`, inside a private loopback-only network namespace. Every distinct observed pane and key dispatch is captured. Fixture processes use clean configuration and `--env-file /dev/null`. No real model/provider calls are made. Final journey matrix, fixes, and gate evidence will replace this checkpoint.
