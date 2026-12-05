# Squad never-guess independent review 13

I read review 12 in full and every changed line of `git diff 4b3d76df0 HEAD -- crates` (two files: `crates/squad-cli/src/wizard.rs`, `crates/squad-cli/tests/paid_scan_intent.rs`). I did not run builds or tests.

## Earlier-review findings at HEAD

### Review 8 carried findings (rows 1–39)

| Row | Finding | Disposition | Evidence at HEAD |
|---|---|---|---|
| 1 | Approval before display | Closed fully | `crates/squad-tui/src/app.rs:2939–2973`, `crates/squad-tui/src/paid_disclosure.rs:187–214` |
| 2 | Headless Question confirmation | Closed fully | `crates/squad-cli/src/plan.rs:115–158` |
| 3 | Refresh after retirement | Partly | `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-tui/src/event_loop.rs:409–437` |
| 4 | Above-limit follow-up recommendation | Closed fully | `crates/squad-tui/src/app.rs:943–944,1036–1063`, `crates/squad-tui/src/now_what.rs:1825–1832`, `crates/squad-tui/src/paid_disclosure.rs:225–231` |
| 5 | Question Help keys | Closed fully | `crates/squad-tui/src/widgets/help.rs:242–263` |
| 6 | Refresh and cancel coverage | Partly | `crates/squad-core/tests/read_only_preparation.rs:1228–1270`, `crates/squad-tui/tests/paid_dispatch.rs:263–304` |
| 7 | Ordinary threshold documentation | Partly | `crates/squad-tui/src/help/mod.rs:577–580`, `crates/squad-tui/tests/help_coverage.rs:252–263`, `crates/squad-core/src/router/questions/prepared.rs:305–310` |
| 8 | Displayed and accepted scan quote | Closed fully | `crates/squad-cli/src/wizard.rs:1066–1103,1189–1222`, `crates/squad-cli/src/wizard/scan_admission.rs:196–226,308–316` |
| 9 | Setup daily-label bypass | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:653–674` |
| 10 | Saved paid Enter | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:283–295`, `crates/squad-cli/src/wizard.rs:4463–4497` |
| 11 | Scan permit cleanup | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:563–578`, `crates/squad-cli/src/wizard.rs:4586–4698` |
| 12 | Two-size scan test | Partly | `crates/squad-cli/tests/paid_scan_intent.rs:520–638`, `crates/squad-cli/tests/pty.rs:1705–1746` |
| 13 | Constructor and alias guard | Partly | `crates/squad-tui/src/paid_disclosure.rs:220–231`, `crates/squad-tui/tests/now_what.rs:3837–3893` |
| 14 | Empty judge | Closed fully | `crates/squad-cli/src/wizard.rs:1937–1953,4780–4811` |
| 15 | Guided Break | Closed fully | `crates/squad-tui/src/widgets/menu.rs:674–700` |
| 16 | Selected recommendation marker | Closed fully | `crates/squad-tui/src/widgets/menu.rs:467–488,919–955` |
| 17 | Free saved-result reading | Closed fully | `crates/squad-tui/src/now_what.rs:1748–1786` |
| 18 | Policy recommendation helper | Partly | `crates/squad-tui/src/app.rs:1036–1057` |
| 19 | Edit-focus footer | Closed fully | `crates/squad-tui/src/ui.rs:918–928` |
| 20 | Long participant names | Closed fully | `crates/squad-tui/src/pause.rs:74–76` |
| 21 | Long refused member names | Closed fully | `crates/squad-tui/src/readiness_admission.rs:320–328` |
| 22 | Calculating quote Ctrl+C | Closed fully | `crates/squad-tui/src/now_what.rs:2448–2456` |
| 23 | Judge paging | Closed fully | `crates/squad-cli/src/wizard.rs:4813–4871` |
| 24 | Scrolled recommendation | Closed fully | `crates/squad-tui/src/widgets/menu.rs:467–488,919–955` |
| 25 | Folded Negative Nancy | Partly | `crates/squad-tui/src/widgets/menu.rs:80–96`, `crates/squad-tui/tests/now_what.rs:3837–3893` |
| 26 | New Enter spending route | Closed fully | `crates/squad-tui/src/app.rs:2936–2973`, `crates/squad-tui/src/now_what.rs:1825–1832`, `crates/squad-cli/src/wizard/scan_admission.rs:283–295` |
| 27 | Authorship or tool credit | Closed fully | `0a97f1ec8`, `docs/reports/v1.0.0-never-guess-billing-rc.md` |
| 28 | Daily-label consumers | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:658–672`, `crates/squad-cli/src/wizard/quota.rs:76–86` |
| 29 | Fresh plain spending keys | Partly | `crates/squad-cli/src/wizard/scan_admission.rs:308–322`, `crates/squad-tui/src/app.rs:2924–2938`, `crates/squad-tui/src/help/bindings.rs:607–612` |
| 30 | Installed-runner inventory | Closed fully | `docs/reports/v1.0.0-never-guess-billing-rc.md` |
| 31 | Export privacy and KeepBoth | Closed fully | `crates/squad-cli/tests/export.rs:406–452`, `docs/reports/v1.0.0-never-guess-billing-rc.md` |
| 32 | Onboarding Help | Closed fully | `crates/squad-cli/src/args.rs:1059–1070`, `crates/squad-cli/tests/snapshots/cli_surface__sessions__recover.snap:32–34` |
| 33 | Two PTY failures | Closed fully | `crates/squad-cli/tests/support/canonical_pty_audit.rs:377–397`, `crates/squad-cli/src/sessions.rs:1285–1294` |
| 34 | Data-path diagnostics | Closed fully | `crates/squad-cli/src/sessions.rs:459–486`, `docs/reports/v1.0.0-never-guess-billing-rc.md` |
| 35 | Retry and recovery suite | Partly | `crates/squad-core/tests/read_only_preparation.rs:1203–1339`, `docs/reports/v1.0.0-never-guess-billing-rc.md` |
| 36 | Test expectations and timing | Partly | `crates/squad-tui/src/widgets/preflight.rs:863–911`, `crates/squad-tui/tests/paid_dispatch.rs:263–304` |
| 37 | Ignored TUI tests | Closed fully | `crates/squad-tui/tests/paid_dispatch.rs:289–297`, `crates/squad-tui/src/widgets/preflight.rs:859–863` |
| 38 | Merge resolutions | Partly | `0a97f1ec8` has one parent; historical `a41ac0dbb:docs/reports/v1.0.0-never-guess-admission.md:63` |
| 39 | Out-of-scope headless send changes | Still open | `crates/squad-cli/src/plan.rs:115–158` |

