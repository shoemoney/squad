# v0.9.0 layout and hierarchy

Branch: `feat/v0.9.0-ux-c-layout`, based on `origin/main` after v0.8.0.

## Changes

1. Menu cells, roster cells, completion descriptions, tips and preview summaries advertise shortening with `…`. Selected menu explanations wrap in a bounded detail region. Recovery prose wraps before the actions; F7 retains the complete recovery text, including full errors and repair paths. Menu sizing reserves action rows before title expansion.
2. A failed, stopped or cancelled result without a plan omits attack, patch, champion-question and PRD continuations. Recovery rows remain, including an `r` row that retries a failed Patch. Authentication still preselects key repair. Unavailable rows show their state instead of a price.
3. The roster folds to one summary below 100 columns. A useful prose pane has at least 76 cells, leaving 72 after its gutter. Theme previews use a side drawer only when that width survives; at 80 and 120 they overlay complete rows. Popups clear complete underlying lines. Repeated transcript rails are removed.
4. List selections use a full row bar, and focused pane titles share the accent/bold style. Ordinary pane titles use body colour.
5. Menus and overlays quiet background member identities to one neutral. Roster details and completion explanations use italic rather than terminal DIM. All 19 themes pass the kit contrast calculation under its stated terminal assumptions; mono disabled text measures 15.14:1. The kit now checks the actual italic quiet-text implementation instead of simulating DIM. Legacy selection measurements reflect the accent-backed selection bar.
6. Key setup, scan consent, empty command search, missing-key diagnostics and undersized screens visibly mark their default next action. No input bindings were added or changed.
7. Choice menus suppress the duplicate room footer. Empty composer hints omit Help when the owning footer already supplies it. A completed room retains its one Help hint. Readers retain the compact filename header and rendered document title.

## Captures

Actual offline Ratatui cells, rendered with Menlo by `scripts/ux-c-captures.py`. These are deterministic test-backend captures, not native terminal screenshots. No provider calls or credentials are used. Before images come from the round-7 review branch; their content differs from the local typed fixtures, so the comparison demonstrates layout rather than identical text.

| Screen | Before / after at 80×24 | After at 120×36 |
|---|---|---|
| Room | [Comparison](room-comparison.png) | [Room](room-120x36.png) |
| Guided menu | [Comparison](guided-comparison.png) | [Guided](guided-120x36.png) |
| Failure menu | [Comparison](failure-comparison.png) | [401 recovery](failure-401-120x36.png) |
| Reader | [Comparison](reader-comparison.png) | [Reader](reader-120x36.png) |

Additional captures cover the theme preview, 429 and 504 recovery, no/empty/rejected key, scan consent and empty command search at both sizes. [Contrast calculation](contrast.md).

## Verification

Focused coverage includes all 19 mode terminal fixtures at 80×24 and 120×36, complete selected menu descriptions, wide grapheme truncation, full-row selection, no-result recovery, preselected authentication repair, resumed Patch retries, theme transactions, palette contrast and setup defaults. Snapshot diffs are reviewed before acceptance. The final focused run passed 167 tests with four intentional ignored PTY child tests. The outer terminal-restoration tests exercised those children. Final workspace gate results are recorded below after completion.
