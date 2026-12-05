# Squad never-guess independent review 11

Keep the lane open for the compact Setup fallback. The root database diagnostic is restored, the clipped saved-paid Help action is corrected, and the 20×2 free-first screen shows its reported default and exit. The compact saved-paid screen still accepts a choice it does not show.

I fetched origin in `~/squad-review9/repo` and confirmed the branch tip at `9fcb522d581894cc795af1da8c0005a298ae2564`. I read review 10 in full first, then all 443 lines of `git diff a786e4179 9fcb522d5 -- crates` across seven files. This was a static review. The owner reports 817 CLI passes with 33 failures and 1,698 TUI passes with 44 failures. I did not run tests or builds. `docs/reports/v1.0.0-never-guess-billing-rc.md:11` at the tip.

The carried tables retain review 10's evidence at `a786e4179` unless a different revision is identified. Only seven CLI files changed under `crates`, so the earlier TUI, core, and store dispositions carry forward. The two sections after those tables cite `9fcb522d5`.

## Carried findings

| Review 8 row | Disposition and evidence |
|---|---|
| 1. Approval before display | **Closed fully for paid dispatch.** Receipt identity includes control state and affirmative dispatch requires a fresh quote. See the separate Enter mismatch below. `crates/squad-tui/src/app.rs:2939–2973`, `crates/squad-tui/src/paid_disclosure.rs:187–214`. |
| 2. Headless Question confirmation | **Closed fully.** The headless refusal precedes confirm construction. `crates/squad-cli/src/plan.rs:115–158`. |
| 3. Refresh after retirement | **Closed partly.** The swap is now atomic and validates the old row in the transaction. The fallback remains a state read, with a same-run guard when applying it. `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-tui/src/event_loop.rs:409–437`. |
| 4. Above-limit follow-up recommendation | **Closed fully.** Recommendation and Enter retain the reserve-based comparison. `crates/squad-tui/src/app.rs:943–944,1036–1063`, `crates/squad-tui/src/now_what.rs:1825–1832`, `crates/squad-tui/src/paid_disclosure.rs:225–231`. |
| 5. Question Help keys | **Closed fully for Confirm Help.** Waiting, stale and settled states remain distinct. `crates/squad-tui/src/widgets/help.rs:242–263`. |
| 6. Refresh and cancel coverage | **Closed partly.** Added interrupted retirement, concurrent refresh, expiry-to-Back and stalled-exit coverage. Positive Question approval and replay through the real event queue remain uncovered. `crates/squad-core/tests/read_only_preparation.rs:1228–1270`, `crates/squad-tui/tests/paid_dispatch.rs:263–304`, `crates/squad-tui/tests/frame_scheduling.rs:401–586`. |
| 7. Ordinary threshold documentation | **Closed partly.** Settings documents the default next to the daily limit. The combined nondefault configuration, Settings and admission case remains uncovered. `crates/squad-tui/src/help/mod.rs:577–580`, `crates/squad-tui/tests/help_coverage.rs:252–263`, `crates/squad-core/src/router/questions/prepared.rs:305–310`. |
| 8. Displayed and accepted scan quote | **Closed fully for the clipped-maximum acceptance path.** Both paid start routes require the matching painted quote where they can dispatch. `crates/squad-cli/src/wizard.rs:1173–1191`, `crates/squad-cli/src/wizard/scan_admission.rs:180–226,308–322`. |
| 9. Setup daily-label bypass | **Closed fully.** Exact identifier classification remains in use. `crates/squad-cli/src/wizard/scan_admission.rs:653–674`. |
| 10. Saved paid Enter | **Closed fully for above-threshold spending.** Enter still refuses when approval is required. `crates/squad-cli/src/wizard/scan_admission.rs:283–295`, `crates/squad-cli/src/wizard.rs:4463–4497`. |
| 11. Scan permit cleanup | **Closed fully in the inspected paths.** Drop still abandons prepared starts and the job. `crates/squad-cli/src/wizard/scan_admission.rs:563–578`, `crates/squad-cli/src/wizard.rs:4586–4698`. |
| 12. Two-size scan test | **Closed partly.** The new PTYs drive saved-paid Enter at 80×6 and free-first Enter and Escape at 20×2. Review 10’s free-first 80×6 PTY still tests the paid shortcut and resize. It lacks a direct Enter assertion at that same size. `crates/squad-cli/tests/paid_scan_intent.rs:520–589`, `crates/squad-cli/tests/pty.rs:1705–1742` at the base. |
| 13. Constructor and alias guard | **Closed partly.** The reserve helper and distinct-amount fixture survive. Equivalent broader behavioral coverage remains absent. `crates/squad-tui/src/paid_disclosure.rs:220–231`, `crates/squad-tui/tests/now_what.rs:3837–3893`. |
| 14. Empty judge | **Closed fully.** Back is selected and tested at both sizes. `crates/squad-cli/src/wizard.rs:1937–1953,4780–4811`. |
| 15. Guided Break | **Closed fully.** The Break exit is still grouped. `crates/squad-tui/src/widgets/menu.rs:674–700`. |
| 16. Selected recommendation marker | **Closed fully for the reported judge scrolling path.** The pin drops the edge opposite the selection and the fixture checks focus, recommendation and Enter. `crates/squad-tui/src/widgets/menu.rs:467–488,919–955`. |
| 17. Free saved-result reading | **Closed fully.** Failed saved results still offer Read first. `crates/squad-tui/src/now_what.rs:1748–1786`. |
| 18. Policy recommendation helper | **Closed partly.** Quote acknowledgement still writes the related fields together inline. `crates/squad-tui/src/app.rs:1036–1057`. |
| 19. Edit-focus footer | **Closed fully.** The send hint still checks focus and completion. `crates/squad-tui/src/ui.rs:918–928`. |
| 20. Long participant names | **Closed fully.** Pause shortens names before composing the actions. `crates/squad-tui/src/pause.rs:74–76`. |
| 21. Long refused member names | **Closed fully.** Actions still precede diagnostic detail. `crates/squad-tui/src/readiness_admission.rs:320–328`. |
| 22. Calculating quote Ctrl+C | **Closed fully.** The footer still names cancel and idle quit. `crates/squad-tui/src/now_what.rs:2448–2456`. |
| 23. Judge paging | **Closed fully.** Paging and Enter assertions remain. `crates/squad-cli/src/wizard.rs:4813–4871`. |
| 24. Scrolled recommendation | **Closed fully for the reported multi-row viewport.** Pinning preserves the selected row. The pre-existing single-list-row limit still applies. `crates/squad-tui/src/widgets/menu.rs:467–488,919–955`. |
| 25. Folded Negative Nancy | **Closed partly.** Folding survives. The saved-chain fixture still omits expanding Nancy from the folded menu. `crates/squad-tui/src/widgets/menu.rs:80–96`, `crates/squad-tui/tests/now_what.rs:3837–3893`. |
| 26. New Enter spending route | **Closed fully in the inspected routes.** Question Enter cancels or refreshes, the above-limit saved follow-up uses Back and Setup refuses above-threshold Enter. `crates/squad-tui/src/app.rs:2936–2973`, `crates/squad-tui/src/now_what.rs:1825–1832`, `crates/squad-cli/src/wizard/scan_admission.rs:283–295`. |
| 27. Authorship or tool credit | **Closed fully.** The tip has an empty commit body. The lane report names the comparison revisions and run environment. `9fcb522d5`, `docs/reports/v1.0.0-never-guess-billing-rc.md:1–11` at the tip. |
| 28. Daily-label consumers | **Closed fully for Setup.** Producer and consumer retain the identifier check. `crates/squad-cli/src/wizard/scan_admission.rs:658–672`, `crates/squad-cli/src/wizard/quota.rs:76–86`. |
| 29. Fresh plain spending keys | **Closed partly.** Setup requires an unmodified Press. Question confirm still relies on the shared binding without its own Press gate. The new Enter fixture does not restore the positive key matrix. `crates/squad-cli/src/wizard/scan_admission.rs:308–322`, `crates/squad-tui/src/app.rs:2924–2938`, `crates/squad-tui/src/help/bindings.rs:607–612`. |
| 30. Installed-runner inventory | **Closed fully for the named failure.** The owner attributes the failure to concurrent inventory regeneration and reports the installed-runner test passing on both settled checkouts. `docs/reports/v1.0.0-never-guess-billing-rc.md:9,34–35` at the tip. |
| 31. Export privacy and KeepBoth | **Closed fully for the reported case.** The fixture verifies KeepBoth preserves the previous bytes and mode, the new file is 0600, and explicit replacement writes the original path at 0600. The owner reports a pass. `crates/squad-cli/tests/export.rs:406–452`, `docs/reports/v1.0.0-never-guess-billing-rc.md:11`. |
| 32. Onboarding Help | **Closed fully.** Recover has descriptions and examples, and the owner reports the named onboarding check passing. `crates/squad-cli/src/args.rs:1059–1070`, `crates/squad-cli/tests/snapshots/cli_surface__sessions__recover.snap:32–34`, `docs/reports/v1.0.0-never-guess-billing-rc.md:12`. |
| 33. Two PTY failures | **Closed fully for the named cases.** The original reopen and export assertions still apply. The owner reports both passing in the lane run. `crates/squad-cli/tests/support/canonical_pty_audit.rs:377–397`, `crates/squad-cli/src/sessions.rs:1285–1294` at the base, and `docs/reports/v1.0.0-never-guess-billing-rc.md:123` at the tip. |
| 34. Data-path diagnostics | **Closed fully for the named cases.** The wrapper still exposes the underlying filesystem error to the data-path formatter. The owner reports both checks passing and identifies UID 501 for the comparison. `crates/squad-cli/src/sessions.rs:459–486`, `docs/reports/v1.0.0-never-guess-billing-rc.md:3,60–61` at the tip. |
| 35. Retry and recovery suite | **Closed partly.** The core reopen and zero-send checks remain at `crates/squad-core/tests/read_only_preparation.rs:1203–1339`. The owner reports passing canonical recovery alongside inherited hangup and signal-restart failures. `docs/reports/v1.0.0-never-guess-billing-rc.md:51–56` at the tip. |
| 36. Test expectations and timing | **Closed partly.** The deterministic frame test checks expiry and the dispatch fixture now checks expired Shift+Y. A positive fresh Shift+Y and negative plain y through the production input path remain uncovered by this delta. `crates/squad-tui/src/widgets/preflight.rs:863–911`, `crates/squad-tui/tests/paid_dispatch.rs:263–304`. |
| 37. Ignored TUI tests | **Closed fully for the delta.** The earlier fixtures at `crates/squad-tui/tests/paid_dispatch.rs:289–297` and `crates/squad-tui/src/widgets/preflight.rs:859–863` are unchanged by the CLI-only delta. The owner reports 13 ignored TUI tests. `docs/reports/v1.0.0-never-guess-billing-rc.md:11` at the tip. |
| 38. Merge resolutions | **Closed partly.** The current tip has one parent. Evidence for the older resolutions remains historical. `9fcb522d5`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:63`. |
| 39. Out-of-scope headless send changes | **Still open.** The plan refusal does not resolve the separate send preauthorization and output findings. `crates/squad-cli/src/plan.rs:115–158`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:13`. |

