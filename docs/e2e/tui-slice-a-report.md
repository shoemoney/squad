# TUI hint slice A

Remaining product defects:

- **TUI-A-CASE-FOCUS:** `tui-hint-case-help` and `tui-hint-case-pagedown` remain XFAIL at both sizes. The journey completes Debate, attempts paging, and presses F1 while traversing the selectable records. Case context is unreachable: [selectable_records](../../crates/squad-tui/src/app.rs#L904) admits messages and reports, excluding `case.opened` and `case.ruling`. Repair needs decisions about record selection and quoting; the executable assertion remains.
- **TUI-A-GRID-COMPLETE:** `tui-hint-grid-grid` remains XFAIL at both sizes. After completing Crosscheck, the journey opens Grid help, closes it, and presses F5. The completed report does not change. The [handler](../../crates/squad-tui/src/app.rs#L2301) changes `collapsed_cells`, while [completed rendering](../../crates/squad-tui/src/composed.rs#L803) uses a report with a different expansion flag. This needs a rendering change; the executable assertion remains.

The original slice has **66 GAP rows: 61 proven at both 80x24 and 120x36, 3 expected failures, and 2 retired entries**. `tui-hint-missingkey-help` and `tui-hint-missingkey-quit` are retired: [the old screen](../../crates/squad-tui/src/screens.rs#L23) has only renderer-test callers; [the production CLI](../../crates/squad-cli/src/main.rs#L359) enters setup when a key is missing. No test was invented for that screen.

Fixed two product defects. Credits help now labels q as returning to recovery options, matching its handler. Actions now permits its advertised Space and Ctrl+Y keys through the read-only guard. Its journey changes two selections to one, checks clipboard OSC 52 bytes against the saved message, attaches a quote and verifies the persisted quote, cancels export without creating a file, then exports and checks the Markdown contents.

The final complete run took **344.520 seconds**, with **52 PASS and 4 XFAIL journeys** across both geometries. Every mode/report paging assertion compares numbered content in the transcript body; footer/timer changes cannot satisfy it. Other coverage presses the actual help, focus, completion, diagnostics, admission approval/cancellation, follow-up, recovery, setup cancellation, human-step, details and model-check keys. Cancellation also checks that no work, final messages or report files were created. [The mapping](../../scripts/e2e/tui_slice_a.json) contains only this slice's rows; [the module](../../scripts/e2e/tui_slice_a.py) registers with one shared-runner import.

Merged `origin/release-1.0.0` at `2ba7d61870950151927dd6108ac7de76f586b9fc`, rebuilt, and reran the slice. The initial pre-merge run completed in 384.518 seconds (52 PASS, four XFAIL journeys); Those historical assertions were later strengthened; the final run above supplies current proof. [The proof JSON](tui-slice-a-results.json) records all 66 row outcomes, both sizes, source revision, candidate/fixture/driver/mapping hashes, exact journey outcomes and raw-evidence location. Raw final evidence is in `/tmp/squad-e2e-a-final-complete`; private settings, databases and exports are not committed. All provider traffic uses the offline fixture through loopback.

The requested full workspace gate completed with exit 101: fmt and Clippy passed; eight tests failed. Every failure was rerun alone without changing tests or deadlines. Two passed alone: `wizard_paid_scan_needs_consent_and_defaults_to_free_seats` and `peer_tied_judge_unavailable_uses_roster_and_records_rule`. Six persisted:

| Target/test | Isolated result |
|---|---|
| mcp / modes_grill_preserves_native_ten_round_limit | 10-second tools/call timeout |
| mcp / conformance_http_every_direct_tool_schema_validity_and_refusals | 5-second HTTP body timeout |
| provider_rejections / hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection | 15-second completion timeout |
| now_what_workflows / realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts | 45-second follow-up timeout |
| e2e_inventory / every_interactive_source_change_requires_an_inventory_review | Merged inventory/source lock stale |
| ux_r5_findings / finding_5_accounting_routes_to_actual_budget_help | Assertion expects “reserved money”; merged help says “pending reserves money” |

The full gate preceded the final Actions fix. On the final source, fmt and workspace Clippy passed again, and all **116** tests in `app_shell`, `help_coverage`, and `palette_safety` passed. The exact gate command, isolated commands, durations and log hashes are in the proof JSON. Full gate log: `/tmp/squad-e2e-a-workspace-gate.log`; final focused log: `/tmp/squad-e2e-a-final-native.log`.

The merge left **24 source-lock entries stale**, plus shifted references outside this slice. Whole-table regeneration remains deferred to the merger as requested; only this slice's feature-table rows were updated. The shared runner still rejects staleness. The standalone command records that failure explicitly and claims no coverage outside this mapping:

```sh
uv run --with pyte==0.8.2 --with pillow==12.3.0 python scripts/e2e/tui_slice_a.py /path/to/squad --output /tmp/new-slice-run
```

Dedicated target directory removed: **True**. No shared service was stopped. Branch changes and evidence are pushed; no tags or force pushes.

unverified