### Findings introduced in reviews 6–10

| Review | Finding | Disposition | Evidence at HEAD |
|---|---|---|---|
| 6 | Run recommended across a ceiling-only crossing | Closed fully | `crates/squad-tui/src/paid_disclosure.rs:225–231`, `crates/squad-tui/src/app.rs:943–944,1036–1063`, `crates/squad-tui/src/now_what.rs:1825–1832` |
| 6 | Rejected refresh stalls terminal | Closed fully | `crates/squad-tui/src/event_loop.rs:409–437,475–489` |
| 6 | Cancellation shortcuts act on hidden Questions | Closed fully | `crates/squad-tui/src/app.rs:1699–1725,2167–2179,2945–2973` |
| 6 | Headless refusal lacks cause and recovery | Closed fully | `crates/squad-cli/src/plan.rs:115–140,405–428` |
| 7 | Small-terminal Ctrl+C quits instead of cancelling | Closed fully | `crates/squad-tui/src/app.rs:1699–1708,2167–2179`, `crates/squad-tui/tests/paid_dispatch.rs:201–260` |
| 7 | Exit interrupts refresh after losing the only review | Closed fully | `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-core/tests/read_only_preparation.rs:1228–1248` |
| 7 | Fallback discards updates to surviving review | Closed fully | `crates/squad-tui/src/event_loop.rs:413–437`, `crates/squad-tui/tests/frame_scheduling.rs:581–584` |
| 8 | Setup accepts a clipped maximum | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:196–226,308–316`, `crates/squad-cli/src/wizard.rs:1066–1103,1189–1222` |
| 8 | Exit hangs before the deadline starts | Closed fully | `crates/squad-tui/src/event_loop.rs:475–489`, `crates/squad-tui/tests/frame_scheduling.rs:533–579` |
| 8 | Interrupted swap leaves two reviews | Closed fully | `crates/squad-core/src/router/questions/prepared.rs:311–317,419–426`, `crates/squad-core/tests/read_only_preparation.rs:1228–1270` |
| 8 | Ping cache success renews itself | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:510–519`, `crates/squad-cli/src/wizard.rs:4726–4755` |
| 8 | Enter refreshes under painted Back | Closed fully | `crates/squad-tui/src/ui.rs:1030–1055`, `crates/squad-tui/src/widgets/preflight.rs:74–96,381–387`, `crates/squad-tui/src/app.rs:2945–2962` |
| 8 | Pinned recommendation hides selection | Closed fully | `crates/squad-tui/src/widgets/menu.rs:467–488,919–955` |
| 9 | Setup drops the recommended default when the paid quote does not fit | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:308–322,601–623`, `crates/squad-cli/src/wizard.rs:1066–1103,1157–1186`, `crates/squad-cli/tests/pty.rs:1705–1746` |
| 9 | Expiry during a single Question render binds Enter to the wrong control | Closed fully | `crates/squad-tui/src/ui.rs:1030–1055`, `crates/squad-tui/src/widgets/preflight.rs:74–96,381–387,863–911`, `crates/squad-tui/src/app.rs:2907–2921,2945–2962`, `crates/squad-tui/tests/paid_dispatch.rs:263–304` |
| 10 | Startup drops path and compatible recovery candidates | Closed fully | `crates/squad-cli/src/sessions.rs:459–486`, `crates/squad-store/src/error.rs:19–68,110–114`, `crates/squad-cli/tests/ux_r4_cli.rs:31–62` |
| 10 | Clipped saved-paid Setup Help describes the wrong Enter action | Closed fully | `crates/squad-cli/src/wizard.rs:1093–1104,1157–1186`, `crates/squad-cli/src/wizard/scan_admission.rs:308–316`, `crates/squad-cli/tests/paid_scan_intent.rs:401–407,520–555` |
| 10 | Wrapped fallback hides recommendation and exit | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:601–623,767–784`, `crates/squad-cli/tests/paid_scan_intent.rs:586–638` |

