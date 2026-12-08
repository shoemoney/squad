# Remaining shared handoffs

Rechecked against the round-nine integration on 2026-12-03. These are substantial remaining controller/export tasks, distinct from automated validation failures. The round-nine baseline scored7.2/10 on03885b3e; the owner requires9 and will run the real-model and independent review against the final frozen candidate.

| Remaining work | Source | Impact |
|---|---|---|
| Interactive plain controller | `crates/squad-cli/src/main.rs`, `crates/squad-tui/src/plain.rs` | CLI explicitly refuses plain interactive menus; the linear renderer is not wired to a complete flow. |
| Typed partial evidence summaries | `crates/squad-core/src/export/result.rs` | Accepted typed artifacts now survive the export/save boundary, including Forecast frames. The partial composer remains generic; mode-specific partial summaries, including Nancy, are still a handoff. |
| Standalone pasted-plan Grill admission and picker | `crates/squad-tui/src/guided.rs`, `crates/squad-protocol/src/parser/parser.rs`, `crates/squad-tui/src/widgets/pick.rs` | Guided Grill follows question-first generation; picking still requires typed names rather than a selected actionable row. |
| Ordinary reader and explicit evidence view | `crates/squad-tui/src/ui.rs`, `crates/squad-tui/src/markdown.rs` | Reader bounds, navigation, HTML sections and table styles are repaired. It still receives the entire saved document rather than a separately selected evidence view. |
| Crosscheck typed geometry and acceptance | `crates/squad-tui/src/composed.rs`, `crates/squad-tui/src/widgets/crosscheck.rs` | Mouse geometry parses rendered IDs and acceptance requires identifiers; hiding them alone would break interaction. |
| Debug/Readback human-choice controller | `crates/squad-tui/src/widgets/human_step.rs`, `crates/squad-tui/src/app.rs` | Human pauses still show commands without a selected actionable choice; empty Enter can reach submission. |
| Typed converged Readback document | `crates/squad-core/src/export/result.rs` | A missing preamble still routes converged reports to generic report/history fallback. |

Already repaired shared handoffs include Read-first defaults and mode trails, empty Enter while provider work runs, Census pause instructions, readable Rank explanations, cancellation wording, full error details and folded-action focus restoration. The newly found Crosscheck hint reversal is repaired separately: both rendered guidance and admitted typed fields now agree on plan, separator, goal. No worker report's historical failure is automatically counted as a current failure.

Round-nine repairs additionally cover public Probe names and bounded labels, title-first/failed-member saved output, explicit theme pairs, plain-mode limitation guidance, setup/empty-state recovery and paid native-PRD admission. These checks do not certify the remaining interaction handoffs or native Terminal profile rendering. The broader no-panic audit also retains1465 pending classifications; it is not an exhaustive certification.
