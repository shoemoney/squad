# Squad documentation claim audit — group L

Base `c55cbf6dcf1c5ee5782206adf8e7a7d2768982a8`. Source checked at `c91f93f7d011de9372efbb6d81cbfd42eef2f4c9` (shared by `origin/main` and `origin/release-1.0.0`).

| id | verdict | evidence file:line | one-line note |
| --- | --- | --- | --- |
| 11c149362c8794d2 | false | `crates/squad-core/src/room.rs:380` | Squad opens saved sessions from separate data directories. /clear clears the open room. |
| d731f9ffcb611364 | true | `crates/squad-core/src/router/stop.rs:4` | Stop fences active work and retains the debate for explicit judging. |
| 0684df0b4b7572ce | true | `crates/squad-core/prompts/judge.user.md:9` | The final prompt names all four weighted criteria, requires one winner and specifies the human instruction as tiebreaker. |
| 3c6ae67fad86f3a5 | true | `crates/squad-protocol/src/config.rs:916` | Startup configuration exposes separate room and turn word limits. |
| 33dd11f235d8df6a | false | `crates/squad-core/src/router/mod.rs:732` | The ordinary debate uses the configured threshold, but the guided chain reviews its frozen plan before approval. |
| 9d2a6f3b08006a4d | false | `crates/squad-protocol/src/constants.rs:197` | Member effort defaults to medium, final judging to high and round scoring to low. |
| 4b7867d061944941 | true | `crates/squad-core/tests/prompt_requests.rs:219` | The standalone quote test builds a judge case from supplied material only. |
| bd61e0e50e6024ea | false | `crates/squad-core/tests/prompt_requests_grill.rs:79` | Quotes carry author information. Contests also route designated shared evidence, including the grill floor. |
| cff70b526502e8d2 | true | `crates/squad-protocol/src/parser/examples.json:704` | The direct fresh-topic example opens with round zero for both and then runs the configured numbered rounds. |
| 751027f34a3b3fde | true | `crates/squad-agents/src/context.rs:63` | Member system composition appends a configured persona. |
| caf17fa3e89ba259 | false | `crates/squad-protocol/src/config.rs:417` | The default configuration supplies seven members. Roster entries use distinct nicks even when they share a model. |
| abe480cf2890cdf7 | false | `crates/squad-protocol/src/config.rs:678` | The released setting is SQUAD_USER_NAME and defaults to “the user.” |
| b2fa597144785920 | false | `setup.sh:7` | The development setup script supports macOS arm64 with Homebrew and Linux x64 with apt-get or dnf. It prepares local configuration and runs doctor after building. |
| 699c49de191b4b43 | false | `crates/squad-core/src/router/mod.rs:183` | Admission accounts for reserved paid work as well as posted spend. Zero-cost work can still be admitted at the cap. |
| 496f1f1717987191 | false | `crates/squad-protocol/src/config.rs:869` | The tournament uses a configured judge and anonymous entrant labels. The default judge is Ernie. |
| 5ecbebb7d7bc2e19 | true | `crates/squad-core/tests/prompt_requests_grill.rs:79` | Frozen grill prompts use the current plan, shared floor, round role and PASS convention. |
| f263144963a0ccc0 | true | `crates/squad-core/src/router/questions.rs:75` | Question-first collection holds replies for the human pick. Direct routes remain available. |
| 99e114a58ef2fe6c | true | `crates/squad-core/tests/prompt_requests_modes.rs:19` | The registered modes have separate survey and probe compositions. |
| 095df7fef3ea82fe | true | `crates/squad-core/src/orchestrator/census.rs:180` | The census report computes its estimate from the ledger. Crosscheck separately tracks lens and pair coverage. |
| 4465b4c2a45cae8b | true | `crates/squad-protocol/src/census.rs:535` | The report consumes the estimator and gates quiet status on complete evidence. |
| e3bf9b75f49eddb5 | not a claim | `docs/prd/decisions.md:112` | Registry-first implementation plan and ownership rules. |
| 773cb9ed6da93e4b | true | `crates/squad-core/src/router/readback.rs:523` | Readback and debug persist a human checkpoint in the active contest. |
| c83d04de8bdaa3da | true | `crates/squad-protocol/src/config.rs:350` | The mode values are supplied through shared variable configuration and frozen on admission. |
| a663e05cdfe4c418 | true | `crates/squad-core/src/orchestrator/forge.rs:33` | The forge tally averages positional ballot points before fusion and blind comparison. |
| e433fac1fb235fc0 | true | `crates/squad-core/src/orchestrator/forecast.rs:91` | The app trims, pools and calculates spread in log-odds and reports eligible splits. |
| 13a06526fc719984 | true | `crates/squad-core/src/orchestrator/decide.rs:105` | The matrix uses median scores and applies the rubric weights and sensitivity checks in code. |
| e4a24fc00079db25 | true | `crates/squad-core/src/orchestrator/negotiate.rs:27` | The application draws and stores paired roles and computes remaining turn allowances. |
| 65a31fac9a4e9561 | true | `crates/squad-core/src/orchestrator/blow_it_up.rs:17` | Application tallying determines killed vectors before final ranking. |
| 3e1576422dfbc238 | true | `crates/squad-core/src/orchestrator/readback.rs:135` | The rewrite verifier preserves passages outside the resolved ledger entries. |
| 422150cb3e11b1ab | true | `crates/squad-core/src/orchestrator/debugging.rs:26` | Elimination and patch eligibility use explicit committed outcomes and surviving hypotheses. |
| 9b23684b6f342944 | true | `crates/squad-core/src/orchestrator/trace.rs:26` | Code checks quotes, assigns independent reviewers and determines support status. |
| 743a043163be3a53 | true | `crates/squad-core/src/orchestrator/rank.rs:41` | Pair design, rating fit and cycle detection are application-owned. |
| 1f28a5ef781322d6 | unverifiable | `docs/prd/decisions.md:128` | Historical owner preference and attribution are recorded in the decision log. |
| 3f35dff05998f1fd | true | `crates/squad-core/src/orchestrator/tune.rs:225` | Tune and the backward PRD each have a registered mode and engine driver. |
| e1a5f371c9286a86 | true | `crates/squad-core/src/router/tune.rs:274` | Mode admission uses the configured generation count and the PRD route freezes the human-review flag. |
| fe9d253db91a7117 | true | `crates/squad-core/src/orchestrator/tune.rs:90` | The mode uses a seeded split and code-owned promotion and held-out selection. |
| d0751518e7b6a85f | true | `crates/squad-core/src/router/tune.rs:274` | The tune route binds a fixed executor and excludes a separately named executor from the authors. |
| bfca784834f8b66a | true | `crates/squad-core/src/orchestrator/tune.rs:270` | The tuning implementation enforces prompt growth bounds and a fixed execution schedule. |
| b553ce4f79d6e3c6 | false | `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:164` | The release uses a request-aware freeze and checks coverage against the original request as well as the merged definition of done. |
| 6b5268e8776c11a3 | false | `crates/squad-core/src/router/bass_ackwards_prd.rs:1302` | The release saves retained PRD material through the export path and reports filesystem failures. An export can also fail on a filesystem error. |
| c6b7e15731f4542d | true | `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:13` | The optional human review adds one judge call and its attempt allowance. |
| 59d915c13f0c6424 | true | `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:771` | The application restores untouched fields after applying bounded keyed edits. |
| 5e8c9f89f55dc79a | false | `crates/squad-agents/tests/agents_resolver.rs:213` | Resolver tests cover failed probes, cache policy and identity pinning. Startup diagnostics are emitted by the registry. |
| 5d07810286d3f9f1 | false | `crates/squad-agents/tests/agents_context.rs:164` | The worker test covers ordered execution. Future-history rejection is checked in agents_context.rs. |
| 221fcb77b1cd2023 | false | `crates/squad-core/tests/prompt_requests.rs:102` | Final composition limits are exercised in core. The agent context tests exercise attribution, retry projection and future-row rejection. |
| ecd7189f53986403 | false | `crates/squad-core/tests/prompt_requests.rs:219` | Standalone quoted-case isolation is exercised in the core prompt tests. Agent context tests exercise role attribution. |
| a43cb52b6aaebcdc | true | `crates/squad-core/tests/prompt_requests.rs:184` | The final request includes round records, tally, unscored rounds and repair material once. |
| a4592e3cd99ebcaa | false | `crates/squad-core/tests/prompt_requests.rs:322` | The accepted verdict’s score material is exercised in the core announcement test. |
| f6fefcbd4e4e86a7 | false | `crates/squad-core/tests/prompt_requests.rs:184` | Core prompt tests cover unscored rounds and accrued scores in final judge evidence. |
| 48ec804b6dc79163 | false | `crates/squad-core/tests/prompt_requests.rs:65` | Opening composition is tested in core. The agent judge suite covers the judge message frame. |
| ff716d3c8a542eb3 | false | `crates/squad-agents/tests/agents_context.rs:164` | The agent context suite covers attribution and history fences. Blind request assembly has mode-specific fixtures. |
| 360808ed85627207 | true | `crates/squad-agents/tests/agents_judge.rs:327` | The judge fixture checks high effort and case-bound assembly. |
| 71dc3df0d61fbcea | false | `crates/squad-agents/tests/agents_judge.rs:215` | The round judge fixture checks the low-effort override and prepares the framed request without dispatching it. |
| 818f13909bcc92b0 | false | `crates/squad-core/tests/prompt_requests.rs:184` | The core fixture checks scores and unscored rounds in the final prompt. Attempt repair is covered by the judge tests. |
| 1178da2654e8db63 | true | `crates/squad-agents/tests/agents_integration.rs:348` | The current milestone names the additional integration and workflow fixtures. |
| 20b4bda89f56aaa2 | false | `crates/squad-agents/tests/agents_context.rs:124` | The agent context retry fixture compares projections and checks that the human message appears once. |
| e2c389dc7de81351 | false | `crates/squad-agents/tests/agents_integration.rs:877` | Blind tournament execution has integration coverage and entrant visibility is enforced by a scoped reader. |
| a0d807c8af4049c6 | false | `crates/squad-core/tests/prompt_requests_grill.rs:79` | Core’s grill prompt composition assembles the floor, angle and asked-question list. |
| 6e32ec9faa145d3e | false | `crates/squad-core/tests/prompt_requests_grill.rs:131` | Core grill prompt tests cover exact PASS, plan versions, limits and absence of judge composition. |
| a561ef9ea3a6cf52 | false | `crates/squad-agents/tests/agents_census.rs:5` | The census fixture checks anonymous ratings and covered citations. Core owns the estimate. |
| 80adf4c6e42e354e | false | `crates/squad-core/tests/contest_reservations.rs:658` | The reservation fixtures cover plan growth across census passes. |
| 96dddcade46c107f | true | `crates/squad-core/src/router/cases.rs:5` | Router context construction preserves work identity and binds the audit history reader. |
| bfbfc44e895cd99e | false | `crates/squad-core/tests/prompt_requests_crosscheck.rs:117` | Core captures the isolated reviewer and auditor compositions. |
| b50766b3ad070a46 | false | `crates/squad-core/tests/prompt_requests_crosscheck.rs:117` | Reviewer and fresh-auditor prompt isolation is covered separately from room-level recovery. |
| d585dd878c1f0fc4 | false | `crates/squad-agents/tests/agents_survey.rs:48` | Agent tests validate ballot confidence and IDs. Prompt scope is covered in core. |
| 5ce375402456439d | false | `crates/squad-tui/tests/m4b_conversation_audit.rs:135` | The conversation test exercises reuse, and the core workflow owns frozen voting material. |
| 08bc4086074579e7 | false | `crates/squad-core/tests/prompt_requests_probe.rs:165` | Core captures scoped prediction prompts and the protocol separately validates prediction coverage. |
| 08f94e332407acba | true | `crates/squad-core/tests/probe_workflows.rs:562` | The workflow retains frozen probe evidence through later stages. |
| f57b531ee795c254 | false | `crates/squad-agents/tests/agents_openrouter.rs:130` | The transport suite checks terminal usage and reasoning exclusion. Duplicate result fencing belongs to core. |
| 7f9d7914d66f7e74 | false | `crates/squad-core/tests/agents_accounting.rs:374` | Core accounting checks canceled receipts and reconciliation after fencing. |
| d8c96aa22f8d7a8a | false | `crates/squad-core/tests/router_fencing.rs:208` | Core router fencing covers new-mode cancellation separately from workflow recovery. |
| 1ffd61b393acf4f2 | false | `crates/squad-agents/tests/agents_resolver.rs:350` | Transport billing fixtures cover unknown cost and billed failures. Core accounting tests exercise reconciliation. |
| 918f7ebc45819b29 | false | `crates/squad-core/tests/agents_judge.rs:178` | Core judge tests cover distinct round repair charges and late bills. |
| 58096cb327e5cc28 | false | `crates/squad-agents/src/accounting.rs:120` | The shared recorder captures model identity and billed outcomes across work kinds. |
| 98d84aefcc731a68 | false | `crates/squad-core/tests/agents_accounting.rs:261` | Core accounting checks attempt reservations and pending charges retained after release. |
| e70af738e47dd7fc | false | `crates/squad-core/tests/agents_accounting.rs:374` | Core accounting verifies a canceled receipt can reconcile after clear. |
| 3e3a45a450904283 | true | `crates/squad-core/tests/agents_integration.rs:106` | The current entry names separate tests for round, follow-up and structured judges. |
| 158ce175fc9cea9f | false | `crates/squad-core/tests/prompt_requests.rs:322` | The verdict announcement checks are in the prompt suite. The core integration fixture checks the frozen verdict request and its provider charge. |
| 397803c31b435626 | false | `crates/squad-core/tests/grill_isolation.rs:342` | Grill visibility is tested separately from tournament request capture. |
| 156924e25b825b0f | false | `crates/squad-core/tests/prompt_requests_modes.rs:19` | Template selection is exercised in core prompt fixtures and delivery in the mode workflows. |
| c183949e7fa11509 | false | `crates/squad-core/tests/router_store.rs:340` | Core router-store tests exercise scoped readers. Fresh auditor input is exercised in the crosscheck composition suite. |
| 01e5a8956e11d4bd | false | `crates/squad-store/tests/event_pages.rs:142` | Event replay is exercised in event_pages.rs. The named ordering.rs suite is absent. |
| 71b3947476caa120 | true | `crates/squad-store/src/models.rs:4` | Persistence implements model roles and provenance, with schema constraints in the store migrations. |
| 8ed6181071c2a29d | false | `crates/squad-store/tests/schema.rs:182` | Schema tests exercise local-day storage. Monetary conversion is implemented in store accounting. |
| 8eff53e3b56e60ff | true | `crates/squad-protocol/src/parser/validate_context_tests.rs:217` | The fixture explicitly separates the active-contest parser error from busy-member execution state. |
| b086597f40429c35 | false | `crates/squad-protocol/src/parser/parser_tests.rs:178` | Parser tests cover byte and variable boundaries. The default is defined by protocol constants. |
| df97a2d3378ba3c2 | false | `crates/squad-protocol/src/parser/parser_tests.rs:125` | Parser tests snapshot documented command examples and compare typed results in targeted cases. |
| d95402d86448116a | false | `crates/squad-protocol/src/parser/lexer_tests.rs:116` | Lexer tests cover Unicode and removed-token spans. Parser metadata is validated at the parser boundary. |
| 3e4026cb4b85a869 | true | `crates/squad-protocol/src/parser/parser_tests.rs:210` | Parser fixtures cover variable expansion and final update ordering. |
| 896f3807d9b1e986 | true | `crates/squad-protocol/src/parser/validate_context_tests.rs:93` | Grill context validation tests cover invalid, stale and unsuitable prior-plan references. |
| 38c51f05fc0f1f57 | true | `crates/squad-protocol/src/parser/validate_context_tests.rs:197` | Pending-pick validation preserves ordinary room interactions. |
| a9db79b9664cc68a | true | `crates/squad-protocol/src/parser/errors.rs:386` | The parser maps its errors to canonical protocol codes. |
| 6feb918690664925 | false | `crates/squad-protocol/src/parser/parser_tests.rs:125` | The reference examples are snapshotted. Occupied-room cases have separate context validation fixtures. |
| 49847c6dddc2fc28 | true | `crates/squad-protocol/src/parser/parser_tests.rs:218` | Parser fixtures check range and update handling, with defaults in parser variable definitions. |
| 98ac88d819d92164 | false | `crates/squad-protocol/src/parser/parser_tests.rs:401` | Parser tests cover separator order and protected input. Source content is bound later by the router. |
| e89981c27e4b10dd | true | `crates/squad-protocol/src/parser/validate_context_tests.rs:217` | Context fixtures exercise command classification across occupied contest states. |
| 2f05d33fc637bd9f | false | `crates/squad-core/tests/router_validation.rs:91` | Router validation covers contest shape, while daily admission has separate accounting fixtures. |
| 6a09b3909c424009 | true | `crates/squad-core/tests/router_debates.rs:1468` | Recovery exercises exactly-once round-score allocation after a barrier. |
| 41577ecd535b03b8 | true | `crates/squad-store/src/cases.rs:30` | Explicit cases attach retained scoring evidence through the stored case association. |
| eac20f3b4be86bfa | true | `crates/squad-store/src/contest_steps.rs:84` | Step outcome persistence covers skipped markers and barrier completion. |
| ed5a352da61acb69 | false | `crates/squad-core/tests/router_fencing.rs:208` | The fencing suite covers stop and clear. Replacement work is covered in the recovery and debate tests. |
| 7d8402bb5a67000c | true | `crates/squad-core/src/router/recovery.rs:124` | The router replays pending barriers and reconciles unfinished work. |
| ae656683ced80790 | true | `crates/squad-store/tests/event_pages.rs:142` | Late scoring and state events remain replayable as the basis for derived banners. |
| ef4c927ab3592187 | false | `crates/squad-store/tests/storage_lifecycle.rs:6` | The lifecycle test reopens accepted content, work and case anchors. Clear has separate store coverage. |
| 60640a0c0d4b5c50 | not a claim | `docs/prd/04-agents-and-openrouter.md:3` | Scope and reading instructions for the specification. |
| 3854f3b6dd9fb94a | false | `crates/squad-protocol/src/config.rs:856` | The release exposes a configurable provider ping timeout through SQUAD_PING_TIMEOUT_SECONDS. |
| 1187495b724a9a6c | true | `crates/squad-core/tests/room_state.rs:421` | The persisted value wins over a later startup seed. The example omits the optional setting. |
| a4b33dd5e5cae7cd | not a claim | `docs/prd/04-agents-and-openrouter.md:35` | Table heading. |
| e9d044b8dd7d3748 | true | `crates/squad-protocol/src/config.rs:513` | The roster is built in configuration order and member identity is keyed by nick. |
| c938b20337499e24 | false | `crates/squad-core/src/router/failover.rs:457` | The startup registry pins the resolved model for a binding. Model changes and failover can select a new binding in the running session. |
| efadb4dbbff53c0c | true | `crates/squad-agents/src/context.rs:63` | Member composition carries the configured username and persona. Blind judging uses a separate case composition. |
| 639a1bcc9a9efaf1 | true | `crates/squad-agents/src/context.rs:63` | Persona is supplied only in the member system composition. |
| 84bb1eadb0cdabf4 | true | `crates/squad-core/tests/context_fit.rs:1` | Context-fit checks cover preflight sizing, including required evidence and completion reservations. |
| 21680957cf92e445 | true | `crates/squad-core/src/router/debates.rs:304` | The stopped and unjudged paths can create final-only work on recorded evidence. |
| e8503507e496dcb1 | true | `crates/squad-agents/src/agents/mod.rs:226` | The adapter executes the supplied attempt and returns its outcome to the router. |
| 6b80ea8f3ebfaf3b | true | `crates/squad-core/tests/prompt_requests_crosscheck.rs:117` | The audit prompt includes its sampled evidence and excludes earlier member material. |
| 6719c91978f04ea4 | true | `crates/squad-core/tests/agents_integration.rs:166` | Credential canaries are checked against feed, database and enabled logs. |
| 5f08a0651f756c06 | not a claim | `docs/prd/04-agents-and-openrouter.md:335` | Milestone fixture plan and division of acceptance responsibilities. |
| 515f630b39fed9ce | true | `a623a3fe0:README.md:143` | The historical README covers lookup, precedence, persona, aliases and stored values. |
| b9cc3f453d685023 | true | `a623a3fe0:README.md:249` | The historical README documents addressing, quotes, commands and keyboard interaction. |
| 919a4ddfaff18140 | true | `a623a3fe0:README.md:1167` | The historical README has sections for preflight, judging, privacy, recovery, regeneration, export, storage and clear. |
| 079fd01853cab67b | true | `a623a3fe0:README.md:1378` | The historical README documents in-flight completion and the local daily ledger. |
| 68cfa8d509c90057 | true | `a623a3fe0:README.md:684` | The historical tournament and grill sections describe their execution and exports. |
| 3142b5ef4ecffac5 | true | `a623a3fe0:README.md:1439` | The historical README documents restart persistence and charges before preflight. |
| 6d1a63cd5311a6b3 | true | `a623a3fe0:README.md:378` | The historical CLI section documents deferred dispatch, accepted cursors and one-shot recovery. |
| a5dc3f8b77dcd7fe | true | `a623a3fe0:README.md:1093` | The historical README documents the persistent census variable and the shared engine. |
| b353c74a9bd0b5ec | true | `a623a3fe0:README.md:962` | The historical README embeds all four walkthroughs. The demo page records their methods and time cuts. |
| 7347417bd9a30253 | true | `docs/review-kit/samples/auth-401.txt:11` | The pinned terminal capture records disabled actions alongside Retry and Leave. |
| 86881c01132cf436 | true | `docs/review-kit/findings.md:13` | The pinned capture records the narrow-terminal layout and remaining controls. |
| 9d58b5e0780e4642 | unverifiable | `docs/review-kit/samples/rate-429.txt:20` | The saved backoff capture shows the controls. The separate exhausted run is a dated observation. |
| 8fde7d6165517486 | not a claim | `docs/review-kit/findings.md:31` | Historical verification limits. |
| 1278776260052b65 | true | `docs/demo/walkthrough.md:35` | The control table distinguishes ordinary cancel from guided approval. |
| 42981b6f2047ad64 | not a claim | `docs/demo/report.md:7` | Table heading. |
| 91d2cee5c31eba8c | true | `docs/demo/walkthrough.md:35` | The selected option determines what Enter does in each price prompt. |
| a1a442adb0489e07 | unverifiable | `origin/docs/v1.0.0-final-sync:docs/live-smoke-2026-11-25.md:93` | The dated report describes local artifacts that are no longer available on this machine. |
| b2cae59dcc918289 | true | `crates/squad-core/src/router/survey.rs:638` | Empty collection and exhausted judge stages fail, while accepted voting evidence is retained. |
| 431a553ceab538bb | true | `docs/reports/v1.0.0-stock-machine/evidence/test-update-homebrew-tap-stock.txt:2` | The dated tap receipt records skipping the beta and retaining the stable formula. |
