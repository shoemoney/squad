# Squad never-guess independent review 9

Keep the lane open. The Question refresh swap is atomic and shutdown bounds the wait. Setup blocks approval when it cannot identify the displayed maximum. Its replacement screen loses the recommended default, and a separate clock read during Question rendering can still bind Enter to the wrong action at expiry.

I fetched origin in `~/squad-review10/repo` and confirmed the branch tip was `0c5f8899b25bc3e301a23286bef1a855a41250dc`. I read review 8 in full first, then all 787 lines of `git diff 514bfa52c 0c5f8899b -- crates` across 12 files. This was a static review with no builds, Cargo commands, test runs, source edits or pushes. The owner reports 90 focused passes, one ignored existing benchmark and all-target compilation. The full CLI and TUI suites were outside that run. References are at the reviewed tip unless marked historical. `docs/reports/v1.0.0-never-guess-billing-rc.md:13`.

## Carried findings

| Review 8 row | Disposition and evidence |
|---|---|
| 1. Approval before display | **Closed fully for paid dispatch.** Receipt identity includes control state and affirmative dispatch requires a fresh quote. See the separate Enter mismatch below. `crates/squad-tui/src/app.rs:2947–2981`, `crates/squad-tui/src/paid_disclosure.rs:187–214`. |
| 2. Headless Question confirmation | **Closed fully.** The headless refusal precedes confirm construction. `crates/squad-cli/src/plan.rs:115–158`. |
| 3. Refresh after retirement | **Closed partly.** The swap is now atomic and validates the old row in the transaction. The fallback remains a state read, with a same-run guard when applying it. `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-tui/src/event_loop.rs:409–437`. |
| 4. Above-limit follow-up recommendation | **Closed fully.** Recommendation and Enter retain the reserve-based comparison. `crates/squad-tui/src/app.rs:943–944,1036–1063`, `crates/squad-tui/src/now_what.rs:1825–1832`, `crates/squad-tui/src/paid_disclosure.rs:225–231`. |
| 5. Question Help keys | **Closed fully for Confirm Help.** Waiting, stale and settled states remain distinct. `crates/squad-tui/src/widgets/help.rs:242–263`. |
| 6. Refresh and cancel coverage | **Closed partly.** Added interrupted retirement, concurrent refresh, expiry-to-Back and stalled-exit coverage. Positive Question approval and replay through the real event queue remain uncovered. `crates/squad-core/tests/read_only_preparation.rs:1228–1270`, `crates/squad-tui/tests/paid_dispatch.rs:263–299`, `crates/squad-tui/tests/frame_scheduling.rs:401–586`. |
| 7. Ordinary threshold documentation | **Closed partly.** Settings documents the default next to the daily limit. The combined nondefault configuration, Settings and admission case remains uncovered. `crates/squad-tui/src/help/mod.rs:577–580`, `crates/squad-tui/tests/help_coverage.rs:252–263`, `crates/squad-core/src/router/questions/prepared.rs:305–310`. |
| 8. Displayed and accepted scan quote | **Closed fully for the clipped-maximum acceptance path.** Both paid start routes require the matching painted quote where they can dispatch. `crates/squad-cli/src/wizard.rs:1176–1203`, `crates/squad-cli/src/wizard/scan_admission.rs:180–226,308–322`. |
| 9. Setup daily-label bypass | **Closed fully.** Exact identifier classification remains in use. `crates/squad-cli/src/wizard/scan_admission.rs:630–651`. |
| 10. Saved paid Enter | **Closed fully for above-threshold spending.** Enter still refuses when approval is required. `crates/squad-cli/src/wizard/scan_admission.rs:283–295`, `crates/squad-cli/src/wizard.rs:4475–4509`. |
| 11. Scan permit cleanup | **Closed fully in the inspected paths.** Drop still abandons prepared starts and the job. `crates/squad-cli/src/wizard/scan_admission.rs:563–578`, `crates/squad-cli/src/wizard.rs:4598–4710`. |
| 12. Two-size scan test | **Closed partly.** The fixtures call the adapter with short and tall rendered frames and check the provider mock. They bypass the wizard event loop and its replacement screen. `crates/squad-cli/src/wizard.rs:4512–4576`. |
| 13. Constructor and alias guard | **Closed partly.** The reserve helper and distinct-amount fixture survive. Equivalent broader behavioral coverage remains absent. `crates/squad-tui/src/paid_disclosure.rs:220–231`, `crates/squad-tui/tests/now_what.rs:3837–3893`. |
| 14. Empty judge | **Closed fully.** Back is selected and tested at both sizes. `crates/squad-cli/src/wizard.rs:1949–1965,4792–4823`. |
| 15. Guided Break | **Closed fully.** The Break exit is still grouped. `crates/squad-tui/src/widgets/menu.rs:674–700`. |
| 16. Selected recommendation marker | **Closed fully for the reported judge scrolling path.** The pin drops the edge opposite the selection and the fixture checks focus, recommendation and Enter. `crates/squad-tui/src/widgets/menu.rs:467–488,919–955`. |
| 17. Free saved-result reading | **Closed fully.** Failed saved results still offer Read first. `crates/squad-tui/src/now_what.rs:1748–1786`. |
| 18. Policy recommendation helper | **Closed partly.** Quote acknowledgement still writes the related fields together inline. `crates/squad-tui/src/app.rs:1036–1057`. |
| 19. Edit-focus footer | **Closed fully.** The send hint still checks focus and completion. `crates/squad-tui/src/ui.rs:918–928`. |
| 20. Long participant names | **Closed fully.** Pause shortens names before composing the actions. `crates/squad-tui/src/pause.rs:74–76`. |
| 21. Long refused member names | **Closed fully.** Actions still precede diagnostic detail. `crates/squad-tui/src/readiness_admission.rs:320–328`. |
| 22. Calculating quote Ctrl+C | **Closed fully.** The footer still names cancel and idle quit. `crates/squad-tui/src/now_what.rs:2448–2456`. |
| 23. Judge paging | **Closed fully.** Paging and Enter assertions remain. `crates/squad-cli/src/wizard.rs:4825–4883`. |
| 24. Scrolled recommendation | **Closed fully for the reported multi-row viewport.** Pinning preserves the selected row. The pre-existing single-list-row limit still applies. `crates/squad-tui/src/widgets/menu.rs:467–488,919–955`. |
| 25. Folded Negative Nancy | **Closed partly.** Folding survives. The saved-chain fixture still omits expanding Nancy from the folded menu. `crates/squad-tui/src/widgets/menu.rs:80–96`, `crates/squad-tui/tests/now_what.rs:3837–3893`. |
| 26. New Enter spending route | **Closed fully in the inspected routes.** Question Enter cancels or refreshes, the above-limit saved follow-up uses Back and Setup refuses above-threshold Enter. `crates/squad-tui/src/app.rs:2944–2981`, `crates/squad-tui/src/now_what.rs:1825–1832`, `crates/squad-cli/src/wizard/scan_admission.rs:283–295`. |
| 27. Authorship or tool credit | **Closed fully.** The new commit has an empty body and the report opens with review scope. `0c5f8899b`, `docs/reports/v1.0.0-never-guess-billing-rc.md:1–3`. |
| 28. Daily-label consumers | **Closed fully for Setup.** Producer and consumer retain the identifier check. `crates/squad-cli/src/wizard/scan_admission.rs:635–649`, `crates/squad-cli/src/wizard/quota.rs:76–86`. |
| 29. Fresh plain spending keys | **Closed partly.** Setup requires an unmodified Press. Question confirm still relies on the shared binding without its own Press gate. The new Enter fixture does not restore the positive key matrix. `crates/squad-cli/src/wizard/scan_admission.rs:308–322`, `crates/squad-tui/src/app.rs:2932–2946`, `crates/squad-tui/src/help/bindings.rs:607–612`. |
| 30. Installed-runner inventory | **Still open.** No full CLI rerun or fresh check for the named failure. `docs/reports/v1.0.0-never-guess-billing-rc.md:13`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:106–108`. |
| 31. Export privacy and KeepBoth | **Still open.** The permissions failure remains the latest recorded result. `crates/squad-cli/tests/export.rs:406`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:109`. |
| 32. Onboarding Help | **Still open.** The named Examples and descriptions check has no fresh result. `crates/squad-cli/tests/onboarding.rs:192`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:123`. |
| 33. Two PTY failures | **Still open.** The focused run supplies no replacement result for the two failures. `docs/reports/v1.0.0-never-guess-billing-rc.md:13`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:124,130`. |
| 34. Data-path diagnostics | **Still open.** The obstruction and permissions results remain historical failures without fresh passing evidence. `docs/reports/v1.0.0-never-guess-billing-rc.md:13`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:134–135`. |
| 35. Retry and recovery suite | **Closed partly.** The focused Question tests exercise reopening and zero sends, while the full-target pass remains historical. `crates/squad-core/tests/read_only_preparation.rs:1203–1339`, `docs/reports/v1.0.0-never-guess-billing-rc.md:13`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:60,84`. |
| 36. Test expectations and timing | **Closed partly.** The new deadline fixture covers exit and the new paid fixture covers Enter after paint. Dedicated Shift+Y and plain y cases still have no equivalent. `crates/squad-tui/tests/frame_scheduling.rs:562–579`, `crates/squad-tui/tests/paid_dispatch.rs:263–299`, historical `a41ac0dbb:crates/squad-tui/tests/question_review.rs:99–119`. |
| 37. Ignored TUI tests | **Closed fully for the delta.** No ignore was added. The focused run reports the existing release-only benchmark. `docs/reports/v1.0.0-never-guess-billing-rc.md:13`. |
| 38. Merge resolutions | **Closed partly.** The current delta is one ordinary commit. Evidence for older merge resolutions remains historical. `0c5f8899b`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:63`. |
| 39. Out-of-scope headless send changes | **Still open.** The plan refusal does not resolve the separate send preauthorization and output findings. `crates/squad-cli/src/plan.rs:115–158`, historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:13`. |

