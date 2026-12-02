# v0.8.0 polish F

Round-3 reference frames were inspected before editing. These new captures are actual Ratatui renderer cells at 80×24 and 82×24, rasterized by `scripts/polish-f-captures.py`; the room uses a typed, completed offline Nancy fixture. No real provider calls are needed. Captures were opened and inspected.

| Item | Change and evidence |
|---|---|
| Locators | Cache roots are replaced by the filename and session-folder description; recognizable home paths remain home-relative. Styled report locators use the shortened text as well. [Reader 80](reader-80.png), [reader 82](reader-82.png). |
| PRD overview | The document writer goes straight from title to Overview instead of interpolating the same paragraph twice. The export regression requires that the overview appears exactly once. |
| Scan consent | Free scan is the first choice, explicitly `$0.00 (Enter)`; the optional paid scan and its estimate occupy a separate choice below it. [80 columns](consent-80.png), [82 columns](consent-82.png). |
| Theme preview and summaries | Transcript width is reserved before preparing and wrapping the room, rather than covering a full-width transcript. Heading markers are removed from compact champion text and punctuation-only missing-vote suffixes are suppressed. [Dracula 80](theme-dracula-80.png) / [82](theme-dracula-82.png), [GitHub Light 80](theme-github-light-80.png) / [82](theme-github-light-82.png), [Mono 80](theme-mono-80.png) / [82](theme-mono-82.png). |
| Completion hints | Completed room cards defer their hints to a single footer. Standalone cards, failures and expanded details retain their actions. Regressions require each completion key exactly once and no trailing separator. [80 columns](complete-80.png), [82 columns](complete-82.png). |
| MCP progress | Internal Nancy ordinals are labelled as two bounded attack passes around a Revision stage. Ruling states say Ruling. A request for two rounds never produces an Attack number above two. Public MCP docs and progress assertions use Stage started/finished. [Actual two-round MCP progress](mcp-progress.json). |

The first implementation was pushed as soon as focused checks for items 1–3 passed (`65b9548f`). Integration was fetched and merged again before the full gate (`a3a15aac88084c24bdaaec8bdea6d5c99b111729`).

The original ledger preamble came from the wrapper: saved follow-up assembly serialized the finding ledger into the PRD setup goal, and the document writer copied that goal before Overview. The model contract already requests structured document fields. Polish E removed that preamble; this pass removes the second interpolation of the overview. [The writer-generated saved PRD](saved-prd.md) is used in these reader captures.

The full gate at `3feaa55d` completed once: fmt passed, Clippy passed, **2,852 tests passed, 20 failed, 14 ignored** across 390 suite results, with exit 101. [Every suite result](workspace-gate.json) is retained. Subsequent focused fixes and checks are recorded below; this is not a claim that the full workspace gate passed.


Focused verification after the fixes:

- PRD export: 8/8, including one overview, no JSON/UUID/comment in the opening, readable risks and collapsed evidence. Saved artifact CLI coverage: 21/21, including a Markdown title for every result kind.
- Final TUI fixes: 127/127 across eight targets. In particular, `help_coverage` is 46/46, `dead_end` is 23/23 and `palette_safety` is 14/14. The footer tests cover 80 and 82 columns, export scopes, unique controls, no dangling separator and back-to-live guidance while scrolled.
- MCP stage unit regression: 1/1. Real offline stdio request with `rounds: 2`: 1/1, including bounded stage names and no old Round wording. The captured progress messages are linked above.
- Paid scan consent PTY: 1/1, preserving renewed consent before a paid retry and free-only default selections.
- Final workspace fmt check and Clippy over all targets with warnings denied: passed.

The broader onramp state test gets past the corrected consent page, then still fails because the 80-column picker omits `r Retry scan`. Other unresolved full-gate failures include macOS implicit/allowed-root path handling, budget/refusal and stopped-tournament snapshots, MCP context-refusal classification, picker hidden-count expectations, the contest watchdog, message selection/copy and three chain-follow-up expectations. Those assertions and unrelated snapshots were retained. Price-confirmation tests now require an explicit PRD quote request and `quote_pending`, preserving the prohibition on starting paid work. UI snapshots were updated only for the requested locator and consolidated-footer presentation; theme cache equality compares frames with the same picker width.


The final normal snapshot/contract check passes saved-result tests (19/19), terminal states (30/30), startup screens (2/2), and composed screens (3/3). Chain tests remain 10 passed / 3 failed on the same quote/fresh-follow-up expectations listed in the full gate.

A fresh offline 80×24 pseudo-terminal handoff was also recorded and inspected: [before Save](wizard-before-save-80x24.png), [saved notice inside the app](wizard-saved-notice-80x24.png), [room](wizard-room-handoff-80x24.png). Across 86 captured frames there was **one alternate-screen entry and zero normal-screen exits during the handoff**. [Measurements](handoff.json). The fixture uses a temporary home and a synthetic credential, never a real provider.

Reproduce the writer/reader evidence with `POLISH_E_CAPTURE` on the core PRD export test, then `POLISH_F_CAPTURE` and `POLISH_F_PRD` on TUI `polish_f`; rasterize with `scripts/polish-f-captures.py`. Set `POLISH_F_CAPTURE` on the MCP stdio regression for the actual stage transcript. The handoff uses `scripts/polish-e/capture.py` against the dedicated target's squad and mock_openrouter binaries (Pillow and pyte).


The dedicated target directory was removed after all builds, checks and captures finished: **51.64 GiB allocated target data removed**, with **51.30 GiB more disk available** immediately after deletion. The temporary capture virtual environment was removed too. [Cleanup measurements](cleanup.json). No service was stopped.

Outcome: **unverified**. All six requested product fixes have focused evidence; the workspace gate remains failed.