## Findings introduced in review 6

| Finding | Disposition and evidence |
|---|---|
| 1. Run recommended across a ceiling-only crossing | **Closed fully.** Recommendation and Enter still use the reserve against both limits. `crates/squad-tui/src/paid_disclosure.rs:225–231`, `crates/squad-tui/src/app.rs:943–944,1036–1063`, `crates/squad-tui/src/now_what.rs:1825–1832`. |
| 2. Rejected refresh stalls terminal | **Closed fully.** Reconciliation stays in a separate task. Shutdown can abort it, and the durable refresh now has its own bounded wait. `crates/squad-tui/src/event_loop.rs:409–437,475–489`. |
| 3. Cancellation shortcuts act on hidden Questions | **Closed fully for the reported normal-viewport Escape path.** Escape and Ctrl+C share the painted-controls guard, with the explicit small-viewport exception. The ordinary cancellation keys also check the marker. `crates/squad-tui/src/app.rs:1699–1725,2167–2179,2945–2973`. |
| 4. Headless refusal lacks cause and recovery | **Closed fully for the diagnostic.** It still gives the reason, exact maximum and selected session's resume command. `crates/squad-cli/src/plan.rs:115–140,405–428`. |

## Findings introduced in review 7

| Finding | Disposition and evidence |
|---|---|
| 1. Small-terminal Ctrl+C quits instead of cancelling | **Closed fully.** The explicit small-viewport path and draft assertions survive. `crates/squad-tui/src/app.rs:1699–1708,2167–2179`, `crates/squad-tui/tests/paid_dispatch.rs:201–260`. |
| 2. Exit interrupts refresh after losing the only review | **Closed fully.** Retirement and replacement share the same transaction. The trigger fixture demonstrates rollback of insertion when retirement fails. `crates/squad-core/src/router/questions/prepared.rs:419–426`, `crates/squad-core/tests/read_only_preparation.rs:1228–1248`. |
| 3. Fallback discards updates to surviving review | **Closed fully for the same-run reason update.** Reconciliation still adopts the full object and clears its disclosure. `crates/squad-tui/src/event_loop.rs:413–437`, `crates/squad-tui/tests/frame_scheduling.rs:581–584`. |

