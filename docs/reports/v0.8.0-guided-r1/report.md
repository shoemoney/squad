# Guided result review fixes

Branch `fix/v0.8.0-guided-r1`; includes `origin/integration/v0.8.0-merged` through `5dbf713e`. No main push or tag.

| Item | Implementation | Capture |
|---|---|---|
| 1. Outcome honesty | Fixed | [80x24-dark-23-guided-nancy-result.png](captures/80x24-dark-23-guided-nancy-result.png) |
| 2. Action parity | Fixed | [140x42-dark-23-expert-nancy-result.png](captures/140x42-dark-23-expert-nancy-result.png) |
| 3. Suggested path and selection | Fixed | [80x24-dark-23-guided-attack-result.png](captures/80x24-dark-23-guided-attack-result.png) |
| 4. Esc/q destinations | Fixed | [80x24-dark-23-expert-tournament-result.png](captures/80x24-dark-23-expert-tournament-result.png) |
| 5. Plain words and revision labels | Fixed | [80x24-dark-24-expert-prd-result.png](captures/80x24-dark-24-expert-prd-result.png) |
| 6. Keep guidance default | Fixed | [80x24-dark-21-guided-offer.png](captures/80x24-dark-21-guided-offer.png) |
| 7. Single expert result layout | Fixed | [140x42-dark-23-expert-nancy-result.png](captures/140x42-dark-23-expert-nancy-result.png) |
| 8. Finished state | Fixed | [80x24-dark-23-guided-tournament-result.png](captures/80x24-dark-23-guided-tournament-result.png) |

Descriptions expand into spare rows without removing choices. Local read/save/back actions explicitly say free. Failed saves preselect Save; failed replies and revisions preselect Retry. The local report reader supports scrolling and returns to the result menu; palette follow-ups replace it without approving work.

The action visibility test covers all 19 kinds, five terminal outcomes, both sizes and both forms. Real captures cover both sizes in dark/light/mono, with synthetic paid approval and failed/refused/cancelled/save-error cases in dark. Cancellation via N at admission is recorded by core as Stopped; the manifest names that fact. All provider traffic uses loopback fixtures.

The final log reports **2,789 passed, 0 failed, 15 ignored across 382 summaries**, ending with the final squad_tui documentation suite. Formatting and strict workspace Clippy completed successfully. However, the execution session returned 143 and did not preserve its final exit marker: the overall gate exit status is **unverified**, despite the complete passing test summaries. help_coverage, dead_end and palette_safety pass. **152/152 capture cases reached**, with **36/36 guided/expert result pairs sharing identical visible action keys**. Both sizes and dark/light/mono result screens were visually inspected. Some PNGs have isolated xterm paint gaps; their text and ANSI records retain all content. Capture fixtures and owned terminals were reaped. The dedicated Cargo target was cleaned; see clean.log. The earlier gate compilation was interrupted for the final expert label correction; no completed gate was claimed from it. No tests were weakened. The remaining validation limitation is the lost overall gate exit status.
