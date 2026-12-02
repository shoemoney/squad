# Candidate fixes checked in the unchanged source footage

Candidate b61e2dde contains polish-f 21763480. The application was rebuilt once after the ancestry check passed. These conclusions come from the source frames and video, not from branch names or test results.

| Requested fix | Observed result | Frame |
|---|---|---|
| Reader header shows filename without cache path | Fixed; readable filename and session-folder hint | [PRD reader](chain/marks/prd-title.png) |
| Saved PRD starts with title, single Overview, no ledger | Fixed in both file and reader | [Reader](chain/marks/prd-title.png), [saved file](chain/saved-report.md) |
| Consent leads with Free scan: $0.00 | Fixed; paid scan is a separate optional choice | [Consent](first-run/steps/free-scan.png) |
| Theme preview re-wraps the live room | Transcript fixed; wait-status row still covered by picker | [Live preview](themes/marks/everforest.png) |
| No raw Markdown headings in status/result rows | Still wrong in expanded attack transcript | [Raw heading](expert/steps/attack-result.png) |
| One completion control hint row | Completed attack has one command strip; guided mode adds a mode notice | [Completed attack](expert/steps/attack-result.png) |
| MCP progress wording reflects requested rounds | Fixed: Attack 1 of 2, Attack 2 of 2, Revision | [Raw events](mcp/mcp-progress.jsonl), [contact](mcp/contact.png) |

Earlier fixes remain visible: no UUID in the room header, no ledger or HTML comment before the PRD, complete expert strip, full menu rows, unwrapped picker footer, live room beside the theme picker, and no shell between wizard and room. The two remaining defects are detailed in [product-bugs.md](product-bugs.md). Markdown syntax in the actual Markdown report/PRD reader is distinct from the raw-heading defect in the room transcript.
