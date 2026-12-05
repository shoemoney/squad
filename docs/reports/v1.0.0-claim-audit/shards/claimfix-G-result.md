| id | verdict | evidence file:line | one-line note |
| --- | --- | --- | --- |
| 738b80a1c32a6c1a | not a claim | `docs/prd/milestones/M9-tune-and-bass-ackwards.md:3` (`93a71f277`) | Goal for the milestone. |
| 4a11a77a1332adb3 | true | `crates/squad-core/tests/new_mode_counts.rs:8` (`origin/integration-v0.2.0`) | Admission limits are exercised for both roster sizes. |
| 5223a6dd3bc97b6a | false | `crates/squad-core/tests/tune_tallies.rs:162` (`origin/integration-v0.2.0`) | An execution pair has one logical work item and may use two provider attempts. |
| 886cec4840fcddb3 | false | `crates/squad-tui/src/typeahead.rs:149` (`6b7c17a09`) | Interactive surfaces used the switch; README entries are static. |
| 2cabed56f926c3cc | true | `crates/squad-protocol/src/contest.rs:11` (`6b7c17a09`) | Kind and state use the underscore wire spelling. |
| b2093c8e26befd25 | true | `crates/squad-protocol/src/envelopes.rs:146` (`6b7c17a09`) | Both mode transitions and material/envelope variants exist. |
| 7e2f2bcdcf3a3f29 | true | `crates/squad-protocol/src/work.rs:14` (`6b7c17a09`) | The executor work is separately classified and attempt policy is explicit. |
| e96364a294c526dc | true | `crates/squad-protocol/tests/contests.rs:233` (`6b7c17a09`) | Registry, wire and executor assertions are paired with config tests. |
| a6e0573bcf8b2004 | true | `crates/squad-protocol/src/parser/types.rs:180` (`6b7c17a09`) | The verb and parsed fields are registered. |
| 7c3af59217a878cc | true | `crates/squad-protocol/src/parser/new_modes_tests.rs:112` (`6b7c17a09`) | The parser tests quoted identity and executor removal; parser.rs handles both segmented forms. |
| 350798b029000e70 | true | `crates/squad-protocol/src/parser/parser.rs:856` (`6b7c17a09`) | Export matching includes both scopes. |
| a84166e5736c060f | true | `crates/squad-protocol/src/parser/errors.rs:6` (`6b7c17a09`) | The mode validation text is mapped to canonical error codes. |
| f267e247a9e8c9a9 | false | `crates/squad-protocol/src/parser/new_modes_tests.rs:112` (`6b7c17a09`) | Mode-specific coverage lives in new_modes_tests.rs; the typeahead snapshot changed at scaffold. |
| 70b4ea7f5e8ff289 | true | `crates/squad-protocol/src/requests.rs:372` (`6b7c17a09`) | The shared conversion preserves the two parsed starts inside UserMessage. |
| 5b98bd02a10ca3c5 | true | `crates/squad-store/src/schema.rs:83` (`6b7c17a09`) | Both migrations are registered and install schema/variable rows. |
| 60b239a5d6692f6b | false | `crates/squad-core/tests/router_fencing.rs:208` (`origin/main`) | Store tests exercise migration and clear; the core router tests exercise stop fencing. |
| 712a7debf1cb1831 | true | `crates/squad-core/src/router/preflight.rs:123` (`6b7c17a09`) | Shared dispatch recognizes the two new modes at scaffold. |
| 78bff7ef537ac57a | true | `crates/squad-core/tests/executor_call.rs:54` (`6b7c17a09`) | Dedicated request tests cover bare composition and executor policy. |
| 77ad921294587b13 | true | `crates/squad-core/src/prompts/embedded.rs:4` (`6b7c17a09`) | The scaffold embeds the mode placeholder templates. |
| 961720f55abc20ad | true | `crates/squad-core/tests/contest_storage.rs:417` (`6b7c17a09`) | The all-kinds matrix includes both kinds. |
| 6a182f64094d2823 | true | `crates/squad-tui/src/typeahead.rs:180` (`6b7c17a09`) | Shared switch gates the mode entries and examples. |
| 8c9e82a4c9001b75 | true | `crates/squad-tui/src/widgets/preflight.rs:135` (`6b7c17a09`) | Preflight rendering breaks out executor work separately. |
| 29274e8ef480dd4c | true | `crates/squad-cli/tests/output.rs:300` (`origin/integration-v0.2.0`) | Output emits the path and structured export notification. |
| 1487b39328e86dd3 | true | `crates/squad-tui/tests/actions_shell.rs:99` (`6b7c17a09`) | Disabled-mode presentation and the independent MCP inventory are covered. |
| 479a965daee59ad9 | true | `crates/squad-protocol/tests/contests.rs:395` (`6b7c17a09`) | Registry tests cover names, statuses, work kinds and policy; config tests cover the two variables. |
| 3b719e69c5dc6bd6 | false | `crates/squad-core/tests/router_fencing.rs:250` (`origin/main`) | The all-mode stop and clear matrices ship in router_fencing.rs; mode_migrations.rs covers upgrades. |
| 3686dff4241dfd41 | true | `crates/squad-cli/tests/mcp.rs:75` (`origin/integration-v0.2.0`) | MCP discovery has its own exact tool-list assertion. |
| c3e2459d0051983c | true | `crates/squad-protocol/src/tune.rs:73` (`origin/integration-v0.2.0`) | Tune artifacts and validators are defined together. |
| 4ee698aeb4c3788d | true | `crates/squad-store/migrations/0019_tune.sql:208` (`origin/integration-v0.2.0`) | Mode tables persist results with pair uniqueness. |
| 38964885181e6a6f | true | `crates/squad-protocol/tests/tune.rs:22` (`origin/integration-v0.2.0`) | Protocol tests exercise invalid scores, splits and mutation; store fixtures test visibility. |
| c922f182c14ed558 | true | `crates/squad-core/src/router/tune.rs:657` (`origin/integration-v0.2.0`) | Router transitions carry the typed phases and terminal reasons. |
| cca4087fa992c37a | true | `crates/squad-core/tests/tune_tallies.rs:104` (`origin/integration-v0.2.0`) | The tally fixtures exercise unrounded thresholds and deterministic tie breaks. |
| beed4e77f68ee76f | true | `crates/squad-core/tests/tune_tallies.rs:198` (`origin/integration-v0.2.0`) | Admission tests assert size and placeholder rejection, with artifact checks in protocol. |
| 8c6b38cd26b9a661 | true | `crates/squad-core/tests/tune_workflows.rs:896` (`origin/integration-v0.2.0`) | Missing outputs drop cases consistently; stored executions are reused. |
| 72f86a4607e94aa3 | true | `crates/squad-core/src/orchestrator/tune.rs:117` (`origin/integration-v0.2.0`) | The mode composes the digest from the champion; routing and prompt inputs provide the blind sheet. |
| dd6c7fe7d45205ad | true | `crates/squad-core/src/router/tune.rs:246` (`origin/integration-v0.2.0`) | The router records the cap and narrows reservations as the workflow progresses. |
| 2b20ad8ac180cada | true | `crates/squad-core/prompts/tune.score.md:1` (`origin/integration-v0.2.0`) | The score template specifies the anchors alongside the other three mode templates. |
| 5129391a6e6c2586 | true | `crates/squad-core/src/export/tune.rs:5` (`origin/integration-v0.2.0`) | Export includes original artifact prompt text and the computed diff. |
| 6b785298e7667c93 | true | `crates/squad-tui/tests/tune_view.rs:17` (`origin/integration-v0.2.0`) | The mode view exercises the Tune banner and result rendering. |
| 6f621427a0e0ca2d | true | `crates/squad-core/tests/tune_workflows.rs:620` (`origin/integration-v0.2.0`) | Workflow tests fence late work and exercise production requests and recovery. |
| e3f213a71b097f98 | true | `crates/squad-core/tests/tune_tallies.rs:29` (`origin/integration-v0.2.0`) | Pure tests cover split, rotation, scoring, promotion and held-out choices. |
| 224dbcdeb001b937 | true | `crates/squad-protocol/src/tune.rs:6` (`origin/integration-v0.2.0`) | Enabled in source; the mode guide was committed separately. |
| 05a85cab6a5b7115 | unverifiable | `crates/squad-core/tests/tune_workflows.rs:368` (`origin/integration-v0.2.0`) | The workflow cases are retained, but the precise worker totals and resume delta lack a retained gate log. |
| 2d60af77af0d642d | true | `docs/modes/tune.md:50` (`origin/integration-v0.2.0`) | The detailed receipt gives outcome, cost, timing and call counts. |
| 5999883113c9c016 | true | `crates/squad-protocol/src/bass_ackwards_prd.rs:84` (`origin/integration-v0.2.0`) | Mode artifacts and validator live in the protocol module. |
| f4b94714e8c4d584 | true | `crates/squad-store/src/bass_ackwards_prd.rs:46` (`origin/integration-v0.2.0`) | The typed store writes the final saved record alongside the mode journal. |
| c718a4644371036f | true | `crates/squad-protocol/tests/bass_ackwards_prd.rs:13` (`origin/integration-v0.2.0`) | Contract fixtures reject invalid trees, documents and review decisions. |
| 16228add5d19d697 | true | `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:310` (`origin/integration-v0.2.0`) | The driver recognizes the optional human phase and terminal states. |
| 67ecd8a0c62e9ef8 | true | `crates/squad-core/tests/bass_ackwards_prd_tallies.rs:7` (`origin/integration-v0.2.0`) | The mode tally tests cover quorum freeze, lens rotation and graph checks. |
| aa1e4dce6a5af806 | true | `crates/squad-core/tests/bass_ackwards_prd_tallies.rs:75` (`origin/integration-v0.2.0`) | Integrity and add-only rules have direct exercises. |
| 627f40936d4abbf2 | true | `crates/squad-core/src/router/bass_ackwards_prd.rs:1051` (`origin/integration-v0.2.0`) | Quote checks compare against the member's rendered version. |
| f5ec252890be2ebe | true | `crates/squad-core/tests/bass_ackwards_prd_workflows.rs:680` (`origin/integration-v0.2.0`) | Workflow exercises the optional pause, notes and completion. |
| 80e8d1be7a196ce0 | true | `crates/squad-core/src/runtime/bass_ackwards_prd.rs:54` (`origin/integration-v0.2.0`) | Report recovery and the atomic write are handled by the mode runtime. |
| c3860692f61d6e7d | true | `crates/squad-core/tests/bass_ackwards_prd_tallies.rs:24` (`origin/integration-v0.2.0`) | The fixture checks both normal and human-review bounds. |
| 1dd272591aacd710 | true | `crates/squad-core/prompts/bass_ackwards_prd.review.md:1` (`origin/integration-v0.2.0`) | The review template defines the three lenses within the nine-template set. |
| 39c2c869310e2c4f | true | `crates/squad-core/src/export/bass_ackwards_prd.rs:114` (`origin/integration-v0.2.0`) | The exporter assembles the PRD, sources and review trail. |
| db3cebd002c7bcbd | true | `crates/squad-tui/tests/bass_ackwards_prd_view.rs:41` (`origin/integration-v0.2.0`) | LOOK The TUI test covers the human step and saved path. |
| c2e33a9bbf332cd2 | true | `crates/squad-core/tests/bass_ackwards_prd_workflows.rs:181` (`origin/integration-v0.2.0`) | Workflows exercise one-lens privacy, recovery, saving and review. |
| 58f564da67399df6 | true | `crates/squad-core/tests/bass_ackwards_prd_tallies.rs:96` (`origin/integration-v0.2.0`) | Separate pure fixtures check graph ties, lens deals and slug. |
| 6657075e94b87c33 | true | `crates/squad-protocol/src/bass_ackwards_prd.rs:6` (`origin/integration-v0.2.0`) | Source enables the mode alongside its checked-in guide. |
| 99a8db9c483dfa00 | true | `docs/modes/bass_ackwards_prd.md:47` (`origin/integration-v0.2.0`) | The receipt records the D101 save, final checks, reconciled spend and file provenance. |
| 077c74c1300de4a8 | unverifiable | `docs/prd/milestones/M9-tune-and-bass-ackwards.md:148` (`93a71f277`) | Dated worker gate counts lack a retained raw full-workspace run. |
| 1104293cdb9164eb | true | `crates/squad-core/tests/router_fencing.rs:208` (`origin/main`) | Contest storage checks admission and busy errors; router fencing covers stop and clear. |
| 19d1f5b968bd0c3c | true | `crates/squad-core/tests/isolation.rs:305` (`origin/main`) | The integration tests exercise blind redaction and byte-exact executor input. |
| 3ca033b642f54475 | true | `crates/squad-core/tests/mode_recovery.rs:945` (`origin/main`) | The replay sweep tests persisted execution pairs and PRD review boundaries. |
| 555409a9ed312b0c | true | `crates/squad-core/tests/new_mode_counts.rs:8` (`origin/integration-v0.2.0`) | Public preflights assert the three- and six-member bounds. |
| 31525964db2732e4 | false | `docs/live-smoke-2026-11-27-v0.2.0.md:73` (`origin/main`) | Live and public workflow coverage supply the mode assertions described in the integration note. |
| 67f154c0cbf02b49 | true | `README.md:299` (`origin/integration-v0.2.0`) | Both modes appear in the integrated README inventory. |
| d71fa82866beda8a | false | `docs/live-smoke-2026-11-26-v0.2.0.md:26` (`origin/integration-v0.2.0`) | The paid integration used the default executor; the named executor ran through a fixture. |
| c991ad28ab704e71 | true | `crates/squad-core/tests/new_mode_counts.rs:8` (`origin/integration-v0.2.0`) | Preflight tests forbid provider calls and check both modes and review settings. |
| d31e1fef51670161 | true | `docs/costs.md:211` (`origin/main`) | The historical cost table breaks out 18 executor attempts. |
| 5819264126273bfc | true | `docs/live-smoke-2026-11-26-v0.2.0.md:26` (`origin/main`) | The integrated Tune receipt matches cost and duration. |
| fa16953ae1bd58f8 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:27` (`origin/main`) | The PRD receipt matches cost, duration and successful save. |
| d22fbfe1027329ba | true | `crates/squad-cli/src/wizard.rs:518` (`9d2dcd5f`) | The review candidate had an empty-field shortcut; current keyboard tests expect literal input. |
| cb41f35ea243a120 | unverifiable | `docs/review-kit/v3/report.md:13` (`93a71f277`) | The original 80×24 before image is unavailable. |
| c25b8f43cd1db061 | unverifiable | `docs/review-kit/v3/report.md:14` (`93a71f277`) | The original 80×24 after image is unavailable. |
| b72324e4c19a493b | unverifiable | `docs/review-kit/v3/report.md:15` (`93a71f277`) | The later retained matrix is from a repaired run and cannot substitute for this receipt. |
| b03a148c8cc44928 | unverifiable | `docs/review-kit/v3/report.md:17` (`93a71f277`) | The original 120×36 before image is unavailable. |
| c113fdc4ec07929d | unverifiable | `docs/review-kit/v3/report.md:18` (`93a71f277`) | The original 120×36 after image is unavailable. |
| 2144a8d3f86f6570 | unverifiable | `docs/review-kit/v3/report.md:19` (`93a71f277`) | The original 120×36 state and exit receipt is unavailable. |
| 2fbeb41421764b55 | not a claim | `docs/review-kit/v3/report.md:23` (`93a71f277`) | Imperative recommendation in the original review. |
| 7e4a07d8d4f76cc3 | true | `scripts/review-kit/v2/journeys.py:109` (`9d2dcd5f`) | The journey drives the chain to the saved PRD reader. |
| 8486b84f62b8454d | true | `docs/reports/ux-rounds/round-10-evidence/kit/key-matrix.json:7` (`origin/main`) | Retained matrix records every key at both geometries. |
| 5f02401a0c6a35e0 | unverifiable | `docs/review-kit/v3/report.md:48` (`93a71f277`) | Historical host permission and geometry preflight cannot be reproduced from the original receipt. |
| a69a52672ca6f19c | unverifiable | `docs/review-kit/v3/report.md:72` (`93a71f277`) | The original wick capture and permissions receipts are unavailable. |
| 7df952ad51a589e8 | unverifiable | `docs/review-kit/v3/report.md:85` (`93a71f277`) | This is an observed binary path on another host. |
| ae73d0d34c8d2d0a | not a claim | `docs/review-kit/v3/report.md:112` (`93a71f277`) | Classification of development findings. |
| a65ce7b54f1a7b0a | true | `crates/squad-cli/Cargo.toml:24` (`9d2dcd5f`) | The build feature is real and the original report records the build invocation. |
| 37c8b028a04d0507 | unverifiable | `docs/reports/ux-rounds/round-10-evidence/kit/summary.json:2` (`origin/main`) | The retained rerun records 178 passes in 959.32 seconds; the original 882.24-second run receipt is unavailable. |
| db9318544f083654 | unverifiable | `docs/review-kit/v3/report.md:159` (`93a71f277`) | Original external index is unavailable. |
| 09ab40d4e74be924 | unverifiable | `docs/review-kit/v3/report.md:160` (`93a71f277`) | Original external audit file is unavailable. |
| d9e4068c7df006b0 | unverifiable | `docs/review-kit/v3/report.md:161` (`93a71f277`) | Original external manifest is unavailable. |
| 541b1bb5f4d2e913 | unverifiable | `docs/review-kit/v3/report.md:162` (`93a71f277`) | A later matrix is retained under docs/reports; this original is unavailable. |
| 0356ffd4aec67e79 | unverifiable | `docs/review-kit/v3/report.md:163` (`93a71f277`) | The original cleanup record is unavailable. |
| 60d5d48d0e589250 | unverifiable | `docs/review-kit/v3/report.md:166` (`93a71f277`) | The original binaries' continued presence is an external host fact. |
| e28b72e1cec9d512 | unverifiable | `docs/review-kit/v3/report.md:169` (`93a71f277`) | The original Clippy and PTY gate output is unavailable. |
| aa827f79527cf33c | unverifiable | `docs/review-kit/v3/report.md:178` (`93a71f277`) | The original validation directory is on another host. |
| d4cf95868e903caf | unverifiable | `docs/review-kit/v3/report.md:179` (`93a71f277`) | The historical deletion cannot be confirmed from a retained command receipt. |
| 5d407b57c1f7414b | false | `crates/squad-tui/src/theme/palette.rs:439` (`origin/main`) | Built-in themes supply semantic text colours; the legacy palette uses terminal default. |
| 5e43a7378ba12315 | false | `crates/squad-tui/src/theme/palette.rs:439` (`origin/main`) | The legacy palette uses terminal default; themed message bodies use the theme text colour. |
| 18b28bdc5739ba8b | not a claim | `docs/prd/07-tui-effects-and-motion.md:52` (`93a71f277`) | Design timing vocabulary. |
| 86299c052e174efd | false | `crates/squad-tui/src/fx/chrome.rs:33` (`origin/main`) | The renderer takes pre-rendered glyphs; shipped FIGlet assets are Standard and Small. |
| c2a80cd95563c7c3 | false | `crates/squad-tui/src/ui_fx.rs:67` (`origin/main`) | The live entrance animates displayed roster names and passes false for the failed-row flag. |
| 6614da5bf5e100a9 | false | `crates/squad-tui/src/ui_fx.rs:805` (`origin/main`) | The live effect sweeps the compact matchup and settles to its static view. |
| 11029aaccc6e1204 | false | `crates/squad-tui/src/fx/debate.rs:369` (`origin/main`) | The wide renderer accepts caller-supplied art, but the live debate path does not call LeadFlip. |
| dfdfb030266e7551 | false | `crates/squad-tui/src/app.rs:2337` (`origin/main`) | The live resize path settles effects and rerenders; it does not call the flash renderer. |
| c0f586d7daee2f1a | false | `crates/squad-cli/tests/pty.rs:2232` (`origin/main`) | The keyboard contract depends on focus; the CRT collapse exists as an FX renderer. |
| 2d40494da59226e5 | false | `crates/squad-tui/src/widgets/grill.rs:227` (`origin/main`) | The live widget adds a static SURVIVED heading after the final plan; the tested sweep renderer is separate. |
| 2d7661bb2b35198a | true | `crates/squad-tui/tests/fx_meter.rs:68` (`origin/main`) | Tests cover authoritative heat, pending spend and compact layout. |
| ddc6395b354152eb | true | `crates/squad-tui/tests/fx_pick.rs:115` (`origin/main`) | Fixtures cover candidate accents, rejection, clearing and static restore. |
| 685c0e519c853fc4 | true | `crates/squad-tui/tests/fx_banner.rs:307` (`origin/main`) | Shared tests exercise banner disablement, static labels and first output settlement. |
| 0fa17f7b406a2332 | false | `crates/squad-tui/src/ui_fx.rs:572` (`origin/main`) | The report supplies the stored estimate and quiet message; the live cue handler skips estimate animation. |
| f4658dfa373ba65e | true | `crates/squad-tui/src/fx/banner.rs:395` (`origin/main`) | Position subtracts four cells per elapsed second during the drift. |
| c525fedfd172d229 | false | `crates/squad-tui/src/ui_fx.rs:572` (`origin/main`) | The standalone Census effect protects text, but the live estimate cue is skipped. |
| de39664f6b6b2dd4 | not a claim | `docs/prd/07-tui-effects-and-motion.md:289` (`93a71f277`) | Table headings. |
| e561f022768965f0 | false | `crates/squad-protocol/tests/contract_regressions.rs:6` (`a31fc25a7`) | The M6 evidence uses protocol contract regressions and parser-module tests under different paths. |
| 4d2a51a1c8b3f082 | true | `crates/squad-protocol/tests/config.rs:710` (`a31fc25a7`) | The test covers defaults, accepted FX values and banner modes. |
| e775d033408b31fb | false | `crates/squad-core/tests/census_workflows.rs:550` (`a31fc25a7`) | Persisted precedence is exercised in census workflows; the named core test file is absent. |
| 64e3a0179f0b887a | false | `crates/squad-core/tests/tournament_workflows.rs:582` (`a31fc25a7`) | Tournament workflows cover admission; parser cases live in the parser module. |
| a0ff1876915418c4 | false | `crates/squad-core/tests/grill_workflows.rs:704` (`origin/main`) | The workflow tests quote selection; parser and configuration tests supply other parts of the claimed coverage. |
| 1d71be9553df6678 | true | `crates/squad-core/tests/census_workflows.rs:684` (`a31fc25a7`) | Workflows cover plan selection and pass sequencing; protocol carries the eight-omission limit. |
| 2ae7a66890da84fc | false | `crates/squad-store/tests/storage_lifecycle.rs:6` (`a31fc25a7`) | Lifecycle tests cover retained history and clearing; the named storage.rs is absent. |
| b479c14b4276b48d | false | `crates/squad-core/tests/limits_new_modes.rs:42` (`origin/main`) | Limits and shedding use dedicated suites with separate coverage. |
| d1b83b54dc55a7ec | false | `crates/squad-tui/tests/actions_retry_stop.rs:101` (`origin/main`) | Targeted stop and Escape action tests are separate from the core stop-fencing matrix. |
| d40621cbb084234a | true | `crates/squad-cli/tests/m6_setup.rs:2` (`a31fc25a7`) | The dedicated audit asserts the exact example and setup behavior. |
| 46f40c04972d2b74 | true | `docs/reports/v1.0.0-release-rehearsal/evidence/plan.json:31` (`origin/test/v1.0.0-release-rehearsal`) | Retained dist plan enumerates the global artifacts. |
| d139ff4366ffb6e0 | true | `docs/reports/v1.0.0-release-rehearsal.md:42` (`origin/test/v1.0.0-release-rehearsal`) | Rehearsal distinguishes weak references from the hard floor. |
| 4f81964127a22067 | false | `crates/squad-cli/tests/pty.rs:2232` (`origin/main`) | Empty-field q types a letter and Esc opens quit choices. |
| 1ab6b9517c82d465 | unverifiable | `docs/reports/v1.0.0-release-rehearsal/evidence/ci-baseline-command.sh:13` (`origin/test/v1.0.0-release-rehearsal`) | The retained command verifies the baseline container only. |
| 5e443ad107409c75 | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:27` (`origin/main`) | Retained reopen receipt records a successful exit and before/after state. |
| e32f0153a255b7a1 | true | `docs/prd/milestones/v0.2.0-integration.md:211` (`origin/main`) | Integration records automatic reconciliation of the two generation receipts. |
| 614277085844a524 | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:20` (`origin/main`) | Structured accounting snapshot records both amounts. |
| c4f3785512080d79 | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:30` (`origin/main`) | Structured repair receipt records twelve attempts with settled spend and zero hold. |
| c3ca0f608447a140 | true | `crates/squad-cli/src/env-help.md:33` (`origin/main`) | The environment reference has no context-limit override; the error choice itself is an open question. |
| d0bc99a53b9ce8e0 | false | `NOTICE:6` (`origin/main`) | The shipped fonts are Standard and Small and their provenance is in NOTICE. |
| 129e6a6207bdda02 | not a claim | `docs/prd/open-questions.md:14` (`93a71f277`) | Open measurement and policy question. |
| b3f1e5f70c27e6ca | true | `crates/squad-cli/src/doctor.rs:80` (`origin/main`) | Offline diagnostics and environment output are implemented, with online checks in the same module. |
