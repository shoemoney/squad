# Remaining shared handoffs

Static source review of the all-lane union on 2026-12-02. These are substantial controller/export tasks, not evidence that the final automated gate fails. Successful offline tests do not establish complete visual or interactive acceptance. The complete design-review score has not been supplied.

| Remaining work | Source | Impact |
|---|---|---|
| Interactive plain controller | `crates/squad-cli/src/main.rs`, `crates/squad-tui/src/plain.rs` | CLI explicitly refuses plain interactive menus; the linear renderer is not wired to a complete flow. |
| Typed partial evidence summaries | `crates/squad-core/src/export/result.rs` | Partial results bypass mode writers; Nancy can retain generic artifact/JSON presentation. |
| Standalone pasted-plan Grill admission and picker | `crates/squad-tui/src/guided.rs`, `crates/squad-protocol/src/parser/parser.rs`, `crates/squad-tui/src/widgets/pick.rs` | Guided Grill follows question-first generation; picking still requires typed names rather than a selected actionable row. |
| Ordinary reader and explicit evidence view | `crates/squad-tui/src/ui.rs`, `crates/squad-tui/src/markdown.rs` | Reader receives the entire saved document; comment removal does not collapse provenance details or supply an evidence action. |
| Typed Probe saved results | `crates/squad-core/src/export/result.rs` | Saved tree copies audit sections rather than resolving explanation/check identities against frozen material. |
| Crosscheck typed geometry and acceptance | `crates/squad-tui/src/composed.rs`, `crates/squad-tui/src/widgets/crosscheck.rs` | Mouse geometry parses rendered IDs and acceptance requires identifiers; hiding them alone would break interaction. |
| Debug/Readback human-choice controller | `crates/squad-tui/src/widgets/human_step.rs`, `crates/squad-tui/src/app.rs` | Human pauses still show commands without a selected actionable choice; empty Enter can reach submission. |
| Typed converged Readback document | `crates/squad-core/src/export/result.rs` | A missing preamble still routes converged reports to generic report/history fallback. |

Already repaired shared handoffs include Read-first defaults and mode trails, empty Enter while provider work runs, Census pause instructions, readable Rank explanations, cancellation wording, full error details and folded-action focus restoration. The newly found Crosscheck hint reversal is repaired separately: both rendered guidance and admitted typed fields now agree on plan, separator, goal. No worker report's historical failure is automatically counted as a current failure.