## Findings introduced in review 6

| Finding | Disposition and evidence |
|---|---|
| 1. Run recommended across a ceiling-only crossing | **Closed fully.** Recommendation and Enter still use the reserve against both limits. `crates/squad-tui/src/paid_disclosure.rs:225–231`, `crates/squad-tui/src/app.rs:943–944,1036–1063`, `crates/squad-tui/src/now_what.rs:1825–1832`. |
| 2. Rejected refresh stalls terminal | **Closed fully.** Reconciliation stays in a separate task. Shutdown can abort it, and the durable refresh now has its own bounded wait. `crates/squad-tui/src/event_loop.rs:409–437,475–489`. |
| 3. Cancellation shortcuts act on hidden Questions | **Closed fully for the reported normal-viewport Escape path.** Escape and Ctrl+C share the painted-controls guard, with the explicit small-viewport exception. The ordinary cancellation keys also check the marker. `crates/squad-tui/src/app.rs:1699–1725,2167–2179,2953–2981`. |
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
| 1. Setup accepts a clipped maximum | **Closed fully for the reported acceptance path.** Paid approval requires the visible maximum and matching identity. A below-threshold saved-paid Enter is also gated. The replacement screen has the separate defect below. `crates/squad-cli/src/wizard/scan_admission.rs:196–226,308–316`, `crates/squad-cli/src/wizard.rs:1091–1104,1176–1203`. |
| 2. Exit hangs before the deadline starts | **Closed fully for the stalled refresh future.** The watchdog starts first, the wait is capped at one second and the test leaves the simulated refresh unreleased. `crates/squad-tui/src/event_loop.rs:475–489`, `crates/squad-tui/tests/frame_scheduling.rs:533–579`. |
| 3. Interrupted swap leaves two reviews | **Closed fully.** SQLite owns insertion, retirement and status update in one transaction. The failure trigger and concurrent refresh fixture cover the former window. `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-core/tests/read_only_preparation.rs:1228–1270`. |
| 4. Ping cache success renews itself | **Closed fully.** Cache hits carry an age and the save now requires no cached age. The fixture checks the original timestamp and a failing fresh probe after expiry. `crates/squad-cli/src/wizard/scan_admission.rs:510–519`, `crates/squad-cli/src/wizard.rs:4741–4767`. |
| 5. Enter refreshes under painted Back | **Closed partly.** Expiry after painting preserves Back and the fixture covers that interval. Expiry between control rendering and recording the marker can still disagree, as described below. `crates/squad-tui/src/app.rs:2953–2969`, `crates/squad-tui/tests/paid_dispatch.rs:263–299`, `crates/squad-tui/src/ui.rs:1044–1054`. |
| 6. Pinned recommendation hides selection | **Closed fully for the reported judge path.** The new pin preserves the selected row, and the new fixture walks all rows and asserts Enter. `crates/squad-tui/src/widgets/menu.rs:467–488,919–955`. |

