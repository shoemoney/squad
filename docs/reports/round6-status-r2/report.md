# Round-six round-two verification

Result-menu option lists and widgets/menu.rs are unchanged. Only result headline/summary generation in now_what.rs is edited.

## Earlier full-gate failures

All twelve earlier failing targets were traced to this branch's changes; no failure is being claimed as a base-branch failure, so no base-only exemption is requested.

| Target | Cause and correction |
|---|---|
| squad-cli pty canonical audit | Quote preview overlapped compact status; moved into transcript. Focus actions were clipped after preview; moved before preview. Canonical PTY subsequently passed. |
| free_room_wording | Presence-only snapshot activity count lost; restored. Unknown cost was hidden; concise unknown-cost summary and F7 definitions restored. |
| grill_runtime | Intended paid-control text changed; assertion now checks selected Cancel and literal Y approval. |
| m4a_audit | Same control expectation; expanded-input/debug snapshots now measure the compact row. |
| m4a_conversation_audit | Same intended paid-control expectation. |
| m4b_debate_audit | Same intended paid-control expectation. |
| render_budget | Static layout snapshot expected the old permanent notice rows; regenerated. |
| room_ux | Lost escape hints restored; full long recovery text verified behind F7. |
| snapshots | Completion popup boundaries moved with compact notices; regenerated. |
| typeahead | Sending/rejection summary text was hidden; restored. Popup snapshots updated. |
| ui_composed | Old stop-arm wording and old layout snapshots updated. |
| ux_r5_polish | Old confirmation wording updated. |

The initial failed gate and corrective focused results remain in ../round6-status/. None of these failures is dismissed as flaky or fixed by increasing a timeout.

## Implementation

- Voting uses the committed peer ballot count and the running vote attempt's elapsed time/allowance in one row. Each attempt clock remains separate from accounting.
- F7 status details wrap and scroll with arrows, PgUp/PgDn, Home/End; the frame advertises the scroll keys and F7/Esc/q close. End clamps to the final wrapped row. A regression reaches LAST DETAIL beyond one hundred repeated long notices, then returns Home.
- Failed-result headline and recovery derive transport causes from restored work errors: rejected key, gateway timeout, dropped connection. A 401 directs key repair, not unchanged retry. Internal codes remain in diagnostic data. Invalid verdict fallback uses a plain-language explanation.
- Dark quiet text is explicit #91959d (6.14:1 against #10141c). Mono quiet text uses terminal foreground with italic distinction and no DIM (15.14:1 under the supplied defaults). Verdict quiet labels use the same readable rule. See contrast.md.

Contrast table regenerated with the review branch script; its local, uncommitted mono calculation was adjusted because the source now emits italic rather than DIM. The script itself is not part of this change. RGB/default-terminal assumptions remain explicit; this is not a claim about arbitrary user terminal colours.

## Native-terminal evidence

All fourteen captures reached and were opened/inspected. Each run uses the existing private xterm/tmux harness, fresh synthetic HOME and loopback provider. No real provider calls or credentials.

| Item | 80×24 | 140×42 |
|---|---|---|
| Voting count + clock | [voting](80x24-dark-voting.png) | [voting](140x42-dark-voting.png) |
| F7 wrapping/scrolling | [top](80x24-dark-details-top.png), [End](80x24-dark-details-end.png) | [top](140x42-dark-details-top.png), [End](140x42-dark-details-end.png) |
| 401 headline/key repair | [401](80x24-dark-cause-401.png) | [401](140x42-dark-cause-401.png) |
| 504 headline/recovery | [504](80x24-dark-cause-504.png) | [504](140x42-dark-cause-504.png) |
| Dropped connection | [drop](80x24-dark-cause-drop.png) | [drop](140x42-dark-cause-drop.png) |
| Readable mono quiet text | [mono](80x24-mono-mono-quiet.png) | [mono](140x42-mono-mono-quiet.png) |

At 140×42 the entire F7 diagnostic fits, so End appropriately remains at the top. At 80×24 End reaches the last provider limits and exit line. Failure screenshots intentionally still show the other worker's unmodified option lists, including unchanged Retry and broad Save recovery. The new cause-specific summary above them is this worker's scope.

One initial capture exposed that peer progress is prepared on a display clone. The live status now folds that same committed-event projection, and case-owned work resolves through CaseOpened to its contest. An earlier gate was stopped to avoid validating the superseded projection; the final gate below is authoritative.

The broader TUI run found two additional intended-style expectations: legacy_theme_snapshot required the historical DIM cells, and theme_render required an unfocused label to carry DIM. Both expectations now require the readable quiet style. The legacy snapshot still compares every cell across all twelve mode/colour-depth combinations. Inspecting that diff also exposed overlay backdrop DIM being reapplied to text; backdrop text now uses the readable muted colour/italic style without DIM. The focused legacy/theme/new-status/overlay checks passed after regeneration. No test was disabled or deadline increased.

Final captures were refreshed on code `e41fc9a8`, with explicit waits for the published allowance and rendered F7 scroll controls. All fourteen refreshed PNGs were opened and inspected. Contrast/overlay focused recheck: 22 passed, zero failed. The broader TUI run before the two intended-style snapshot updates passed every other target; the final workspace gate below runs without update flags.

## Final result

All five assigned round-two items are fixed in this branch. The exact requested gate completed with exit **0** on the final code:

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo test --workspace --no-fail-fast`: **2,788 passed, 0 failed, 15 ignored**, summed from 383 Cargo summaries.
- Required suites: help_coverage **46/0**, dead_end **22/0**, palette_safety **14/0**. New round6_status **4/0**. Canonical CLI PTY audit passed in this same full gate.

No failure remains to classify as a base-branch defect, and no base-failure exemption is claimed. Earlier failures and expectation changes are audited above. No tests were skipped beyond the suite's existing ignored tests; no thresholds or deadlines were relaxed.

Contrast results: dark Dim and Disabled **6.14:1**; mono Dim and Disabled **15.14:1**, under the table's stated terminal defaults. Every measured role passes its threshold. All fourteen final PNGs were visually inspected; the synchronized capture driver checks visible controls before taking the scroll captures.

Open outside this worker's scope: failure/result option defaults, save-option gating and option-list wording remain with their assigned owner. They are visible in the evidence and were not changed here. Physical terminal defaults, native macOS and screen-reader behavior were not tested.

Cleanup: `CARGO_TARGET_DIR=/data/cache/targets/round6 cargo clean` succeeded, removing 16,473 files / 192.6 GiB. The fetched contrast script and temporary snapshot generator were removed. Wiki lint passed and durable implementation/evidence notes were committed and pushed.

verified
