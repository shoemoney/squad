# TUI coverage slice C

## Expected failures still blocking release

All four failures reproduce at **80×24 and 120×36**. They remain executable assertions, not skipped tests. The driver accepts only each named defect's specific assertion as XFAIL; setup or fixture failures remain FAIL.

| Defect | Inventory row | Observed behavior |
|---|---|---|
| TUI-C-001 | `tui-help-case` | A completed tournament commits case cards, but transcript focus cannot select them. F1 cannot reach their Case topic. `app.rs::selectable_records` excludes case events. |
| TUI-C-002 | `tui-help-reports` | Generic contest report cards have no selectable live record, including after the tested resume. Their Reports topic cannot be reached from the card. The live report projection in `session.rs` handles the four specialized report kinds instead. |
| TUI-C-003 | `tui-help-patch-running` | While a saved Patch request is held at the offline provider, F1 opens Room composer instead of Patch progress. `help/mod.rs::patch_running` does not recognize that live work. |
| TUI-C-004 | `tui-binding-global-x-stop` | A visible streaming reply cannot receive arrow focus. Up selects the user message; x leaves the reply running and no cancelled work row is committed. Running reply cards are absent from the selectable record projection. |

These need changes to focus/record projection or Patch lifecycle routing. They were not changed speculatively in this coverage slice.

**2026-12-03 release update:** Transcript selection includes eligible case events. F1 can identify an in-flight reply from a saved Patch action and open Patch progress.

## Scope and result

The original slice contains **93 GAP rows: 46 help topics and 47 bindings**. Final evidence proves **84 rows**, retains **4 XFAIL rows**, and identifies **5 reference-only exceptions**. Nothing outside the slice receives a new journey mapping.

The final post-merge run executed 80 journeys in **239.495 seconds**: 72 PASS and 8 XFAIL. It exited 1 because expected failures remain; there were **no unexpected failures**. Every executable slice row ran at both geometries. Assertions include exact restored drafts and selections, visible key effects, saved files, database changes, and synthetic clipboard-request contents. The ready-roster fixture deterministically starts with a ready model outside the proven defaults and zero selections.

The built candidate's Rust source is `b6270a150ae1826cbf19c184fdfd444ceb07edc7`; the final driver is in `8186e4e`. The branch merged `origin/release-1.0.0` at `2ba7d61870950151927dd6108ac7de76f586b9fc`. A full slice run also completed before that merge.

[Machine-readable slice evidence](tui-slice-c-results.json) records all 93 row dispositions, executed geometries, journey results, candidate/fixture/driver hashes, and workspace-gate reruns. The 2026-12-03 run stored raw PTY frames, ANSI, recordings, structural journals and private synthetic stores in `/tmp/squad-slice-c-release-final/`. No private settings or databases are committed.

## Product defects fixed

- **Cost confirmation q:** help advertised Cancel, but the handler did not accept q. Bare q now cancels, restores the submitted draft, and produces no result. The journey presses q and checks the rendered draft and files at both sizes.
- **Setup u:** Use ready models could dismiss the low-ready choice with zero selections when the ready model was outside the proven defaults. It now selects the eligible ready roster. A mixed readiness fixture exercises this exact state and verifies the checked rows at both sizes.
- **Accounting help wording:** release integration changed the reservation wording while an existing check required “reserved money.” The help now says “pending is reserved money”; the unchanged accounting-help check passes.

## Reference-only exceptions

These remain NOT_RUN in the machine report and are not counted as passing evidence. The row mapping contains the code rationale for merger review.

- `tui-help-guided-menus`: the general reference is routed to the specific visible guided screen by [surface_context](../../crates/squad-tui/src/help/mod.rs).
- `tui-help-guided-material`: [mode_input_context](../../crates/squad-tui/src/help/mod.rs) routes every registered mode to its own topic; this is an unknown-mode fallback.
- `tui-help-missingkey`: the [key-entry handler](../../crates/squad-cli/src/wizard.rs) uses WizardKey for missing configuration; the MissingKey topic has no independent live origin.
- `tui-help-roomlocked`: the [context registry](../../crates/squad-tui/src/help/mod.rs) defines this reference page, while [live help selection](../../crates/squad-tui/src/app.rs) has no RoomLocked origin.
- `tui-help-retry`: [live help selection](../../crates/squad-tui/src/app.rs) routes failed replies to Error context. Retry is an explicitly addressable reference page, not a separate screen.

## Integration and gate

Journeys live in `scripts/e2e/tui_slice_c.py`, registered by one line in the shared runner. `tui_inventory.py` now loads flat `tui_slice_*.json` row mappings; this slice owns `scripts/e2e/tui_slice_c.json`. The feature table was edited by row, not regenerated wholesale. Release integration also reconciled moved source references, the source lock, and one renamed help label; outside-slice mappings were preserved.

**The full gate exited 101.** Formatting and workspace Clippy with warnings denied passed. All 56 existing PTY tests passed. Workspace tests had 12 failed cases: 11 existing 15-second timeouts and one accounting-help wording assertion.

Every failed case was rerun individually with its original deadline:

| Target | Failed in full run | Passed alone | Still failed alone |
|---|---:|---:|---:|
| `squad-core --test provider_rejections` | 1 | 0 | 1 |
| `squad-core --test tournament_workflows` | 3 | 3 | 0 |
| `squad-core --test tune_workflows` | 7 | 7 | 0 |
| `squad-tui --test ux_r5_findings` | 1 | 0 | 1 before the wording fix |

The remaining core failure is `hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection`: it still timed out after 15 seconds alone. It is unresolved; no test or deadline was changed. The evidence JSON lists every rerun's exact name, command, duration, result, log path and hash.

After the small accounting wording fix, the unchanged accounting assertion passed alone, both inventory/staleness tests passed, formatting passed, and the complete slice was rebuilt and rerun with the results above. The full workspace gate was not repeated after that wording fix. On 2026-12-03 the gate wrote its log to `/tmp/squad-slice-c-gate.log` and its isolated rerun results to `/tmp/squad-slice-c-isolated-reruns.json`.

The gate used the requested environment-unset command, `CARGO_BUILD_JOBS=6`, and `/Users/shoemoney/squad-targets/e2e-tui-c`, with one build at a time.

Removed the dedicated target directory and verified it no longer exists. Raw evidence remains outside Git. No shared service was stopped.

unverified