## New defects, most serious first

1. **Medium — Setup drops the recommended default when the paid quote does not fit.** At 80×6 on first-time consent with paid models available, the wizard replaces the complete choice list with a resize message and three inline hints. There is no selected or recommended action. Enter still silently starts the free scan, as it did on the full free-first screen, but the replacement only advertises `f`. In saved paid consent the same replacement can leave Enter going Back for an above-threshold quote or doing nothing for a funded quote. **Proposed test.** Run the real setup loop in a PTY at 80×6 in free-first and saved-paid modes. Require one visibly selected and recommended action, a visible way out, matching Enter behavior and zero paid requests while the quote is hidden. Resize to 80×24 and require a fresh affirmative key for the visible paid quote. `crates/squad-cli/src/wizard.rs:1091–1104,1172–1203`, `crates/squad-cli/src/wizard/scan_admission.rs:196–204,283–295`.
2. **Low — Expiry during a single Question render can still bind Enter to the wrong control.** Paint a Requested review just before expiry. The control text can sample the clock while it is fresh and write Back. After rendering, `ui::render` asks for the disclosure ID, which samples the clock again. If expiry falls between those reads, the marker says stale and the next Enter requests a new quote under the displayed Back label. The added test advances expiry only after the whole draw. **Proposed test.** Use a controllable clock that crosses expiry between generating the footer and recording the disclosure. Assert the painted Enter label and dispatched action agree. Also assert that Y cannot approve after actual expiry. `crates/squad-tui/src/widgets/preflight.rs:67–84,355–368,591,796–837`, `crates/squad-tui/src/ui.rs:1044–1054`, `crates/squad-tui/src/app.rs:2953–2969`, `crates/squad-tui/tests/paid_dispatch.rs:285–299`.
