# Application issues retained in the pre-polish-f rehearsal

These are visible in the application source snapshots, before camera windows are applied. The final round will use a fresh integrated build.

| Issue | Evidence |
|---|---|
| Result header repeats the internal cache path after the basename. | [PRD first page](chain/marks/prd-title.png); [tournament reader](hero/steps/entry-and-scores.png) |
| Overview paragraph is duplicated immediately below the title. | [Actual saved PRD](chain/saved-report.md); [first page](chain/marks/prd-title.png) |
| Funded-account consent leads with a paid estimate even when choosing the free scan. No paid calls were made. | [Consent](first-run/steps/free-scan.png) |
| Theme picker clips the room behind its overlay instead of rewrapping it. | [Light preview](themes/steps/light.png) |
| Room finding heading retains raw Markdown hashes. | [Expert action result](expert/steps/attack-result.png) |
| Follow-up menu has two hint rows. | [Guided controls](expert/steps/guided.png) |
| MCP progress calls internal stages “Round”, while the request specifies two revision rounds. | [Original notifications](mcp/mcp-progress.jsonl); [progress](mcp/steps/progress.png) |

The picker reports zero proven models in this fresh profile. This is shown as it is, not treated as a proven-first demonstration. The fixed 80-column minimum is honored.