## Findings introduced in review 8

| Finding | Disposition and evidence |
|---|---|
| 1. Setup accepts a clipped maximum | **Closed fully for the reported acceptance path.** Paid approval requires the visible maximum and matching identity. A below-threshold saved-paid Enter is also gated. The replacement screen has the separate defect below. `crates/squad-cli/src/wizard/scan_admission.rs:196–226,308–316`, `crates/squad-cli/src/wizard.rs:1091–1101,1173–1191`. |
| 2. Exit hangs before the deadline starts | **Closed fully for the stalled refresh future.** The watchdog starts first, the wait is capped at one second and the test leaves the simulated refresh unreleased. `crates/squad-tui/src/event_loop.rs:475–489`, `crates/squad-tui/tests/frame_scheduling.rs:533–579`. |
| 3. Interrupted swap leaves two reviews | **Closed fully.** SQLite owns insertion, retirement and status update in one transaction. The failure trigger and concurrent refresh fixture cover the former window. `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-core/tests/read_only_preparation.rs:1228–1270`. |
| 4. Ping cache success renews itself | **Closed fully.** Cache hits carry an age and the save now requires no cached age. The fixture checks the original timestamp and a failing fresh probe after expiry. `crates/squad-cli/src/wizard/scan_admission.rs:510–519`, `crates/squad-cli/src/wizard.rs:4729–4755`. |
| 5. Enter refreshes under painted Back | **Closed fully.** The footer and disclosure consume the same expiry sample. Enter follows the painted marker, and Y checks live expiry separately. `crates/squad-tui/src/ui.rs:1030–1055`, `crates/squad-tui/src/widgets/preflight.rs:74–96,381–387`, `crates/squad-tui/src/app.rs:2945–2962`. |
| 6. Pinned recommendation hides selection | **Closed fully for the reported judge path.** The new pin preserves the selected row, and the new fixture walks all rows and asserts Enter. `crates/squad-tui/src/widgets/menu.rs:467–488,919–955`. |

