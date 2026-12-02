# v0.8.0 polish G

The branch starts from the release integration branch and includes both chain-c and chain-d. After the focused fixes, integration was fetched and merged again (`9b8015b5`); the gate source is `31c237d7`. The Markdown fix was pushed early at `dffee112` so recordings could proceed.

| Item | Change | Evidence |
|---|---|---|
| Markdown | Reader uses a retained MarkdownRenderer and paints only visible cached rows in the current palette. Expanded and compact styled reports pass through that same parser/layout; severity colours survive wrapping. Saved files retain their Markdown. | [Reader 80](reader-80.png), [reader 82](reader-82.png), [expanded attack](expanded-attack-80.png). All 21 saved-artifact fixtures are rendered at 80/82 columns and checked for literal heading and bold markers. |
| Overlay status | Picker ends above outcome/notice rows. Other narrow modal overlays clear complete underlying rows before painting, avoiding half-lines at their edges. | [Live status](live-status-80.png); regression checks the entire cancellation hint and full-row coverage at 80/82 columns. |
| Rejected key | Editing the rejected key changes the message before validation starts; Enter performs the next check. | [Edited key at 80×24](edited-key-80.png); the offline PTY pastes a replacement, waits for the exact new message, then submits. |
| Risk attribution | Committed attack reports retain source-vector provenance. Patch and PRD ledger projections and the durable chain carry the matching attacker names. Known names appear once; unknown attribution is omitted. | [Readable risks](reader-risks-80.png); protocol regression checks alpha/beta and excludes unrelated attackers; writer regression checks known and unknown names. |
| Reader spacing | Markdown blocks use the shared parsed layout; raw source blank runs do not create a gap. | Reader captures and multiple-blank-block/cache regression. |

The screenshots use offline typed fixtures and actual Ratatui cells; no real provider was contacted. Reader, expanded attack and live-status captures were opened and inspected. The final rasterizer also retains bold and italic cell modifiers.

Focused checks passed before the full gate: all-mode saved artifacts 21/21; protocol saved follow-ups including provenance; terminal states; writer exports; and the rejected-key PTY. The full workspace gate completed once at `31c237d7`: fmt passed, Clippy passed, **2,898 tests passed, 4 failed, 14 ignored**. [Every suite result](gate.json) is retained. Failures were the MCP HTTP task/session connection, native debugging row colour, and two snapshot tests for the intentional Markdown/whole-row overlay presentation. The native colour regression was corrected without weakening its assertions. Five scoped snapshots were reviewed and updated for rendered headings/bullets and whole-row diagnostics coverage. Final focused retries and cleanup are recorded below. The fifth snapshot replaces a visible opening code fence with its language label.


Final focused verification:

- The MCP HTTP task/session test passes isolated, 1/1, with no assertion or timeout change. Its full-gate connection failure is retained in the gate record.
- Debugging view colour tests pass 3/3; eliminated causes remain muted and live causes remain distinct. Diagnostics audit and Nancy view tests pass normally against the reviewed snapshots.
- Markdown integration, polish E/G, and expanded attack checks pass after replacing fence delimiters with language labels and removing HTML wrapper syntax. Multi-line comments cannot leak a tail; inner HTML text, comparison operators and fenced HTML/code comments remain intact. Saved files retain Markdown, and fence-copy tests retain original code.
- The rejected-key PTY passes at exactly 80×24. Final captures preserve actual cell modifiers; the key frame comes from the captured PTY ANSI stream.
- The last workspace fmt check and all-target Clippy run with `-D warnings` pass. [Focused results](focused.json).

Reproduce with `POLISH_G_CAPTURE` for TUI polish G and the attack view test; `POLISH_F_CAPTURE` plus `POLISH_F_PRD` for the writer-generated PRD reader. The core export fixture emits that PRD with `POLISH_E_CAPTURE`. The rejected-key PTY writes its ANSI/text frame with `SQUAD_ONRAMP_EVIDENCE`. Rasterize using `scripts/polish-g-captures.py` (Pillow, plus pyte for the PTY frame).

The full workspace suite was run once. Its four failures were corrected or passed isolated as described above; it was not rerun on the final source. Overall outcome remains **unverified**, rather than claiming a green full gate.


The last Markdown integration run passes 16/16, including code copying and nested-fence highlighting. Final polish G passes 5/5; polish E passes 4/4; debugging view passes 3/3; expanded attack checks pass 5/5. A final shared-renderer test also guards readable text around HTML attributes and `<`/`>` comparison operators, so hiding wrappers does not delete content. Reader comments are handled in the shared parser rather than a separate view-specific filter.


Cleanup completed after all checks: **50.88 GiB of allocated target data removed**, with **51.53 GiB more disk available** immediately afterward. The temporary capture environment was removed too. No service was stopped. [Measurements](cleanup.json).
