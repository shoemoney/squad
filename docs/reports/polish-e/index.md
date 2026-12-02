# v0.8.0 polish E evidence

All captures are 80×24. Reader and theme images render the actual Ratatui TestBackend cells; the input is the PRD written by the core document and saved-result writers, and a populated Negative Nancy session. The wizard images come from a real macOS pseudo-terminal running the CLI against the loopback `wizard-free` fixture with a synthetic credential in a temporary home. No real provider is contacted. PNGs were opened and inspected.

| Item | Capture | Verification |
|---|---|---|
| PRD writer | [Saved PRD](saved-prd.md), [reader](saved-prd-reader-80x24.png) | Title and summary precede Overview, Requirements and Definition of done; first 20 lines contain no JSON object, UUID or HTML comment. Risks appear after the deliverable. |
| Reader and paths | [Reader](saved-prd-reader-80x24.png) | One-line home-relative locator with middle shortening, full filename, and title on the first content row. Legacy HTML comments are hidden. |
| Theme preview | [Dracula](theme-dracula-80x24.png), [GitHub Light](theme-github-light-80x24.png), [Mono](theme-mono-80x24.png) | Actual Down-key events change the theme; populated transcript, roster and input/status rows remain visible. Esc restores the previous theme. Existing tests cover Enter persistence. |
| Wizard handoff | [Before Save](wizard-before-save-80x24.png), [saved notice](wizard-saved-notice-80x24.png), [room](wizard-room-handoff-80x24.png), [transition measurements](handoff.json) | One alternate-screen entry; zero normal-screen exits between Save and the room. The saved notice is inside startup. |

The ledger originated in the wrapper: follow-up source assembly serialized findings into the PRD setup goal, and `render_document` copied the complete goal into **End result** before Overview. The model contracts request structured document fields, not this preamble. The writer now uses the document title and overview, summarizes retained risk records once, and leaves the machine records in the full contest export. Saved-result provenance is collapsed at the end. Patch disposition tags remain in room evidence for subsequent follow-ups; their saved representation uses risk titles and handling. Negative Nancy saves the revised plan before deduplicated risks.

Reproduce the cell evidence by setting `POLISH_E_CAPTURE` for `bass_ackwards_prd_export`, then setting it plus `POLISH_E_PRD` for the TUI `polish_e` tests. `scripts/polish-e/capture.py --target <dedicated-target-dir> --out docs/reports/polish-e` renders those cell files and records the offline wizard handoff (Pillow and pyte required). `--render-only` only converts existing cell captures. The `.ansi` transition is retained; it contains no unmasked synthetic input.

Gate results and the final integration revision are recorded after the gate completes.
