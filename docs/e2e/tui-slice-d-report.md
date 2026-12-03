# Slice D remaining blockers

## Reproduced product defects

| Defect | Feature IDs | Reproduction and expected outcome |
|---|---|---|
| TUI-D-001 | tui-mode-debug-failure, tui-mode-trace-failure, tui-mode-census-failure | Start each mode with the rate-limit fixture, wait for the terminal Failed result and saved partial Markdown, restore the healthy fixture, then press Retry. The app still says “Wait for the saved result”; the test requires dispatch and a complete saved result opened to the reader end. |
| TUI-D-002 | tui-mode-bass_ackwards_prd-pause | Set PRD_HUMAN_REVIEW=1, run PRD, and press Enter at human review. The completed result is saved but awaiting_ack stays true and the result menu never returns. The test still requires a ready completed result. |

Both defects reproduce at 80x24 and 120x36. They account for **four expected-failure
feature rows**. Their named assertions remain in `tui_slice_d.py`; unexpected
assertions are reported as FAIL rather than accepted under these names.

## Coverage gaps

Three rows remain GAP: missing_key has no live caller; UseSummary and
WithoutSmallest have handlers but no menu constructor emits them. Their exact
reasons remain in the generated table; none is waived as a pass.

CancelledReply and OfflineMember now have actual failed-case producers: an
unauthorized standalone judge call and a server-failed standalone judge call.
Both show their specific recovery instructions in rendered help. Recovery
repairs the private fixture key or restores the provider, sends a healthy judge
question, follows up on the same sealed case, then saves a complete tournament
report and opens it to the reader end. Both journeys passed at both sizes in
`/tmp/squad-tui-live-recovery-controls-before-v2`.

The prior unresolved-model probe (TUI-D-004) was a coverage assumption, not a
product defect. Its failed attempts remain in earlier receipts and history. A
separate positive journey now asserts the actual startup refusal, model-check
help, no admitted work, clean quit, private model repair and saved/read result.

## Stronger terminal-failure evidence

Per-mode failure journeys now wait for the actual terminal Failed result and its
rendered error before recovery. They do not cancel a transient error into a
Stopped result. Fifteen modes pass this stronger failure/recovery path; Debug,
Trace and Census reproduce TUI-D-001. Tournament also passes at both sizes after
its entry/replay/judge failover attempts finish (about 67 seconds per complete
failure/recovery journey). Artifacts include the repaired report, reader end,
expected SQLite contest kind and integrity check.

The open expert-offer selection reset was fixed separately in 8d47d68a0, with a
deterministic refresh regression test and the actual help roundtrip passing at
both sizes. The complete merged suite is being rerun before the final report.

unverified
