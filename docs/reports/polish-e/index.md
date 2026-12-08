# v0.8.0 polish E evidence

All captures are 80×24. Reader and theme images render the actual Ratatui TestBackend cells; the input is the PRD written by the core document and saved-result writers, and a populated Negative Nancy session. The wizard images come from a real macOS pseudo-terminal running the CLI against the loopback `wizard-free` fixture with a synthetic credential in a temporary home. No real provider is contacted. PNGs were opened and inspected.

| Item | Capture | Verification |
|---|---|---|
| PRD writer | [Saved PRD](saved-prd.md), [reader](saved-prd-reader-80x24.png), [long filename](saved-prd-long-filename-80x24.png) | Title and summary precede Overview, Requirements and Definition of done; first 20 lines contain no JSON object, UUID or HTML comment. Risks appear after the deliverable. |
| Reader and paths | [Reader](saved-prd-reader-80x24.png) | One-line home-relative locator with separate width budgets for the filename and path, middle shortening for long names, and title on the first content row. Legacy HTML comments are hidden. |
| Theme preview | [Dracula](theme-dracula-80x24.png), [GitHub Light](theme-github-light-80x24.png), [Mono](theme-mono-80x24.png) | Actual Down-key events change the theme; populated transcript, roster and input/status rows remain visible. Esc restores the previous theme. Existing tests cover Enter persistence. |
| Wizard handoff | [Before Save](wizard-before-save-80x24.png), [saved notice](wizard-saved-notice-80x24.png), [room](wizard-room-handoff-80x24.png), [transition measurements](handoff.json) | One alternate-screen entry; zero normal-screen exits between Save and the room. The saved notice is inside startup. |

The ledger originated in the wrapper: follow-up source assembly serialized findings into the PRD setup goal, and `render_document` copied the complete goal into **End result** before Overview. The model contracts request structured document fields, not this preamble. The writer now uses the document title and overview, summarizes retained risk records once, and leaves the exact source request and machine ledger in the full contest export. The saved-result renderer also cleans the metadata preamble when re-saving older committed PRDs. Saved-result provenance is collapsed at the end. Patch disposition tags remain in room evidence for subsequent follow-ups; their saved representation uses risk titles and handling. Negative Nancy saves the revised plan before deduplicated risks.

Reproduce the cell evidence by setting `POLISH_E_CAPTURE` for `bass_ackwards_prd_export`, then setting it plus `POLISH_E_PRD` for the TUI `polish_e` tests. `scripts/polish-e/capture.py --target <dedicated-target-dir> --out docs/reports/polish-e` renders those cell files and records the offline wizard handoff (Pillow and pyte required). `--render-only` only converts existing cell captures. The `.ansi` transition is retained; it contains no unmasked synthetic input.

## Validation

Merged `origin/integration/v0.8.0-rc1` at `2ad6324d99f11d88f4d4ae760d382fcdc21ca855` before the full gate. The workspace test invocation ran once at `1f85c55ec41f5c829175eaf3d71216faffafb1cc`: **2,837 passed, 9 failed, 13 ignored across 389 suites**, exit 101. [Full log](gate-workspace.log), [machine-readable result](verification.json).

The first gate attempt stopped at Clippy before tests: the new comment helper was after a test module, and an existing PRD test indexed a range loop. Both lints were corrected without suppressions or changing assertions. [Initial log](gate-initial-clippy.log). Final formatting and workspace Clippy across all targets with warnings denied pass: [final lint log](final-lint.log).

After the workspace run, the long-filename header got separate width budgets, full-evidence PRD exports explicitly retained the exact source request, partial PRD machine records were separated into the collapsed appendix, and re-saving a legacy PRD learned to omit its old serialized preamble. The old absolute-path expectation in `terminal_states` was replaced with assertions for one line, middle shortening, the recognizable prefix and `.md` suffix, and bounded width. Final focused checks passed **178 tests**: [core: 21](focused-core.log), [TUI: 136](focused-tui.log), [saved artifacts: 21](focused-saved-artifacts.log). Required checks passed both in the workspace run and final focused checks: `dead_end` **23/23**, `help_coverage` **46/46**, `palette_safety` **14/14**.

Six workspace failures came from unchanged MCP code/tests comparing macOS `/var/...` spelling with canonical `/private/var/...` paths. With canonical `TMPDIR=/private/tmp`, the same assertions pass: [MCP unit tests: 5/5](recheck-mcp-unit-canonical-tmp.log), [MCP integration: 30/30](recheck-mcp-canonical-tmp.log). No MCP implementation or assertion was changed. The signal test passed in isolation with its original deadline: [1/1](recheck-signal.log).

**Still failing:** `resolution::tests::refused_connection_is_proven_unsent_and_releases_hold` returns `Deadline` instead of `RequestNotSent`, including in an isolated recheck. [Failure log](recheck-connection-refusal.log). The implementation and strict assertion are unchanged. The overall gate remains **unverified**; the successful focused checks are not represented as a clean full-workspace gate.

The final binary was rebuilt before refreshing the real pseudo-terminal captures. No real provider was called, and existing model servers and CI services were left running.

The dedicated `~/squad-targets/polish-e` directory was removed after all checks and captures: **50.77 GiB** of allocated build files removed. Observed available space increased **49.03 GiB** during deletion.
