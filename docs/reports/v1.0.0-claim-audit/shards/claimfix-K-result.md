| id | verdict | evidence file:line | one-line note |
|---|---|---|---|
| 1eb1ca7a88c772ea | true | `crates/squad-cli/src/main.rs:46`; `crates/squad-core/src/room.rs:965` | Single executable entry point and in-process room handle. |
| 5a52129e1f74cd84 | true | `crates/squad-protocol/src/config.rs:417`; `crates/squad-protocol/src/config.rs:597` | Default roster and roster key parsing are implemented in shared configuration. |
| 26388fe225faff64 | false | `crates/squad-protocol/src/constants.rs:116`; `crates/squad-protocol/src/config.rs:900` | Shared constants define many limits, but reasoning effort is also configurable. |
| aa019a02d6575ad2 | not a claim | `docs/prd/10-hardening-and-launch.md:53` | Environment acceptance checklist. |
| 5a47792386626a47 | not a claim | `docs/prd/10-hardening-and-launch.md:57` | Specifies the target test environment. |
| e4a64a6497422707 | not a claim | `docs/prd/10-hardening-and-launch.md:61` | Fan-out acceptance target. |
| dc0972291a7ca9a0 | not a claim | `docs/prd/10-hardening-and-launch.md:62` | Streaming overhead acceptance target. |
| 75437503af43d522 | not a claim | `docs/prd/10-hardening-and-launch.md:63` | Live first-token objective. |
| 9c16358414111d5b | not a claim | `docs/prd/10-hardening-and-launch.md:64` | Deterministic first-token acceptance target. |
| 2c448c9301669395 | not a claim | `docs/prd/10-hardening-and-launch.md:65` | Replay acceptance target. |
| 8b56b06dc411892c | not a claim | `docs/prd/10-hardening-and-launch.md:66` | Streaming memory acceptance target. |
| 06e14a299efbe132 | not a claim | `docs/prd/10-hardening-and-launch.md:67` | Transcript memory acceptance target. |
| 65789785e7309d91 | not a claim | `docs/prd/10-hardening-and-launch.md:69` | Benchmark procedure and acceptance requirements. |
| 4b9dd340464ceff2 | not a claim | `docs/prd/10-hardening-and-launch.md:71` | Defines the intended fixture and coverage. |
| a683e89ca136d633 | not a claim | `docs/prd/10-hardening-and-launch.md:73` | Proposed performance gate. |
| d1aa2b06758e66e7 | false | `crates/squad-store/src/clear.rs:66`; `crates/squad-core/src/router/mod.rs:945`; `crates/squad-cli/src/sessions.rs:1267` | Clear resets saved content and vacuums, while session deletion is a separate action. |
| d6ef3734f9715a1e | not a claim | `docs/prd/10-hardening-and-launch.md:102` | Prescribes an isolation test. |
| 059888bc619f41f4 | not a claim | `crates/squad-agents/tests/isolation.rs:4` | Prescribes compile-fail coverage. |
| 2fc82658e13ff0cc | not a claim | `docs/prd/10-hardening-and-launch.md:115` | Prescribes held-work verification. |
| 044a415f91212ecd | not a claim | `docs/prd/10-hardening-and-launch.md:128` | Defines the intended canonical fixture. |
| 2c03443d41206255 | not a claim | `docs/prd/10-hardening-and-launch.md:134` | Contest acceptance checklist. |
| 9c24646e55a71cdf | not a claim | `docs/prd/10-hardening-and-launch.md:145` | Round scoring acceptance checklist. |
| 0d2ce60e4b21bc83 | not a claim | `docs/prd/10-hardening-and-launch.md:151` | Tournament acceptance checklist. |
| c61bf7e0183455d0 | not a claim | `docs/prd/10-hardening-and-launch.md:152` | Grill acceptance checklist. |
| f90074b1ff227dd2 | not a claim | `docs/prd/10-hardening-and-launch.md:160` | Specifies census acceptance coverage. |
| ac5fce628bcc3353 | not a claim | `docs/prd/10-hardening-and-launch.md:170` | Requests scorecard assertions and snapshots. |
| bcee2ff23e62bca6 | not a claim | `crates/squad-tui/tests/fx_pick.rs:50` | Prescribes pick-screen checks. |
| 746712b3382078bf | true | `crates/squad-tui/src/event_loop.rs:337` | Effects wake scheduling is in the TUI loop. |
| a4b56c40c331189b | not a claim | `docs/prd/10-hardening-and-launch.md:186` | Observability requirements. |
| c2b3247be52c6c10 | not a claim | `crates/squad-protocol/src/config.rs:797` | Prescribes accounting and display behavior with configured defaults. |
| 7d2a253b9a290a13 | true | `crates/squad-core/tests/orchestrator/admission.rs:333` | Debate preflight test compares round-judge reservation against runtime. |
| b77830c5317e72b5 | true | `crates/squad-core/src/router/census.rs:609`; `crates/squad-core/src/router/crosscheck.rs:295`; `crates/squad-core/src/router/survey.rs:276`; `crates/squad-core/src/router/probe.rs:262` | The four admission paths compute planned calls separately from reservations. |
| f4dfa6c8e64ab401 | true | `crates/squad-agents/src/accounting.rs:161`; `crates/squad-store/src/accounting.rs:44` | Usage reconciliation merges into the original attempt and accounting retains uncertainty. |
| c3ad3761aeb6eee6 | false | `crates/squad-store/src/accounting.rs:205`; `crates/squad-store/src/accounting.rs:210` | The live daily-cap error can include held reservations and additional context. |
| 2076c29912cb7e46 | not a claim | `docs/prd/10-hardening-and-launch.md:227` | Setup acceptance checklist. |
| 9559b6858160f231 | not a claim | `crates/squad-tui/tests/m6_terminal_safety.rs:70` | Prescribes literal-paste and key safety checks. |
| e0c6368ed47821d5 | true | `crates/squad-core/src/orchestrator/stop.rs:33`; `crates/squad-core/tests/agents_judge.rs:95` | Stop uses shared cancellation and has a round-judge cancellation regression. |
| 5ca589f559d56271 | true | `crates/squad-protocol/src/constants.rs:116`; `crates/squad-core/tests/agents_judge.rs:147` | Round scoring has a two-attempt budget and exhaustion coverage. |
| 857d3011d9b23e9c | not a claim | `docs/prd/10-hardening-and-launch.md:277` | Risk assessment and planned mitigations. |
| 6a0200a5ccfbf9fc | not a claim | `docs/prd/10-hardening-and-launch.md:291` | Release acceptance requirements. |
| 6f1f7171922fbb8e | not a claim | `docs/prd/10-hardening-and-launch.md:295` | Documentation tasks. |
| 6c62115d427b642c | not a claim | `docs/prd/10-hardening-and-launch.md:297` | Documentation and environment verification tasks. |
| 98c020d1b34f8a4d | not a claim | `docs/prd/10-hardening-and-launch.md:301` | Clean-install acceptance checklist. |
| e22bdf7af63e6cf6 | not a claim | `crates/squad-cli/tests/export.rs:193` | Prescribes export verification across entry points. |
| 14633ceeae586b6a | not a claim | `docs/prd/10-hardening-and-launch.md:315` | Storyboard direction. |
| 747e59eafd14dc43 | not a claim | `docs/prd/10-hardening-and-launch.md:317` | Storyboard direction. |
| 5592eaf26bf8d457 | not a claim | `docs/prd/10-hardening-and-launch.md:342` | Roadmap proposal. |
| 7de110753ff70bbd | false | `crates/squad-tui/src/app.rs:2479`; `crates/squad-tui/src/app.rs:2831` | Ctrl+C and transcript q quit. The release key handlers lack an empty-draft Ctrl+D exit. |
| 0b028ce5ab475898 | true | `crates/squad-agents/src/resolver.rs:643`; `crates/squad-core/src/router/mod.rs:591` | Startup resolves model identity and Who reads the roster from room state. |
| c51084ed9976b760 | true | `crates/squad-tui/src/screens.rs:79`; `crates/squad-tui/src/app.rs:2057` | The small-terminal screen reports the dimensions and resize updates the viewport. |
| 5b864ef526811e72 | true | `crates/squad-tui/src/input_events.rs:83`; `crates/squad-tui/tests/composer_grow.rs:236` | Bracketed paste is enabled and oversized paste is rejected. |
| 869749ef68f833bc | not a claim | `docs/prd/06-tui-ratatui.md:312` | Presentation requirement for shared variable controls. |
| d06c6b2be18524cd | not a claim | `crates/squad-tui/tests/m4a_audit.rs:89` | Presentation requirement for census controls. |
| 6882bd64b4a556f1 | not a claim | `docs/prd/06-tui-ratatui.md:346` | Specifies the quote preview interface. |
| 6c914094af843fee | not a claim | `docs/prd/06-tui-ratatui.md:350` | Prescribes separate quoting and debate solution controls. |
| 706567403a1fc216 | false | `crates/squad-tui/src/paid_disclosure.rs:324`; `crates/squad-core/src/router/census.rs:371` | Shipped paid disclosure is conditional rather than a universal pre-start screen. |
| 3099d864c46b7a9c | true | `crates/squad-core/tests/orchestrator/admission.rs:249` | Direct unjudged debate and later final judging are supported. |
| 7934d2882e805032 | not a claim | `crates/squad-tui/src/widgets/pick.rs:194` | Prescribes pick status and banner-off presentation. |
| 636c32b623f1d0c6 | true | `crates/squad-core/src/router/grill.rs:408`; `crates/squad-protocol/src/parser/parser.rs:343` | Direct grill uses typed source selection and prepares a plan for preflight. |
| be559ba7625824ac | not a claim | `docs/prd/06-tui-ratatui.md:465` | Lists required preflight presentation fields. |
| e1f92842181beba8 | not a claim | `docs/prd/06-tui-ratatui.md:480` | Specifies the skipped-work display contract. |
| fe9ccd1cfddffafc | not a claim | `docs/prd/06-tui-ratatui.md:500` | Specifies discovery-curve presentation. |
| 85c67ccc1fb44eea | not a claim | `docs/prd/06-tui-ratatui.md:584` | Introduces banner configuration requirements. |
| b603df8895c35d13 | not a claim | `docs/prd/06-tui-ratatui.md:612` | Specifies authoritative scoreboard projection. |
| 5f42282c909c8027 | true | `crates/squad-store/src/accounting.rs:44`; `crates/squad-cli/src/sessions.rs:125` | Spend is keyed by local day in the saved session database. |
| 02e8e5b9046990ac | not a claim | `docs/prd/06-tui-ratatui.md:632` | Prescribes how shared commands should surface in TUI help. |
| badb44349e2adc2f | true | `crates/squad-store/src/clear.rs:66`; `crates/squad-core/src/router/mod.rs:945` | Clear mutates persisted room data before returning. |
| 36238a247f4822f2 | true | `crates/squad-tui/src/app.rs:696`; `crates/squad-tui/src/app.rs:802`; `crates/squad-core/src/room.rs:965` | The path editor and export handler use the room export result. |
| c8e34aa2a6405dd8 | true | `crates/squad-cli/tests/export.rs:258`; `crates/squad-cli/tests/export.rs:293` | Export preserves round states and fixed presentation. |
| 00376f0a886ef601 | true | `crates/squad-core/tests/tournament_export.rs:7`; `crates/squad-core/tests/export.rs:438` | Typed exports preserve tournament and grill results. |
| 90f91e88d90e0ff6 | true | `crates/squad-core/tests/room_export.rs:143` | The four mode exports share snapshots and are verified live and offline. |
| aa913e7ea682e669 | true | `crates/squad-protocol/src/parser/parser.rs:88` | The roadmap verbs are unavailable. |
| a63a62ea00292a84 | true | `crates/squad-tui/tests/fx_palette.rs:4` | Palette regression covers canonical member colors. |
| 567a24175e534680 | true | `crates/squad-tui/src/fx/level.rs:16`; `crates/squad-tui/src/fx/caps.rs:144` | An explicit level overrides the SSH and synchronized-output defaults. |
| a4d8dadb1ab84a63 | false | `crates/squad-tui/src/app.rs:2598` | Enter may submit even while completion is open. |
| 9af4cd2d17105b91 | false | `crates/squad-tui/src/app.rs:2812`; `crates/squad-tui/src/help/bindings.rs:201` | Page keys scroll and bare End returns to live output. |
| 43857eab5433dfa3 | false | `crates/squad-tui/src/app.rs:2822` | F6 toggles input focus and does not cycle through a participants focus. |
| 7959428280c0d796 | false | `crates/squad-tui/src/app.rs:2641` | Participant details use arrow navigation, with no Enter-to-mention binding. |
| f496217fff59c4b2 | false | `crates/squad-tui/src/input_events.rs:28`; `crates/squad-tui/src/app.rs:2479` | The editor and quit handlers do not implement Ctrl+D as shutdown. |
| f23ae851616cf876 | not a claim | `docs/prd/06-tui-ratatui.md:699` | Prescribes layout snapshot coverage. |
| ab215aa406adbc36 | not a claim | `crates/squad-tui/tests/banners.rs:77` | Specifies banner snapshot coverage. |
| b290dba9136ec6a1 | not a claim | `docs/prd/06-tui-ratatui.md:709` | Effects and renderer acceptance checklist. |
| be512e1408fa8b90 | not a claim | `crates/squad-tui/tests/fx_pick.rs:50` | Specifies question-first pick acceptance coverage. |
| da1dfcef8e6ffb4a | not a claim | `docs/prd/06-tui-ratatui.md:719` | Specifies mode report snapshot coverage. |
| 9ad86dc94b115cae | true | `crates/squad-protocol/src/parser/parser.rs:835`; `crates/squad-core/src/router/crosscheck.rs:1005` | Continuation and residual-risk acceptance use typed control paths. |
| fb1b5bfcec1c4375 | true | `crates/squad-protocol/src/parser/parser.rs:68`; `crates/squad-core/src/router/mod.rs:349` | Shared parser output and errors cross the room boundary. |
| 35764e6805e37b04 | true | `crates/squad-protocol/src/parser/parser.rs:68`; `crates/squad-core/src/room.rs:965` | Protocol owns syntax and types while core owns room operations. |
| ec8c0ef090aa0b1c | true | `crates/squad-protocol/src/config.rs:371`; `crates/squad-protocol/src/config.rs:922` | Explicit environment configuration and shared word limits are in protocol. |
| 93a0b3ca0fa39011 | true | `crates/squad-protocol/src/parser/parser.rs:372` | Tournament entrants are expanded separately from control mentions. |
| e68a3b38e43b7de4 | true | `crates/squad-protocol/src/parser/parser.rs:394` | New-mode participation and script judging are separate. |
| 3b1b2f48cfe34a64 | not a claim | `docs/prd/03-command-grammar-and-parser.md:455` | Introduces a command example. |
| b4eaff96268b6be9 | true | `crates/squad-core/tests/orchestrator/admission.rs:249` | The orchestration fixture covers completion with and without automatic judging. |
| 5f96374d84a0d3be | true | `crates/squad-protocol/src/parser/parser.rs:372` | Tournament validates entrants and uses its own admission path. |
| c4d7dc3111ead3b2 | true | `crates/squad-core/src/orchestrator/stop.rs:33`; `crates/squad-core/tests/m5_debate_audit.rs:322` | Pending pick stop preserves the collected answers. |
| 24f7319d97dc71a9 | true | `crates/squad-core/src/router/mod.rs:591` | Who reads the current roster display from the router. |
| de35a63c26952e4d | true | `crates/squad-protocol/src/parser/parser.rs:835` | Continuation parses one quoted replacement or no replacement. |
| 2656dbec0a2f8c84 | true | `crates/squad-protocol/src/parser/parser.rs:846`; `crates/squad-core/src/router/crosscheck.rs:1005` | Syntax is checked before the router checks the retained crosscheck. |
| 333912ba7ac668aa | true | `crates/squad-protocol/src/config.rs:597`; `crates/squad-agents/src/resolver.rs:643` | Roster values feed startup model resolution, including aliases. |
| e803a57f7e870ef0 | false | `crates/squad-protocol/src/parser/parser.rs:88`; `crates/squad-store/src/accounting.rs:210` | The occupied-kind examples omit later modes and spending errors use the configured cap. |
| dde9652430c7b3f7 | true | `crates/squad-protocol/src/parser/parser.rs:294`; `crates/squad-core/tests/m5_debate_audit.rs:322` | Debate collects answers before the pick. |
| 0c13de85cf9e8b03 | true | `crates/squad-protocol/src/parser/parser.rs:294`; `crates/squad-core/tests/grill_workflows.rs:548` | Grill collects ordinary answers before the leader pick. |
| 3cb2db4c8bdff7db | true | `crates/squad-core/src/orchestrator/stop.rs:33`; `crates/squad-core/tests/m5_debate_audit.rs:322` | Pending-pick cancellation keeps collected answers. |
| 750a94df74aad729 | true | `crates/squad-protocol/src/parser/parser.rs:88`; `crates/squad-protocol/src/parser/teaching.rs:188` | Help and command availability use the enabled inventory. |
| d4e5ade53ff3fe32 | true | `crates/squad-protocol/src/parser/parser.rs:1327`; `crates/squad-protocol/src/rank.rs:98` | Parser checks the item count and rank validation checks the word limit. |
| cf072fd0084bab05 | true | `crates/squad-protocol/src/parser/parser.rs:68`; `crates/squad-core/tests/readback_workflows.rs:293` | Readback exercises incomplete choices and human continuation. |
| 1045d6aaf8dac01f | true | `crates/squad-protocol/src/parser/parser.rs:114`; `crates/squad-protocol/src/parser/parser.rs:1420` | The effective inline value is built into the parsed request before admission. |
| de41cc7c3cc75bcc | false | `crates/squad-protocol/src/parser/teaching.rs:47`; `crates/squad-cli/tests/commands.rs:564` | Export inventory is registry-driven and includes additional scopes. |
| e61b6b2a53eb246d | false | `crates/squad-tui/src/app.rs:1109` | Release code includes eligible case records in transcript selection. |
| 09aa69fc6ea704bc | false | `crates/squad-tui/src/help/mod.rs:662` | Release code recognizes the pending saved Patch reply. |
| ce172d60c12a0794 | true | `docs/e2e/tui-slice-c-results.json:12` | Committed receipt records the elapsed time, outcomes and test geometries. |
| a773e4d2ff371722 | unverifiable | `docs/e2e/tui-slice-c-results.json:1` | The committed JSON can be read but the raw local output path cannot be confirmed. |
| 9922f8540123f254 | true | `scripts/e2e/tui_slice_c.py:921`; `crates/squad-tui/src/wizard.rs:903` | The driver supplies mixed readiness and Use ready selects ready models. |
| 68a3f1f8a22fd33b | true | `docs/e2e/tui-slice-c-results.json:3003` | Receipt records the provider rejection rerun. |
| b5528340c8d39232 | true | `docs/e2e/tui-slice-c-results.json:3025` | Receipt lists all three successful tournament reruns. |
| 8ca52f7232bc7cec | true | `docs/e2e/tui-slice-c-results.json:3091` | Receipt lists all seven successful tune reruns. |
| 7ab7cc7e9da352a8 | true | `docs/e2e/tui-slice-c-results.json:3245` | Receipt records the failed accounting-help rerun before the wording change. |
| 9ec8e104e6ef7c63 | unverifiable | `docs/e2e/tui-slice-c-results.json:3003`; `docs/e2e/tui-slice-c-report.md:57` | The receipt establishes exit 101. The isolated log needed to confirm the exact timeout is local. |
| 798e5155a5b3e381 | unverifiable | `docs/e2e/tui-slice-c-report.md:59` | The historical report records the post-fix checks but raw gate logs are local. |
| 299e98cd8a540cef | unverifiable | `docs/e2e/tui-slice-c-report.md:61` | The historical report is the remaining record of the gate environment. |
| 4f2d70b96d3122ff | true | `docs/e2e/tui-installed-beta-results.json:15`; `docs/e2e/tui-installed-beta-results.json:14231` | The committed receipt records the installed arm64 artifact and installer hashes. |
| 0870f7a372810d3d | true | `docs/e2e/tui-installed-beta-results.json:83` | The committed invocation receipt records 54.848 seconds and exit 1. |
| 4b08f9ab061d2177 | unverifiable | `docs/e2e/tui-installed-beta-report.md:25` | The historical screen trace is unavailable. |
| 99f9d408bd98a9d3 | unverifiable | `docs/e2e/tui-installed-beta-report.md:26` | The historical screen trace is unavailable. |
| 2efaf47dd8f3d57e | unverifiable | `docs/e2e/tui-installed-beta-report.md:31` | The historical idle-screen trace is unavailable. |
| cef8f32ebc4e0952 | unverifiable | `docs/e2e/tui-installed-beta-report.md:36` | The historical PTY logs are outside the repository. |
| 3f0e2b66540ecd33 | true | `scripts/review-kit/drive.py:89`; `crates/squad-protocol/src/config.rs:371` | The runner supplies a clean environment and explicitly selects the empty env file. |
| 427d268d22b7d31f | true | `scripts/review-kit/drive.py:124` | The driver checks stable text and SGR together. |
| 101fa80adc57424a | true | `scripts/review-kit/drive.py:124` | The polling loop sleeps 25 ms and has a 15-second cap. |
| 6bbbbd1693da0d2e | true | `docs/review-kit/contrast.md:7` | The contrast receipt marks values dependent on terminal defaults or DIM. |
| a3395c22a0cd7054 | unverifiable | `docs/ci-wait-audit.md:236` | Historical measurement files are outside the repository. |
| 422983ef9efbc9ae | unverifiable | `docs/ci-wait-audit.md:238` | The driver and stated retention are local historical observations. |
| ba18bc5ac6ecff36 | unverifiable | `docs/ci-wait-audit.md:245` | The diagnostic is quoted, but the named source log is unavailable. |
| 49c5b0d6a350f3e4 | unverifiable | `docs/ci-wait-audit.md:253` | The historical profiling log is unavailable. |
| 92f4e9111b1b0b2f | true | `crates/squad-cli/src/wizard/unavailable.rs:45`; `crates/squad-cli/src/wizard/unavailable.rs:78` | The setup menu has three action rows, with F1 and question mark listed for help. |
| bc7d5109f1f9ec57 | true | `crates/squad-cli/src/wizard.rs:998`; `crates/squad-tui/src/paid_disclosure.rs:324` | Setup scan prices the scope and bound. Guided disclosure prints likely and maximum. |
| 9becec992deb8b77 | true | `crates/squad-core/src/router/debugging.rs:784`; `crates/squad-core/src/router/debugging.rs:849`; `crates/squad-core/src/router/debugging.rs:938` | The debug router skips exhausted work and distinguishes missing hypotheses from no suitable test. |
| 88485e51247d41e5 | unverifiable | `docs/media/v0.8.0/captions.md:9` | Historical recording provenance and conditions cannot all be recovered from the caption. |
