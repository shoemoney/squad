# v0.9.0 layout and hierarchy

Branch: `feat/v0.9.0-ux-c-layout`, based on `origin/main` after v0.8.0.

## Changes

1. Menu cells, roster cells, completion descriptions, tips and preview summaries advertise shortening with `…`. Selected menu explanations wrap in a bounded detail region. Recovery prose wraps before the actions; F7 retains the complete recovery text, including full errors and repair paths. Menu sizing reserves action rows before title expansion.
2. A failed, stopped or cancelled result without a plan omits attack, patch, champion-question and PRD continuations. Recovery rows remain, including an `r` row that retries a failed Patch. Authentication still preselects key repair. Unavailable rows show their state instead of a price.
3. The roster folds to one summary below 100 columns. A useful prose pane has at least 76 cells, leaving 72 after its gutter. Theme previews use a side drawer only when that width survives; at 80 and 120 they overlay complete rows. Popups clear complete underlying lines. Repeated transcript rails are removed.
4. List selections use a full row bar, and focused pane titles share the accent/bold style. At narrow widths the existing summary row carries the focused Transcript title. Ordinary pane titles use body colour.
5. Menus and overlays quiet background member identities to one neutral. Roster details and completion explanations use italic rather than terminal DIM. All 19 themes pass the kit contrast calculation under its stated terminal assumptions; mono disabled text measures 15.14:1. The kit now checks the actual italic quiet-text implementation instead of simulating DIM. Legacy selection measurements reflect the accent-backed selection bar.
6. Key setup, scan consent, empty command search, missing-key diagnostics and undersized screens visibly mark their default next action. No input bindings were added or changed.
7. Choice menus suppress the duplicate room footer. Empty composer hints omit Help when the owning footer already supplies it. A completed room retains its one Help hint. Readers retain the compact filename header and rendered document title.

8. Finding descriptions that only repeat their title are omitted in typed reports, Markdown risk lists, saved files, transcript replies and the reader. Case, whitespace and sentence punctuation do not create a distinct description. Attribution, resolution and genuinely different evidence remain. Machine records and committed reply bytes are preserved; the reader caches its human projection alongside the existing Markdown layout.

## Captures

Actual offline Ratatui cells, rendered with Menlo by `scripts/ux-c-captures.py`. These are deterministic test-backend captures, not native terminal screenshots. No provider calls or credentials are used. Before images come from the round-7 review branch; their content differs from the local typed fixtures, so the comparison demonstrates layout rather than identical text.

| Screen | Before / after at 80×24 | After at 120×36 |
|---|---|---|
| Room | [Comparison](room-comparison.png) | [Room](room-120x36.png) |
| Guided menu | [Comparison](guided-comparison.png) | [Guided](guided-120x36.png) |
| Failure menu | [Comparison](failure-comparison.png) | [401 recovery](failure-401-120x36.png) |
| Reader | [Comparison](reader-comparison.png) | [Reader](reader-120x36.png) |

Reference comparison: lazygit and gitui use full-row list selection and distinct focused pane titles; yazi keeps one compact status row and a clear selected item; k9s makes selection readable across the complete table width. The room now spends narrow width on prose, the guided menu uses a selected detail region, recovery menus lead with repair, and the reader keeps a compact filename and content-first body.

[Focused narrow transcript](transcript-focus-80x24.png), [deduplicated Patch transcript](patch-findings-80x24.png), [deduplicated legacy reader](reader-findings-80x24.png), and [typed Nancy findings](distinct-findings-80x24.png) demonstrate the follow-up checks.

Additional captures cover the theme preview, 429 and 504 recovery, no/empty/rejected key, scan consent and empty command search at both sizes. [Contrast calculation](contrast.md).

## Verification

Focused coverage includes all 19 mode terminal fixtures at 80×24 and 120×36, complete selected menu descriptions, wide grapheme truncation, full-row selection, no-result recovery, preselected authentication repair, resumed Patch retries, theme transactions, palette contrast and setup defaults. Snapshot diffs are reviewed before acceptance. The layout run passed 167 tests before the final findings addition. The follow-up focused runs passed 132 TUI tests, 28 export tests, 44 setup/onramp tests and two shared finding-projection tests, with four intentional ignored PTY children. The outer terminal-restoration tests exercised those children. The final workspace gate passed on source commit `5eb1c8a5` with 2,937 tests passed, zero failed and 14 explicitly ignored. Formatting and workspace/all-target Clippy with warnings denied passed. [Machine-readable verification](validation.json).


## Final status

All seven layout items and the additional repeated-description defect are fixed.

| Item | Status | Capture / check |
|---|---|---|
| Ellipses and complete selected/recovery details | Fixed | [Guided menu](guided-80x24.png), [full recovery path](recovery-details-80x24.png) |
| Recovery first, result-dependent actions gated | Fixed | [401](failure-401-80x24.png), [429](failure-429-80x24.png), [504](failure-504-80x24.png) |
| Narrow roster and useful reading width | Fixed | [Room](room-80x24.png), [theme overlay](theme-80x24.png) |
| Consistent selection and pane focus | Fixed | [Selection](guided-80x24.png), [narrow transcript focus](transcript-focus-80x24.png) |
| Neutral modal backdrop and readable secondary text | Fixed | [Preview](theme-120x36.png), [all 19 contrast checks](contrast.md) |
| Visible setup and empty-state defaults | Fixed | [Default-action contact sheet](defaults-contact-sheet.png) |
| Less repeated permanent chrome | Fixed | [Room](room-comparison.png), [guided menu](guided-comparison.png), [failure menu](failure-comparison.png), [reader](reader-comparison.png) comparisons |
| Repeated finding descriptions | Fixed | [Patch transcript](patch-findings-80x24.png), [reader](reader-findings-80x24.png), [Nancy](distinct-findings-120x36.png) |

Required suites in the final gate: `help_coverage` 46 passed, `dead_end` 23 passed, `palette_safety` 14 passed. All 19 themes pass the contrast kit under its stated assumptions; mono disabled text is 15.14:1. The unchanged fake clipboard test timed out once in the earlier run, then passed in focused verification and the final workspace run; its five-second timeout was retained.

The dedicated build folder was removed (60.64 GiB allocated); measured filesystem free space increased by 60.33 GiB. Services were left running. Verification used offline fixtures and no real provider calls.