### Review 11 new defects

| Finding | Disposition | Evidence at HEAD |
|---|---|---|
| 1. Compact saved-paid screen accepts an unlisted free scan | Closed fully | `crates/squad-cli/src/wizard.rs:1189–1196`, `crates/squad-cli/tests/paid_scan_intent.rs:586–607` |
| 2. At 20×2, compact consent hides how to recover the paid option | Closed fully | `crates/squad-cli/src/wizard/scan_admission.rs:618`, `crates/squad-cli/tests/paid_scan_intent.rs:609–638` |

### Review 12 new defects

| Finding | Disposition | Evidence at HEAD |
|---|---|---|
| 1. Free-first compact resize cue and hidden-key guard only PTY-tested at 20×2 | Closed fully | `crates/squad-cli/tests/paid_scan_intent.rs:609–638` iterates `(20,2)` and `(30,3)`; helper asserts `↵ Esc Back · Resize` and zero requests at both sizes |
| 2. Saved-paid compact test did not verify `a` rejection | Closed fully | `crates/squad-cli/tests/paid_scan_intent.rs:557–583` helper sends `f` and `a` at both sizes, asserts no ping/probe, and checks the compact Back choice remains |

## New defects in this delta, most serious first

1. **Low. Saved-paid compact test verifies hidden keys are ignored but never verifies the paid shortcut is restored after resize.** `compact_saved_paid_ignores_hidden_scan_keys` resizes to 80×24 and waits for `Approve this exact paid scan`, then exits without pressing `a`. If a future change made the `APPROVE_PAID` guard persist after resize, the saved-paid approval prompt would be visible but `a` would stay inert, and this test would still pass. **Evidence:** `crates/squad-cli/tests/paid_scan_intent.rs:601–605`. **Proposed test:** After the resize in `compact_saved_paid_ignores_hidden_scan_keys`, send `a`, wait for `Choose models`, and assert at least one non-free ping/probe.

2. **Low. Saved-paid 80×6 Full clipped state has no explicit `a` rejection test in `paid_scan_intent.rs`.** The new guard at `crates/squad-cli/src/wizard.rs:1212` rejects `a` for any `ClippedConsent`, including `Full`, but `clipped_saved_paid_consent_help_describes_back_and_resize` only checks Enter and Help at 80×6. A regression that allowed plain `a` in the Full state could start paid checks before the visible maximum is shown. **Evidence:** `crates/squad-cli/tests/paid_scan_intent.rs:520–555`, `crates/squad-cli/src/wizard.rs:1212`. **Proposed test:** In the 80×6 saved-paid test, send `a` before resizing and assert `ping_requests`/`probe_requests` remain empty.

3. **Low. ResizeOnly hidden-key sizes are not exercised.** The `FREE_MODELS` guard covers both `Compact` and `ResizeOnly`, and the new helper only tests `(20,2)` and `(30,3)` (both `Compact`). A height/width-specific mistake in the `ResizeOnly` path would not be caught. **Evidence:** `crates/squad-cli/src/wizard.rs:1189–1196`, `crates/squad-cli/tests/paid_scan_intent.rs:588,611`. **Proposed test:** Extend the helper loop to include a `ResizeOnly` size such as `(17,1)` and assert the resize cue is shown and both `f` and `a` send zero requests.

verified

