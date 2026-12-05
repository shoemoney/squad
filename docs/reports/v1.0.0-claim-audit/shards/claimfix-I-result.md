| id | verdict | evidence file:line | one-line note |
| --- | --- | --- | --- |
| 1a29a814b555283c | false | `docs/reports/perf-dirty-cards-2026-11-27/workflow-45935575586/spike.log:3`; `docs/performance.md:124,347`; `docs/reports/v0.2.0-integration-step5/twelve-streams.log:3` | The receipts verify five-minute real-widget gates on both platforms and a five-minute spike on macOS. The tracked Linux spike is 30 seconds. |
| 5dda18467bbc8d72 | true | `crates/squad-core/src/banner/fonts/README.md:1`; `crates/squad-tui/tests/fx_banner.rs:145`; `crates/squad-tui/tests/m4b_export_audit.rs:20` | The font provenance is in core and the renderer and exports use its banner output. |
| 0635def8978e95e2 | true | `docs/reports/perf-dirty-cards-2026-11-27/workflow-45935575586/spike.log:3,4,5` | The optimized five-minute macOS spike passes at both named viewports and records keys, scrolls, resize and all four thresholds. |
| 994f370da4748ac4 | true | `crates/squad-tui/src/help/bindings.rs:391`; `crates/squad-tui/src/ui.rs:814`; `crates/squad-tui/tests/m4b_recovery_audit.rs:12` | The recipient recall binding, pending composer label and rejection recovery are present. |
| c5857ceb91f30f9d | true | `crates/squad-tui/src/widgets/completion.rs:1`; `crates/squad-tui/src/validation.rs:1` | Completion supports the forms and validation uses the shared parser. |
| 0afb1b30f5ba9d34 | true | `crates/squad-tui/src/widgets/completion.rs:182` | Both census assignment forms are in the shared-command completion path. |
| 6bdbd2dce28eff17 | false | `crates/squad-tui/src/session.rs:1722`; `crates/squad-tui/tests/contest_actions.rs:283` | The 50 ms deadline is set by the session reducer and the cards are covered by contest tests. |
| 994cf549f593d758 | true | `crates/squad-tui/tests/fx_palette.rs:4,26,226` | Palette tests cover canonical member and body colours, tier snapshots and mono. |
| c76a6995144f886b | false | `crates/squad-tui/tests/fx_meter.rs:68,143,196,228`; `crates/squad-store/tests/daily_spend.rs:1` | Spend coverage is split across meter and store tests. |
| 79d99d55f87902d5 | false | `crates/squad-tui/src/fx/banner.rs:70`; `crates/squad-core/src/banner/fonts/README.md:1` | The shared banner integration lives under fx and the font files live in core. |
| 8f2e51502cc4e4cd | true | `crates/squad-tui/tests/m4b_export_audit.rs:20,33`; `crates/squad-core/src/export/mod.rs:1044` | The TUI checks byte equality for Grill export and core renders the attributed appendix. |
| 6d087fdf5aadec8e | true | `crates/squad-tui/tests/preflight.rs:235` | The post-pick test asserts the selected sources, judging and billing text. |
| d61c82b5e314e9cf | true | `crates/squad-tui/src/widgets/census.rs:75`; `crates/squad-tui/tests/census.rs:11` | The census widget renders the continuation action and tests committed states. |
| d7fa06b128889342 | true | `crates/squad-tui/tests/m4b_fx_input_audit.rs:113`; `crates/squad-tui/tests/preflight.rs:235`; `crates/squad-tui/tests/contest_actions.rs:38` | The named follow-up suites exercise the pending-pick action path. |
| 70a0c601146f7dcb | false | `docs/performance.md:124,347`; `docs/reports/perf-dirty-cards-2026-11-27/workflow-45935575586/composed.log:5` | The November 27 macOS workflow retained passing results at all three composed viewports. |
| af84cc69c82fdbf1 | false | `crates/squad-tui/tests/census.rs:11,96`; `crates/squad-tui/tests/fx_census.rs:59,82,101` | The census and effects tests split static report and partial-output coverage. |
| 5a47a51b4c19f415 | true | `crates/squad-tui/tests/m4b_recovery_audit.rs:12`; `crates/squad-tui/tests/contest_actions.rs:324` | The parenthetical points to the recovery and incomplete-report assertions. |
| 6eb306f2eda4d222 | true | `crates/squad-tui/src/fx/caps.rs:237`; `crates/squad-tui/tests/fx_caps.rs:6,37,96` | Capability tests check explicit and automatic levels, environment precedence and the probe deadline. |
| a45c5e362e77318f | true | `crates/squad-tui/tests/fx_palette.rs:26,53,84,106` | Tests cover interpolation, extended slots, tier snapshots and reduced-colour mapping. |
| b00eb4b855b7d86c | false | `crates/squad-tui/tests/fx_caps.rs:6`; `crates/squad-tui/tests/fx_palette.rs:4` | The capability and mapping assertions live in separate test files. |
| e5216380c11b1ae8 | false | `crates/squad-tui/src/fx/cue.rs:5,42,194`; `crates/squad-tui/src/session.rs:95`; `crates/squad-protocol/src/requests.rs:214` | The TUI tags delivery in session code and queues live notices without a protocol origin field. |
| 27edc51815b7f70f | true | `crates/squad-tui/Cargo.toml:23`; `crates/squad-tui/src/fx/banner.rs:70`; `crates/squad-core/src/banner/fonts/README.md:1` | TachyonFX is a TUI dependency and FIGlet assets belong to core. |
| f55109e3f546e6d5 | false | `crates/squad-tui/src/session.rs:1935,2584`; `crates/squad-tui/src/widgets/grill.rs:324`; `crates/squad-tui/src/widgets/tournament_events.rs:182`; `crates/squad-tui/src/fx/cue.rs:194` | Daily-spend and pick cues come from the session. The Grill and Tournament widgets derive their respective cues. |
| 11e0788563727fee | true | `crates/squad-tui/src/fx/governor.rs:45,79`; `crates/squad-tui/tests/fx_governor.rs:1` | The governor computes an EWMA and waits three seconds before recovery. |
| 005c1dfb2c5d3758 | false | `crates/squad-tui/src/event_loop.rs:337`; `crates/squad-tui/tests/m6_effects.rs:12,36`; `crates/squad-tui/tests/event_loop_shell.rs:80` | The five-second test expects one initial draw with effects off or no colour. The shell test covers feed batching. |
| 4c123e34bf391e0f | true | `docs/reports/perf-dirty-cards-2026-11-27/workflow-45935575586/fx-frame.log:5` | The recorded full-catalogue warm mean is 5.608 ms. |
| 25fd26573cb7c204 | true | `crates/squad-tui/tests/fx_chrome.rs:49,77,81` | Chrome storyboard snapshots include roster, quit and resize frames. |
| 04233dfe4091a585 | true | `crates/squad-tui/tests/fx_status.rs:13,39` | The storyboard covers the status effects and the throughput test uses a real rolling rate. |
| b55bcabd4919863b | true | `crates/squad-tui/tests/fx_bubble.rs:54,119,138` | Storyboard and dedicated checks cover the four bubble treatments. |
| f90408c5aca122c2 | true | `crates/squad-tui/tests/fx_dispatch.rs:30,81,162` | Dispatch storyboards cover launch, burst and quote treatments and narrow fallbacks. |
| 9c755011536fc705 | true | `crates/squad-tui/tests/fx_command.rs:30,66,118` | The command tests check the cut and preserve protected glyphs until it. |
| edebd80c67d24d02 | true | `crates/squad-tui/tests/fx_particles.rs:16,40,56` | Particle tests cover bounded seeded reuse, gravity and protected or occupied cells. |
| 955196d1392dc7c4 | true | `crates/squad-tui/src/fx/debate.rs:1`; `crates/squad-tui/tests/fx_debate.rs:1` | The four debate treatments have storyboard coverage. |
| a4052ef2335c2f4d | true | `crates/squad-tui/tests/fx_filter.rs:5,86` | The filters have reduced-colour, no-colour and storyboard coverage. |
| a5453de3ce7d5467 | true | `crates/squad-tui/src/fx/banner.rs:70`; `crates/squad-tui/tests/fx_banner.rs:145,379` | The banner uses core render output, tests its cache keys and settles on live output. |
| 660ac3e94328a7c9 | true | `crates/squad-tui/tests/fx_banner.rs:12,18,61` | The storyboard iterates the named times, viewports and tiers. |
| b71ed98ed5d82560 | true | `crates/squad-tui/tests/fx_banner.rs:236,379` | The verdict is keyed to judging and early output settles the banner. |
| 4e69f2c55fc71fd8 | true | `crates/squad-tui/tests/fx_verdict.rs:61,113` | The storyboard covers the variants and a tie test requires a verdict winner. |
| 4b87bbb7683e2b2c | true | `crates/squad-tui/examples/fx_reel.rs:1` | The example scripts a canned recording sequence. |
| 0c3dfbe4be8e8fe6 | true | `crates/squad-tui/tests/fx_meter.rs:31,68,143,196` | The meter tests cover threshold and spend transitions, reservation replacement and snapshots. |
| 2ee3d87a5519faa6 | true | `crates/squad-tui/tests/fx_grill.rs:85,103,130` | The Grill fixtures cover treatment frames, glyph settlement and authoritative completion. |
| 7e1c6a189bf46b9e | false | `crates/squad-tui/tests/fx_grill.rs:85,103,130` | The file checks treatments and failure rendering with fixture state. |
| 167ce7dacf70eb04 | false | `crates/squad-tui/tests/fx_pick.rs:50,115,162`; `crates/squad-tui/tests/contest_actions.rs:38` | Ordinary-chat routing is tested separately from the highlight and replay snapshots. |
| 36fe87ca12e7cea2 | false | `docs/performance.md:124,347`; `crates/squad-tui/tests/m6_effects.rs:12` | The November 27 macOS workflow includes the five-minute composed benchmark and separate frame and invariant runs. |
| cbef253123c7763f | false | `crates/squad-tui/src/fx/cue.rs:50`; `crates/squad-tui/src/session.rs:2117,2210,2314,2637`; `origin/release-1.0.0:crates/squad-tui/src/ui_fx.rs:572` | The reducer emits committed report and mode notices. A committed census estimate renders without a dedicated cue. |
| d93337177d4d72a4 | true | `crates/squad-tui/tests/fx_crosscheck.rs:94,120`; `crates/squad-tui/tests/fx_probe.rs:88,114` | The tests check deduplication, supersession and lifecycle settlement over retained results. |
| d9d6604968320993 | true | `crates/squad-tui/tests/fx_banner.rs:103,307,379` | Four mode banners, disabled mode, step labels and early settlement are exercised. |
| 41de542476b0ea4d | false | `crates/squad-tui/src/session.rs:2637`; `crates/squad-tui/tests/fx_census.rs:59,82`; `origin/release-1.0.0:crates/squad-tui/src/ui_fx.rs:572` | The effect and interpolation tests exist. The shipped Census report uses the stored estimate directly. |
| acb9804566cb6e43 | true | `crates/squad-tui/tests/fx_census.rs:59,82` | Storyboard covers unavailable estimates and endpoint tests allow rising ranges. |
| 012315b2affc4a65 | true | `crates/squad-tui/tests/fx_census.rs:101` | Lifecycle checks use the partial static fixture across effect levels. |
| bad78c5b9f0fc2d0 | true | `crates/squad-tui/tests/fx_crosscheck.rs:60,79,94` | The grid fixture and audit check bounded ordered fills without altering cell text. |
| 89f844ec07b43a3c | true | `crates/squad-tui/tests/fx_crosscheck.rs:94,120` | Batches, supersession and lifecycle cases are covered. |
| 76c4bfc39fc50aa8 | true | `crates/squad-tui/tests/fx_survey.rs:46,65,87` | The fixture and revote tests keep report text and distinguish absent votes. |
| 7c15332656dcfde1 | true | `crates/squad-tui/tests/fx_survey.rs:87,111` | Tally supersession and partial narrow lifecycle cases are exercised. |
| 92a43f0469513782 | true | `crates/squad-tui/src/fx/probe.rs:1`; `crates/squad-tui/tests/fx_probe.rs:76,88` | The trace uses ordered connectors and avoids drawing into node text. |
| 6715a298ae7271d8 | true | `crates/squad-tui/tests/fx_probe.rs:51,76` | The storyboard retains the report's textual outcomes and notices. |
| c64f2795636c9a9d | true | `crates/squad-tui/tests/fx_probe.rs:88,114` | The rejected-output and lifecycle fixtures exercise partial trees and narrow wrapping. |
| 5eb480e4d23b5365 | false | `docs/reports/perf-dirty-cards-2026-11-27/workflow-45935575586/fx-frame.log:5`; `crates/squad-tui/benches/fx_frame.rs:1` | The under-6-ms macOS catalogue receipt exists. The composed and catalogue workloads are separate. |
| a8fd85d1770a99e3 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:3,6` | The November 26 scaffold report records the private directory and concurrency. The host execution itself is unavailable. |
| b73683a471b90cf4 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:17` | The report names a private dev2 log directory whose contents cannot be checked here. |
| 196eb1e1ab47e794 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:20` | The November 26 scaffold report gives the serial rerun duration and count. The raw log was not retained in Git. |
| ed1805c540828d70 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:25` | The November 26 report records the Nextest totals and duration without a tracked runner log. |
| 902fb3c975bc0d33 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:52` | The November 26 report records the old cutoff and observation. Later fixture code cannot verify that timing. |
| 5ba8842af8f0f08e | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:56` | The report records the finished-mode run and doc-test result. Their raw logs are external. |
| 726f9ccc735d7236 | true | `crates/squad-core/tests/rank_workflows.rs:661,666` | Public OneShot tests cover completion and export and one private member repair. |
| fbc3470983a1a207 | true | `origin/release-v0.2.0:crates/squad-core/tests/agents_accounting.rs:388,391,397,436` | The release-branch fixture establishes a $0.583480 hold, cancels and clears, then verifies the cancelled attempt. |
| 951409d602fe9e44 | true | `origin/release-v0.2.0:crates/squad-core/tests/agents_accounting.rs:407,425,428` | The release-branch regression asserts an exact $0.014226 settlement and no captured provider completion requests. |
| 718dbc72c3f6b388 | true | `origin/release-v0.2.0:crates/squad-core/tests/bass_ackwards_prd_tallies.rs:38`; `docs/prd/milestones/v0.2.0-integration.md:85` | The dated integration records the staged override and the release regression asserts 29 calls and 63 reserved attempts. |
| c61e2c70dec659dc | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:92` | The report retains the gate total, skips and runtime. The native gate logs are external. |
| c636c47b516e815f | true | `docs/live-smoke-2026-11-26-v0.2.0.md:46` | The release evidence independently lists the two settled totals and zero holds or unknown calls. |
| 4f71af889e927abf | not a claim | `docs/prd/milestones/v0.2.0-integration.md:104,110` | This is the plan for the next paid smoke group. |
| 04b4eddac8d67599 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:120` | The report names source 8bade6d and supplies the totals. The actual runner log is external. |
| 990f6ea3f4e72095 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:19` | The release smoke table retains both source-bound costs and times. |
| af45f947dcb1ccf2 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:19,81` | The release smoke record lists the eight outcomes and $6.379471 subtotal. |
| 0a76a27cf0ead346 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:142` | The build's private binary location cannot be verified from Git. |
| 8fc8af3b5f3b9281 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:25,61` | Readback paused for a human with one continuation hold and no unknown charges. |
| de9cd066628c7005 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:26` | The release smoke record describes the default executor and settled Tune run. |
| e561536c2df18122 | true | `docs/reports/perf-dirty-cards-2026-11-27/workflow-45935575586/composed.log:5,9,13` | The accepted workflow retained the three exact p95 values. |
| ea216c516d0b1476 | true | `docs/reports/v0.2.0-integration-step5/composed.log:5,9,13` | The integrated release benchmark retains the three passing p95 values. |
| 2b607e1e0714d514 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:88` | The source-stamped Negotiate receipt identifies the default rehearsal. |
| 06525d4ebc0a7180 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:28,88` | The smoke receipt records the outcome, cost, time and completed work. |
| a069fc7cadd272c3 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:88` | The detailed Negotiate receipt reports table outcomes and budget. |
| 8e49a726e3a99217 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:28,88` | The receipt records the initial hold and settled zero ledger. |
| 573015922becddf5 | true | `docs/live-smoke-2026-11-26-v0.2.0.md:81` | The nine-room subtotal is $7.970795. |
| 680f18516050239f | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:3,15` | The machine-readable before and after ledger gives both totals. |
| f58ee6452d3325a9 | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:3,15,24` | Attempts stayed at twelve and the partial settlement retained one hold. |
| c65dca24dc188beb | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:30` | The pre-dispatch Account repair retained $0.151144 spent and zero held or unknown. |
| 318947a0609080d1 | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:29` | The reconciliation receipt names the private evidence directory. |
| be469e570612c35c | true | `docs/prd/milestones/v0.2.0-integration.md:221` | The d4f0225c5 integration record identifies the duplicate and fixture repair. |
| 051f87c80f6aa914 | unverifiable | `docs/prd/milestones/v0.2.0-integration.md:224` | The dated report records the seven passes. The gate log is external. |
| bb9ca3e8429e9dbb | true | `docs/live-smoke-2026-11-27-debug.md:24,29`; `docs/reports/v0.2.0-debug-fixture/README.md:1` | The source-stamped release build and six-member black-box smoke are recorded. |
| cac987361099d335 | true | `docs/live-smoke-2026-11-27-debug.md:41,44,45` | The source-bound smoke records cost, runtime and initial and final ledger state. |
| 10e12aa8445a7bec | true | `docs/live-smoke-2026-11-26-v0.2.0.md:81`; `docs/live-smoke-2026-11-27-debug.md:1` | The settled Debug spend is included in the ten-room subtotal. |
| 80a71c328aaca906 | false | `crates/squad-core/src/router/debates.rs:55,144` | The debate router prepares and transitions state with shared routing owning admission. |
| 8e1e20d01a75e040 | true | `crates/squad-agents/src/judge.rs:47,142`; `crates/squad-core/tests/tournament_workflows.rs:216` | The judge attempt path applies the limit and the workflow accepts the second repair. |
| 96aad204f5ed7ef2 | false | `crates/squad-core/tests/tournament_workflows.rs:18,503` | The provider captures live in the workflow suite. |
| bcf52ffad5c60590 | false | `crates/squad-core/tests/tournament_workflows.rs:18,216` | The tournament workflow suite covers blindness and repair. |
| 706dd457d24d3998 | false | `crates/squad-core/tests/tournament_workflows.rs:216,254`; `crates/squad-protocol/tests/tournament.rs:1` | The cases are split between workflow and canonical protocol tests. |
| 593e8598b0e76736 | false | `crates/squad-core/tests/census_workflows.rs:360`; `crates/squad-core/src/orchestrator/census.rs:115,180` | The Census workflow and report code are the implementation evidence. |
| b94fb1f9196bac9e | false | `crates/squad-core/tests/census_workflows.rs:360,623`; `crates/squad-protocol/tests/census.rs:4,36` | Census workflow and protocol suites split orchestration and validation. |
| ac6bb1f1d63f7804 | false | `crates/squad-core/tests/survey_workflows.rs:429,1080,1301`; `crates/squad-core/tests/survey_tallies.rs:1` | Survey workflow and tally tests cover the report and private ballots. |
| 679585d3f8996af8 | false | `crates/squad-store/src/clear.rs:66`; `crates/squad-core/tests/orchestrator/judge.rs:101` | The store clear transaction deletes score records. |
| d785fc6623ae36b6 | true | `crates/squad-core/tests/orchestrator/judge.rs:262,363`; `crates/squad-core/tests/room_judge.rs:211` | The manual path reuses retained turns and requests one judge call. |
| e49f3e84f9d80662 | false | `crates/squad-core/tests/grill_workflows.rs:548,704` | The shipped suite has named question-first and quoted-plan cases. |
| 4c156e2a75cbcadd | false | `crates/squad-store/src/grill.rs:173,204` | The Grill store module implements projection and input selection. |
| dfa858934e2d55bf | false | `crates/squad-core/src/router/census.rs:195`; `crates/squad-core/tests/census_workflows.rs:623,757` | Census source selection and settings freezing are in router preparation. |
| 4c758b932e08185b | false | `crates/squad-protocol/tests/census.rs:4,36,45` | Census protocol fixtures live in the per-mode suite. |
| e67368e0b2b39087 | false | `crates/squad-store/tests/census.rs:4,44`; `crates/squad-core/src/orchestrator/census.rs:115` | The store file tests migrations and active claims. |
| 9005c5a7ec9300dd | false | `crates/squad-core/src/orchestrator/census.rs:180,268`; `crates/squad-core/src/router/census.rs:517` | The core computes the range endpoints and the router handles continuation. |
| 781554d9fb265e68 | false | `crates/squad-protocol/tests/crosscheck.rs:4,23,46` | The per-mode suite covers the corresponding Crosscheck validator cases. |
| 7c84179529317e45 | true | `crates/squad-core/src/orchestrator/crosscheck.rs:10`; `crates/squad-core/src/router/crosscheck.rs:990,1005` | The routing seed, cell origin and post-completion acceptance are part of Crosscheck state. |
| f710f0f158ee5d5a | false | `crates/squad-protocol/tests/survey.rs:4,36,69,100` | Survey fixtures are in a dedicated suite. |
| e04c3fe49d43431f | false | `crates/squad-store/tests/survey.rs:4,65`; `crates/squad-core/tests/survey_workflows.rs:1301` | The store suite checks migration constraints and active claims. |
| b81e8ef4d684e164 | false | `crates/squad-protocol/tests/probe.rs:29,70,88` | The per-mode suite tests predictions, tree references and forbidden authority. |
| b7354f782d55b656 | true | `crates/squad-tui/src/now_what.rs:2320,2340,2376` | The confirmation constructs the patched-plan label and appends finding counts. |
| 85c3700308ad8fb0 | true | `crates/squad-tui/src/plan_chain.rs:286,300` | The disposition parser recognizes fixed and accepted findings and retains unresolved ones. |
| b23c409bdba33688 | not a claim | `docs/plans/v0.8.0-guided.md:67,71` | This is a standing product requirement in the plan. |
| a701550ea6ca2863 | not a claim | `docs/plans/v0.8.0-guided.md:67,79` | This is the milestone's context-recovery requirement. |
| 3bf27712d540953f | true | `origin/integration/v0.8.0-rc1:crates/squad-core/src/router/negative_nancy.rs:83,97`; `origin/integration/v0.8.0-rc1:crates/squad-core/src/orchestrator/negative_nancy.rs:104` | The release candidate budgets twice the configured attack rounds and assigns a revision to the selected author. |
| 370799a23ebc86f2 | not a claim | `docs/plans/v0.8.0-guided.md:89,94` | This Done when entry specifies the intended budget and retry contract. |
| c2843084832403b3 | not a claim | `docs/plans/v0.8.0-guided.md:99,101` | The Done when entry is the menu design requirement. |
| a49a831323e22f60 | false | `origin/integration/v0.8.0-rc1:crates/squad-tui/src/guided.rs:29,365` | The guided classifier assigns each mode to Build or Break with no More door. |
| d4cd811d81bb5de7 | true | `origin/integration/v0.8.0-rc1:crates/squad-tui/src/guided.rs:15,249,683`; `crates/squad-cli/src/args.rs:29` | The implementation persists the preference, counts completed contests and offers the shortcut mode. |
| 4da1c92df2850a27 | false | `origin/integration/v0.8.0-rc1:crates/squad-cli/src/mcp/backend/modes.rs:315,408,436` | The release candidate accepts an explicit rounds value for Nancy and Grill only. |
| d072a5063eebf9c2 | unverifiable | `docs/e2e/tui-slice-b-report.md:30` | The December 3 report records local cleanup. The historical directory and service state cannot be independently checked. |
| fb6cd359d9ff9e5d | true | `2ef94ee02:crates/squad-tui/src/widgets/help.rs:394` | The December 3 fix prioritizes status details before the guided menu help. |
| 63b00fbf4dbb7609 | true | `crates/squad-tui/src/app.rs:324`; `crates/squad-tui/src/help/content/room.rs:312` | The app resolves the Patch help context during admitted follow-up work. |
| 5b47b2a40e412016 | true | `crates/squad-tui/src/help/content/room.rs:318`; `docs/e2e/features-tui.md:312` | The exact binding appears in help and the report identifies its Patch PTY journey. |
| b24143a38680243d | true | `crates/squad-tui/src/help/content/room.rs:320`; `docs/e2e/features-tui.md:310` | The help text and Patch-interrupt PTY inventory match. |
| f345d77dc25dee72 | not a claim | `docs/e2e/validation-mcp-data-native.json:2` | The paragraph describes the exact-head receipt procedure and explicitly reserves the verdict for the gate. |
| a0a4f56c7dbd947c | true | `docs/e2e/results-mcp-data-lifecycle-qualification.json:85,97,101`; `scripts/e2e/delete_proofs.py:100` | Qualification records the confirmed, interactive and file-policy deletion passes. The proof also asserts ledger preservation. |
| 2ae3d6d5358aaf12 | true | `scripts/e2e/mcp_data.py:1144,2395` | The roster scenario asserts prices and zero spend and reservation, and the mapping requires both transports. |
| 0752d9aa085fa8f1 | true | `scripts/e2e/delete_proofs.py:121` | The binary proof checks export, MCP and send refusals and verifies the database was not recreated. |
| 556e57b2ca9f0b30 | true | `crates/squad-cli/src/mcp/backend/modes.rs:117`; `crates/squad-cli/src/mcp/tasks.rs:109`; `scripts/e2e/dev_proofs.py:20,46` | Both marker names match the hooks required by the development proofs. |
| 624e290731fcacbf | true | `docs/release/RELEASING.md:295`; `origin/release-1.0.0:.github/workflows/release.yml:54` | The release target uses Ubuntu 22.04 and the runbook states the GLIBC_2.35 floor. |
| 693d6faf5c176df9 | true | `origin/release-1.0.0:scripts/release/verify_release.py:45`; `docs/reports/post-release-verification-2026-12-03/archive-rehearsed/REPORT.md:18` | The flag is opt-in and the December 3 archive rehearsal records a loopback-only smoke. |
| 648e712e12e9efd4 | not a claim | `docs/plans/after-v1-todo.md:43` | This is a proposal for optional post-release distribution. |