## Findings introduced in review 9

| Finding | Disposition and evidence |
|---|---|
| 1. Setup drops the recommended default when the paid quote does not fit | **Closed fully for the reported 80×6 consent screen.** Free-first selects Free scan and offers Back. Saved-paid selects Back and offers Free scan. Enter follows the corresponding selection and the paid shortcut still requires a matching painted quote. The real-loop test covers free-first resize and rejection of the hidden paid key. See new findings 2 and 3 for Help and narrower widths. `crates/squad-cli/src/wizard/scan_admission.rs:308–322,601–623`, `crates/squad-cli/src/wizard.rs:1091–1101,1169–1191`, `crates/squad-cli/tests/pty.rs:1705–1742`. |
| 2. Expiry during a single Question render binds Enter to the wrong control | **Closed fully.** Expiry is sampled into the render view and the same view provides the footer and receipt. Enter and r use the painted receipt. Y retains its live expiry check. The frame fixture covers both sides of expiry at two sizes, and the dispatch fixture covers post-paint expiry. `crates/squad-tui/src/ui.rs:1030–1055`, `crates/squad-tui/src/widgets/preflight.rs:74–96,381–387,863–911`, `crates/squad-tui/src/app.rs:2907–2921,2945–2962`, `crates/squad-tui/tests/paid_dispatch.rs:263–304`. |

## Findings introduced in review 10

| Finding | Disposition and evidence |
|---|---|
| 1. Startup drops path and compatible recovery candidates | **Closed fully.** The root guard passes a path-wrapped storage error through the formatter. Its newer-schema display names the store and searches beside it for compatible recovery candidates. The CLI fixture checks both paths, both files' bytes, and the directory entry count. `crates/squad-cli/src/sessions.rs:459–486`, `crates/squad-store/src/error.rs:19–68,110–114`, `crates/squad-cli/tests/ux_r4_cli.rs:31–62`. |
| 2. Clipped saved-paid Setup Help describes the wrong Enter action | **Closed fully for the reported behavior.** The clipped-frame Help branch precedes both policy branches, so a below-threshold quote also gets the Back and resize explanation. Saved-paid Enter returns to key entry because the frame has no matching painted quote. The new PTY verifies Help, Back, and zero requests with an approval-required quote. A direct below-threshold fixture remains useful because the shared helper explicitly waits for approval-required consent. `crates/squad-cli/src/wizard.rs:1093–1104,1152–1173,1183–1191`, `crates/squad-cli/src/wizard/scan_admission.rs:308–316`, `crates/squad-cli/tests/paid_scan_intent.rs:401–407,520–554`. |
| 3. Wrapped fallback hides recommendation and exit | **Closed fully for the reported 20×2 free-first case.** The compact renderer places the recommendation and Escape on separate rows. The buffer test checks both defaults at 20×2, and the new PTY exercises free-first Enter and Escape. The compact layout introduces the separate defects below. `crates/squad-cli/src/wizard/scan_admission.rs:602–618,756–781`, `crates/squad-cli/tests/paid_scan_intent.rs:558–589`. |

## New defects, most serious first

1. **Low. The compact saved-paid screen accepts an unlisted free scan.** At 20×2 or 30×3, open clipped consent for a saved paid room. The compact list shows only Back and returns true, enabling the independent `f` handler. Pressing `f` starts network checks on the free roster and advances to model selection even though the screen offers no free-scan choice. **Proposed test.** Resize a saved-paid PTY to 20×2 and press `f`. Require the choice to be visible before the key can launch a scan. If the layout omits the choice, assert that consent stays open and both provider request counts remain zero. `crates/squad-cli/src/wizard/scan_admission.rs:609–623`, `crates/squad-cli/src/wizard.rs:1093–1104,1178–1182,1212–1221`.
2. **Low. At 20×2, the compact consent screen hides how to recover the paid option.** Resize a free-first consent with a pending paid quote to 20×2. The recommendation and Enter/Escape hints consume the first two rows. The resize instruction sits on the third row and is clipped, while the paid approval key is inert. To someone who wants the paid option, the only visible choices are Free and Back. **Proposed test.** Render free-first and saved-paid consent at 20×2 and assert a visible resize cue alongside the default and exit. In a PTY, verify that resizing restores the exact maximum before the paid key can dispatch. `crates/squad-cli/src/wizard/scan_admission.rs:609–618,308–316`, `crates/squad-cli/src/wizard.rs:1193–1201`.
