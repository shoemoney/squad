| id | true on trunk / false / branch-only / cannot tell | evidence file:line | corrected wording if false |
| --- | --- | --- | --- |
| b5c2779eb510902b | true on trunk | crates/squad-core/tests/agents_judge.rs:237, crates/squad-core/tests/orchestrator/judge.rs:126, crates/squad-core/tests/router_debates.rs:602; crates/squad-core/src/orchestrator/stop.rs:1 |  |
| ddc9a859cc2d5239 | true on trunk | crates/squad-core/src/prompts/load.rs:9, crates/squad-core/src/prompts/tests.rs:212, crates/squad-core/src/prompts/tests.rs:233, crates/squad-core/src/orchestrator/driver.rs:493 |  |
| fce49a95bacad2db | true on trunk | crates/squad-agents/src/context.rs:101, crates/squad-core/prompts/debate.forfeit.md:1, crates/squad-core/prompts/debate.verdict.md:1 |  |
| 224694a2041ba060 | false | crates/squad-core/prompts/grill.question.md:6, crates/squad-core/prompts/grill.answer.md:9, crates/squad-core/tests/prompt_requests.rs:467 | Grill prompts require at most three questions within 150 words, exact PASS, bounded answers, complete plan rebuilds, and no repeated questions. |
| 5f35153274974c47 | true on trunk | crates/squad-core/src/orchestrator/types.rs:49-99 |  |
| 80a71c328aaca906 | cannot tell | crates/squad-core/src/router/debates.rs:55-122 shows transactional preparation; the full reservation and direct-command commit path needs tracing. |  |
| 691c93bc648e7382 | false | crates/squad-core/tests/orchestrator/admission.rs:229, crates/squad-protocol/src/parser/parser_tests.rs:178, crates/squad-protocol/src/parser/review_tests.rs:351, crates/squad-core/tests/m5_debate_audit.rs:488 | Admission tests reject out-of-range rounds. Parser tests cover the default, bounds and errors, and the debate audit tests frozen settings. |
| ee6893a24c7241f1 | false | crates/squad-core/prompts/room.system.md:1, crates/squad-core/prompts/room.user.md:1 | The room system and user templates live in crates/squad-core/prompts/. |
| 19a50019f10c6878 | false | crates/squad-core/prompts/manifest.json:164, crates/squad-core/prompts/manifest.json:900-943 | The four debate round and closing templates live in crates/squad-core/prompts/. |
| 3cd40c61a89cf07d | false | crates/squad-core/prompts/manifest.json:390-475, crates/squad-core/prompts/manifest.json:959-1013 | The five judge templates live in crates/squad-core/prompts/. |
| 6fa877db0beff419 | false | crates/squad-core/prompts/squad.notice.md:1, crates/squad-core/prompts/debate.forfeit.md:1, crates/squad-core/prompts/debate.verdict.md:1 | The notice, forfeit and verdict templates live in crates/squad-core/prompts/. |
| 39d3f12da51dc8b8 | false | crates/squad-core/prompts/manifest.json:2, crates/squad-core/prompts/manifest.json:164, crates/squad-core/prompts/manifest.json:900 | The pack version, template IDs, placeholders and composition rules are in crates/squad-core/prompts/manifest.json. |
| 0c03efd0ecc786de | false | crates/squad-core/prompts/judge.round.md:1, crates/squad-core/prompts/manifest.json:422, crates/squad-core/prompts/manifest.json:959 | The strict JSON round-scoring template and its manifest registration are in crates/squad-core/prompts/. |
| 77fba1b3b582ec44 | false | crates/squad-core/prompts/judge.system.md:1, crates/squad-core/prompts/judge.user.md:1, crates/squad-core/prompts/judge.repair.md:1, crates/squad-core/prompts/debate.verdict.md:1, crates/squad-core/prompts/manifest.json:2 | Round scoring, tally overrides and per-round verdict records are covered by the templates in crates/squad-core/prompts/. |
| ec9ada936e5142ae | false | crates/squad-core/prompts/debate.setup.md:1, crates/squad-core/prompts/debate.opening.md:1, crates/squad-core/prompts/manifest.json:187; crates/squad-agents/src/context.rs:101 | The setup and opening templates frame sources as JSON and are registered in crates/squad-core/prompts/. |
| c6bbe745ff564575 | false | crates/squad-core/prompts/room.system.md:1, crates/squad-core/prompts/manifest.json:1017, crates/squad-agents/src/context.rs:207 | Tournament privacy, the grill shared floor and tournament system composition use the crate-local room template and manifest. |
| 6c6a792beb1f47be | true on trunk | crates/squad-core/src/prompts/inputs.rs:1, crates/squad-core/tests/prompt_requests.rs:65, crates/squad-core/tests/prompt_requests.rs:135 |  |
| 69efd678b73790a5 | true on trunk | crates/squad-core/tests/prompt_requests.rs:65, crates/squad-core/tests/prompt_requests.rs:102, crates/squad-core/src/prompts/render.rs:318 |  |
| 39052bf137f8fa8f | true on trunk | crates/squad-core/src/orchestrator/provenance.rs:5-25, crates/squad-store/src/prompt_provenance.rs:1, crates/squad-core/tests/m5_debate_audit.rs:488 |  |
| fd843f980aaf7bb5 | true on trunk | crates/squad-core/tests/prompt_requests.rs:135, crates/squad-agents/src/judge.rs:47, crates/squad-agents/tests/agents_judge.rs:245-248 |  |
| b6f1a8c428949cfa | true on trunk | crates/squad-core/tests/prompt_requests.rs:184, crates/squad-core/tests/prompt_requests.rs:422, crates/squad-core/tests/m5_debate_audit.rs:200 |  |
| b002f1d7257288b8 | true on trunk | crates/squad-core/tests/prompt_requests.rs:65, crates/squad-core/tests/prompt_requests.rs:279, crates/squad-agents/src/context.rs:101 |  |
| cd60ebc45c96a98b | true on trunk | crates/squad-core/tests/prompt_requests.rs:184, crates/squad-agents/tests/agents_judge.rs:215 |  |
| 1a4b41ea72082718 | true on trunk | crates/squad-core/src/prompts/inputs.rs:416, crates/squad-core/tests/prompt_requests.rs:361 |  |
| 20b26e72bfa95d0f | true on trunk | crates/squad-core/src/prompts/inputs_census.rs:25, crates/squad-core/src/prompts/render.rs:119; crates/squad-core/src/prompts/inputs_crosscheck.rs:1, crates/squad-core/src/prompts/inputs_survey.rs:1, crates/squad-core/src/prompts/inputs_probe.rs:1 |  |
| 62e0d6c129c6ecf4 | true on trunk | crates/squad-store/src/prompt_provenance.rs:170; crates/squad-core/src/orchestrator/provenance.rs:5 |  |
| 03459ccaeaa2a764 | true on trunk | crates/squad-agents/src/judge.rs:47-198, crates/squad-agents/tests/agents_judge.rs:215, crates/squad-agents/tests/agents_judge.rs:257 |  |
| 5dd16b81d909c766 | true on trunk | crates/squad-core/tests/prompt_requests.rs:322, crates/squad-agents/src/context.rs:101-114 |  |
| 478b7eeabcaf4fc2 | true on trunk | crates/squad-agents/src/judge.rs:142-198, crates/squad-agents/tests/agents_judge.rs:295, crates/squad-core/tests/orchestrator/judge.rs:126 |  |
| 4401052aa18f5d91 | true on trunk | crates/squad-protocol/src/verdict.rs:120, crates/squad-agents/tests/agents_judge.rs:60, crates/squad-core/tests/prompt_requests.rs:422 |  |
| 3b31f7fdd4eb9e70 | true on trunk | crates/squad-agents/src/judge.rs:142-198, crates/squad-core/tests/prompt_requests_crosscheck.rs:1, crates/squad-agents/tests/agents_judge.rs:439 |  |
| f8ea968e7ac6db51 | true on trunk | crates/squad-agents/tests/agents_judge.rs:439, crates/squad-agents/src/judge.rs:142-198 |  |
| 9772a9da0774a810 | false | crates/squad-core/tests/prompt_requests.rs:7-29, crates/squad-core/tests/prompt_requests.rs:65, crates/squad-core/tests/agents_judge.rs:7, crates/squad-core/src/prompts/tests.rs:90 | Roster and persona behavior is exercised by prompt request and judge case tests. |
| 17cffa856a10398f | true on trunk | crates/squad-core/tests/prompt_requests.rs:65-101 |  |
| cef6894f38e24c8f | false | crates/squad-core/tests/prompt_requests.rs:102-134 | The one-round and multi-round final word-limit composition test is in crates/squad-core/tests/prompt_requests.rs. |
| d490d3d744c40b86 | true on trunk | crates/squad-core/tests/prompt_requests.rs:65-101, crates/squad-core/tests/prompt_requests.rs:279 |  |
| 6e5a024abcde0948 | true on trunk | crates/squad-protocol/tests/verdict.rs:6-61 |  |
| 49ff2ffe60bde022 | false | crates/squad-agents/tests/agents_judge.rs:60, crates/squad-agents/tests/agents_judge.rs:215, crates/squad-agents/tests/agents_judge.rs:295 | Agent judge tests cover malformed output, repair framing, attempt exhaustion and rejection of tie or null winners. |
| 16384b469bd2f858 | false | crates/squad-core/tests/agents_judge.rs:7, crates/squad-core/tests/prompt_requests.rs:219 | Core judge and prompt request tests cover standalone and follow-up attribution, output and case isolation. |
| b9d10a86bfa12c98 | false | crates/squad-core/tests/m5_judge_fixtures_audit.rs:7, crates/squad-core/tests/orchestrator/judge.rs:33 | Adversarial judge source fixtures and concrete-model conflict checks live in the judge fixture audit and orchestrator judge tests. |
| baa5ac8b57e6b273 | false | crates/squad-agents/src/context.rs:101-114, crates/squad-core/tests/m6_debate_recovery.rs:119, crates/squad-core/tests/e2e_room.rs:688 | Provider role, unjudged direct debate and question-first judge coverage is split across context, recovery and room tests. |
| ab64a8bf67f85000 | true on trunk | docs/prompt-pack.md:5-66, crates/squad-core/src/prompts/load.rs:9 |  |
| e7ed9a4dc17ee10c | true on trunk | crates/squad-core/src/prompts/tests.rs:133, crates/squad-core/src/prompts/tests.rs:191-264 |  |
| beb389068e5dbe3c | false | crates/squad-core/tests/prompt_requests.rs:135, crates/squad-agents/tests/agents_judge.rs:215-250 | Core prompt tests capture case-bound round judging. Agent tests assert the 1,024-token reasoning budget and 512-token visible ceiling. |
| bb8cef667351ea7a | false | crates/squad-protocol/tests/verdict.rs:63, crates/squad-agents/tests/agents_judge.rs:295 | Protocol verdict tests cover round-score validation. Agent judge tests cover task-specific repair within two attempts. |
| dbe40295c0fb40b3 | false | crates/squad-core/tests/prompt_requests.rs:322, crates/squad-core/tests/m5_debate_audit.rs:200, crates/squad-core/tests/router_debates.rs:602 | Debate audit and router tests check score privacy and delivery to both debaters. Prompt tests check the rendered tally and round records. |
| 1c6595ed0437267e | false | crates/squad-core/tests/orchestrator/judge.rs:126, crates/squad-core/tests/prompt_requests.rs:422 | Orchestrator judge and prompt request tests cover score settlement and final evidence, including unscored rounds. |
| 1eab489c27f5a7b0 | false | crates/squad-protocol/tests/verdict.rs:13-61, crates/squad-agents/tests/agents_judge.rs:60 | Protocol verdict tests check tallies and override validation. Agent judge tests check repair for missing overrides. |
| 93a5faf6c141df96 | true on trunk | docs/prompt-pack.md:66-75, crates/squad-core/prompts/manifest.json:959 |  |
| 4a3d24b20fdc267a | true on trunk | crates/squad-core/tests/prompt_requests.rs:65, crates/squad-core/tests/prompt_requests.rs:135, crates/squad-core/tests/prompt_requests.rs:184, crates/squad-core/tests/prompt_requests.rs:219, crates/squad-agents/tests/agents_judge.rs:215 |  |
| 4394ee61a8d90135 | false | crates/squad-core/tests/m5_debate_audit.rs:114 | The debate audit checks held messages and quotes are excluded from both attempts and the round boundary stays frozen. |
| 62fc4e3396b68419 | false | crates/squad-core/tests/agents_judge.rs:30, crates/squad-core/tests/agents_judge.rs:237, crates/squad-agents/tests/agents_judge.rs:257 | Judge agent tests cover private, attempt-scoped repair recovery and rejection of foreign records. |
| c2c642e0a1931396 | true on trunk | crates/squad-protocol/tests/verdict.rs:49-93, crates/squad-protocol/src/verdict.rs:120 |  |
| fba3408ad230c0e8 | false | crates/squad-core/tests/m5b_debate_audit.rs:49, crates/squad-core/tests/m5b_debate_audit.rs:166 | The question-first debate audit checks ordinary framing, preserved replies on cancellation, and confirmation without a provider call. |
| 29587d1c7a4d7cc3 | false | crates/squad-agents/tests/agents_judge.rs:215, crates/squad-agents/tests/agents_judge.rs:439, crates/squad-agents/tests/agents_resolver.rs:213 | Agent judge and resolver tests cover reasoning parameters, visible ceilings and pinned concrete model slugs. |
| 16f0c73ce06f95ec | true on trunk | docs/prompt-pack.md:5-75, docs/prompt-pack.md:87-118 |  |
| ff58c5071e6f4103 | false | crates/squad-core/src/prompts/tests.rs:133, crates/squad-agents/tests/agents_judge.rs:439 | Prompt registry and agent judge tests cover new-mode judge composition, reasoning and the 4,096-token ceiling. |
| 2ffc40c1b8e5e1de | false | crates/squad-core/src/prompts/tests.rs:165-285, crates/squad-core/tests/grill_workflows.rs:619 | Prompt unit tests cover IDs and rendering contracts. The grill restart test covers frozen recovery provenance. |
| e7ef4701691b15ee | false | crates/squad-core/tests/census_workflows.rs:216, crates/squad-core/tests/crosscheck_room.rs:201, crates/squad-core/tests/crosscheck_room.rs:299, crates/squad-core/tests/survey_workflows.rs:197, crates/squad-core/tests/survey_workflows.rs:347, crates/squad-core/tests/probe_workflows.rs:1 | Nominal model-call traces are checked in the census, crosscheck, survey and probe workflow tests. |
| 1177971e4161bcca | false | crates/squad-core/prompts/tournament.entrant.md:1, crates/squad-core/prompts/manifest.json:1017 | The tournament entrant template and system-suffix registration live in crates/squad-core/prompts/. |
| d438dfb238d8f7df | false | crates/squad-core/prompts/tournament.judge.md:1, crates/squad-core/prompts/manifest.json:1031-1045 | The blind tournament ranking template and its repair composition are in crates/squad-core/prompts/. |
| 998678f580b194f8 | false | crates/squad-core/prompts/tournament.result.md:1, crates/squad-core/prompts/tournament.final.md:1 | The crate-local tournament result template delivers the entrant's own result, and the final template lists placements. |
| c1fb628801c6f329 | false | crates/squad-core/src/prompts/inputs_tournament.rs:1, crates/squad-core/src/orchestrator/provenance.rs:5 | Tournament prompt inputs are mapped in inputs_tournament.rs. Orchestrator provenance records prompt references. |
| 8e1e20d01a75e040 | cannot tell | crates/squad-agents/src/judge.rs:142-198; need the tournament-specific validation and exact retry budget path. |  |
| 96aad204f5ed7ef2 | cannot tell | crates/squad-agents/src/context.rs:207-229; need the first and later request assertions. The named tournament_prompts.rs path is absent. |  |
| bcf52ffad5c60590 | cannot tell | crates/squad-core/prompts/manifest.json:1031-1045 shows blind composition; need capture assertions with a competing judge model. The named test file is absent. |  |
| 706dd457d24d3998 | cannot tell | crates/squad-core/prompts/tournament.judge.md:1, crates/squad-core/prompts/tournament.final.md:1; need the permutation, ranking, repair and final notice assertions. The named test file is absent. |  |
| fc81edef401a2bb3 | true on trunk | docs/prompt-pack.md:119-132, crates/squad-core/prompts/manifest.json:1017-1045 |  |
| 31c89f5c65743ec3 | false | crates/squad-core/prompts/grill.question.md:4-24 | The crate-local grill question template includes the angle, asks at most three questions in 150 words, bars repeats and requires exact PASS. |
| 7ffe4fab3361e9a1 | false | crates/squad-core/prompts/grill.answer.md:1-25 | The crate-local grill answer template calls for bounded direct answers, candid concessions and a Plan changes section. |
| 7ed114c71e806b67 | false | crates/squad-core/prompts/grill.rebuild.md:1 | The crate-local grill rebuild template requests a complete, word-bounded plan and leaves the appendix to the application. |
| 45c06dbe91461f8f | false | crates/squad-core/src/prompts/inputs_grill.rs:36-95, crates/squad-core/tests/prompt_requests_grill.rs:79, crates/squad-core/src/orchestrator/provenance.rs:5 | Grill inputs are mapped in inputs_grill.rs and tested in prompt_requests_grill.rs. Registration uses the crate-local manifest. |
| 273419e590b2dfc6 | false | crates/squad-core/tests/grill_isolation.rs:342, crates/squad-core/tests/prompt_requests_grill.rs:79 | Grill isolation and prompt request tests cover the participant-only floor and compact working projection. |
| 763b28c7b94a449c | false | crates/squad-core/tests/prompt_requests_grill.rs:79, crates/squad-core/tests/grill_workflows.rs:370, crates/squad-core/tests/grill_script.rs:17 | Grill request, workflow and script tests cover the compositions, early pass and absence of judge calls. |
| e046b047f1027d52 | false | crates/squad-core/tests/grill_workflows.rs:411, crates/squad-core/tests/export.rs:438 | Grill workflow and export tests check preservation of the last accepted plan and attributed appendix. |
| b01e37f40492aebd | true on trunk | docs/prompt-pack.md:76-86, crates/squad-core/src/prompts/inputs_grill.rs:36-95 |  |
| 18e1f98bc28ea305 | false | crates/squad-core/src/prompts/inputs_census.rs:1-44 | Census prompt inputs are mapped in crates/squad-core/src/prompts/inputs_census.rs. |
| 593e8598b0e76736 | cannot tell | crates/squad-core/tests/census_workflows.rs:216; need capture assertions covering every listed privacy and provenance condition. Census_prompts.rs is absent. |  |
| a9402e564d15a725 | false | crates/squad-core/tests/census_export.rs:10-114, crates/squad-core/tests/census_workflows.rs:216 | Census export and workflow tests cover application-computed reporting and pass execution. |
| b94fb1f9196bac9e | cannot tell | crates/squad-core/tests/census_workflows.rs:216; need the joint fixture coverage for version changes, validation and repair. Census_prompts.rs is absent. |  |
| 5b694af1cb330dde | false | crates/squad-core/src/prompts/inputs_crosscheck.rs:1 | Crosscheck-specific inputs are mapped in crates/squad-core/src/prompts/inputs_crosscheck.rs. |
| febdc6c831225681 | false | crates/squad-core/tests/prompt_requests_crosscheck.rs:77, crates/squad-core/tests/crosscheck_room.rs:201 | Crosscheck prompt and room tests check inventory isolation and goal-only delivery. |
| b09d5e1e685abd58 | false | crates/squad-core/tests/prompt_requests_crosscheck.rs:117 | Crosscheck prompt request tests check reviewer assignments and fresh anonymous sampling. |
| 64e304ca936b9357 | false | crates/squad-core/tests/crosscheck_policy.rs:216, crates/squad-protocol/tests/crosscheck.rs:1 | Crosscheck policy and protocol tests cover ruling retention, additions and validation. |
| 7506c7458a704b05 | false | crates/squad-core/tests/crosscheck_policy.rs:290, crates/squad-core/tests/crosscheck_room.rs:201 | Crosscheck policy and room tests cover explicit acceptances, missing audit work and the completed report. |
| eb162f36bded6fea | false | crates/squad-core/src/prompts/inputs_survey.rs:1 | Survey-specific inputs are mapped in crates/squad-core/src/prompts/inputs_survey.rs. |
| 7d7cbdbd22c27ba9 | false | crates/squad-core/tests/survey_workflows.rs:197, crates/squad-core/tests/survey_workflows.rs:726 | Survey workflow tests check ballot projection and enforce authorized work reads. |
| d88a29cc070d28f6 | false | crates/squad-core/tests/survey_workflows.rs:429, crates/squad-core/tests/survey_workflows.rs:571, crates/squad-core/tests/survey_workflows.rs:1296 | Survey workflow tests cover repair, missing ballots and valid revote wire shapes. |
| ac6bb1f1d63f7804 | cannot tell | crates/squad-core/tests/survey_workflows.rs:197, crates/squad-core/tests/survey_saved_result.rs:1; need report assertions spanning all named sections and visibility rules. |  |
| 17ab01b89934fef6 | false | crates/squad-core/src/prompts/inputs_probe.rs:1 | Probe-specific inputs are mapped in crates/squad-core/src/prompts/inputs_probe.rs. |
| 8409040851600746 | false | crates/squad-core/tests/prompt_requests_probe.rs:108-199 | Probe prompt request tests check blind initial roles and own-explanation-only prediction inputs. |
| 7dc5379f49b15800 | false | crates/squad-core/tests/prompt_requests_probe.rs:200, crates/squad-core/tests/probe_workflows.rs:1 | Probe prompt and workflow tests cover authorized repair and the locked prediction workflow. |
| f76648c55a1c2137 | false | crates/squad-core/tests/probe_export.rs:27, crates/squad-core/tests/prompt_requests_probe.rs:200 | Probe export and request tests cover saved report projection and case-authorized report repair. |
| 4525e0471aae9fc9 | false | crates/squad-core/tests/orchestrator/judge.rs:33, crates/squad-agents/tests/agents_resolver.rs:213 | Orchestrator judge and agent resolver tests cover concrete model conflicts and response-model mismatch. |
| 013cc1d234f7d2d6 | true on trunk | crates/squad-core/src/router/debates.rs:144, crates/squad-core/tests/router_debates.rs:602, crates/squad-core/src/orchestrator/judge.rs:221-303 |  |
| 061fd0526c903c9f | false | crates/squad-core/tests/room_clear.rs:18 | The room clear test verifies transcript, variables and score reset and expiry of old cursors. |
| 679585d3f8996af8 | cannot tell | crates/squad-core/tests/room_clear.rs:18; need a round-score-specific clear assertion. The named orchestrator/clear.rs file is absent. |  |
| d785fc6623ae36b6 | cannot tell | crates/squad-core/src/orchestrator/judge.rs:210; this verifies eligible prior state. Need the selection and preflight entry points for all retained states. |  |
| 86dfe18299fdb1c8 | false | crates/squad-core/tests/router_debates.rs:892, crates/squad-core/tests/room_judge.rs:1 | Router and room judge tests cover judge-only cancellation and explicit judging of retained debates. |
| 8ed98976e03b2abc | false | crates/squad-core/tests/m5b_debate_audit.rs:1, crates/squad-core/tests/m6_debate_recovery.rs:119 | The debate audit covers stop-all fencing and manual judging with committed scores only. |
| 956d785f84ce34e7 | false | crates/squad-core/tests/tournament_workflows.rs:346, crates/squad-core/tests/tournament_workflows.rs:379, crates/squad-core/tests/tournament_workflows.rs:503, crates/squad-core/tests/tournament_workflows.rs:718 | Tournament workflow tests cover entrants, queue draining, daily admission, call counts and k−1 rounds. |
| 54992eeed49a335c | false | crates/squad-core/tests/tournament_workflows.rs:272 | The tournament workflow test checks that clearing removes trophies. |
| c545d7c4a0a7e9a1 | true on trunk | crates/squad-store/src/tournaments.rs:42-79, crates/squad-core/tests/tournament_workflows.rs:18 |  |
| e8b711978c90da42 | false | crates/squad-store/src/tournaments.rs:79, crates/squad-core/tests/tournament_workflows.rs:18, crates/squad-core/tests/tournament_workflows.rs:324 | The tournament workflow commits private results, eliminates entrants and records exactly one champion. |
| 0170c0574d1d8d48 | false | crates/squad-core/tests/tournament_workflows.rs:18, crates/squad-core/tests/tournament_workflows.rs:503 | Tournament workflow tests verify private entrant histories and blind judge requests. |
| 9d0738c07c56ad25 | false | crates/squad-core/tests/tournament_workflows.rs:18, crates/squad-core/tests/tournament_workflows.rs:234, crates/squad-core/tests/tournament_workflows.rs:324 | Tournament workflow tests cover exactly-once results and trophies, replay and restart. |
| e49f3e84f9d80662 | cannot tell | crates/squad-core/tests/grill_workflows.rs:548; need the full admission fixture and exact error assertion. |  |
| 12093e92fbcd7fe7 | false | crates/squad-core/tests/router_fencing.rs:250, crates/squad-store/tests/clear.rs:7 | The router fencing and store clear tests cover removal of contest data and private rows. |
| 720a09faefcd820e | false | crates/squad-core/tests/grill_isolation.rs:342, crates/squad-core/tests/export.rs:438 | Grill workflow coverage verifies participant-only floor delivery and an attributed export appendix. |
| 4c156e2a75cbcadd | cannot tell | crates/squad-store/src/readers.rs:1, crates/squad-core/src/prompts/inputs_grill.rs:36; need the exact owner of projection selection and previous-round filtering. |  |
| f2ca8531fa754f27 | false | crates/squad-core/tests/grill_isolation.rs:342, crates/squad-core/tests/prompt_requests_grill.rs:79 | Core grill tests cover participant-only floor delivery and the no-repeat working projection. |
| dfa858934e2d55bf | cannot tell | crates/squad-core/src/orchestrator/census.rs:1; need the complete source selection and pass-seeding path. |  |
| b5bf38fbe8b04674 | true on trunk | crates/squad-core/tests/census_tally.rs:73-98, crates/squad-core/tests/census_tally.rs:190-220 |  |
| 8e980340c71dba5b | false | crates/squad-core/tests/census_workflows.rs:216, crates/squad-core/tests/census_tally.rs:73-98, crates/squad-core/tests/census_export.rs:10 | Census workflow, tally and export tests cover pass execution, finder arithmetic and reporting. |
| 362c9d85f9692512 | true on trunk | crates/squad-protocol/src/census.rs:1, crates/squad-protocol/src/envelopes.rs:361-385, crates/squad-protocol/src/envelopes.rs:1238 |  |
| 4c758b932e08185b | cannot tell | crates/squad-protocol/src/envelopes.rs:1238; need matching positive and negative fixtures for each field and reference rule. |  |
| a0095d6498aa9195 | true on trunk | crates/squad-store/src/census.rs:23-67, crates/squad-store/src/census.rs:120 |  |
| 0b7ebf0a15c96497 | true on trunk | crates/squad-core/tests/contest_storage.rs:428-440, crates/squad-core/tests/contest_storage.rs:590-606 |  |
| e67368e0b2b39087 | cannot tell | crates/squad-store/src/census.rs:58-120; need a fixture specifically asserting all three reader and finder conditions. |  |
| 9661586c7564a481 | true on trunk | crates/squad-store/tests/readers.rs:230-258, crates/squad-core/tests/survey_workflows.rs:726 |  |
| 0bc9605445ca5ef4 | true on trunk | crates/squad-core/tests/mode_recovery.rs:462-550 |  |
| dab5169945499ea1 | true on trunk | crates/squad-store/tests/event_pages.rs:228, crates/squad-core/tests/m5b_replay_audit.rs:10 |  |
| 328c3ebaa0e00960 | true on trunk | crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/router_fencing.rs:208-250 |  |
| 9005c5a7ec9300dd | cannot tell | crates/squad-store/src/census.rs:31, crates/squad-core/tests/census_tally.rs:190; need seed persistence and the exact nullable range validation assertion. |  |
| 78d5c93664483b51 | true on trunk | crates/squad-core/src/orchestrator/crosscheck.rs:180-205, crates/squad-core/tests/crosscheck_policy.rs:89-116 |  |
| 2e6fede5753c7ec0 | true on trunk | crates/squad-protocol/src/crosscheck.rs:1, crates/squad-protocol/src/envelopes.rs:237-260, crates/squad-protocol/src/envelopes.rs:1110 |  |
| 781554d9fb265e68 | cannot tell | crates/squad-protocol/src/envelopes.rs:1110; need fixtures covering all listed authoritativeness and anonymity cases. |  |
| f3da4405bc1be4c6 | true on trunk | crates/squad-store/src/crosscheck.rs:37-145 |  |
| 8453fa042e85bf1c | true on trunk | crates/squad-core/tests/contest_storage.rs:428-440, crates/squad-core/tests/contest_storage.rs:590-606 |  |
| 6724142caf24f7a0 | false | crates/squad-core/tests/prompt_requests_crosscheck.rs:77, crates/squad-core/tests/prompt_requests_crosscheck.rs:117, crates/squad-core/tests/crosscheck_policy.rs:89 | Core crosscheck tests exercise plan isolation, origin exclusion and fresh anonymous auditing. |
| d39aaba27a1a02a7 | true on trunk | crates/squad-store/tests/readers.rs:230-258, crates/squad-core/tests/survey_workflows.rs:726 |  |
| 03202df870c93e3f | true on trunk | crates/squad-core/tests/mode_recovery.rs:462-550 |  |
| b74f787e90fd7c95 | false | crates/squad-core/tests/crosscheck_policy.rs:216, crates/squad-core/tests/crosscheck_policy.rs:290, crates/squad-store/src/crosscheck.rs:108 | Core crosscheck tests cover cell retention and explicit human acceptance. The store checks acceptance versions. |
| 1811a1d5a064cf04 | true on trunk | crates/squad-store/tests/event_pages.rs:228, crates/squad-core/tests/m5b_replay_audit.rs:10 |  |
| afdf3d8ff6ebc2e9 | true on trunk | crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/router_fencing.rs:208-250 |  |
| 7c84179529317e45 | cannot tell | crates/squad-store/src/crosscheck.rs:37-57, crates/squad-store/src/crosscheck.rs:108-145; need evidence for the full seed, origin and reserved acceptance contract. |  |
| af31417f4cbc2425 | true on trunk | crates/squad-protocol/src/survey.rs:1, crates/squad-protocol/src/envelopes.rs:261-288, crates/squad-protocol/src/envelopes.rs:1285 |  |
| f710f0f158ee5d5a | cannot tell | crates/squad-protocol/src/envelopes.rs:1285; need positive and negative fixtures covering every listed condition. |  |
| deca2c95748f4431 | true on trunk | crates/squad-store/src/survey.rs:11-74, crates/squad-store/src/survey.rs:123, crates/squad-core/tests/survey_workflows.rs:197 |  |
| 9a62f8d15300aae6 | true on trunk | crates/squad-core/tests/contest_storage.rs:428-440, crates/squad-core/tests/contest_storage.rs:590-606 |  |
| e04c3fe49d43431f | cannot tell | crates/squad-core/tests/survey_workflows.rs:197, crates/squad-core/tests/survey_workflows.rs:726; need the duplicate-ballot tally assertion in the named store test. |  |
| 248408e9b58d3490 | true on trunk | crates/squad-store/tests/readers.rs:230-258, crates/squad-core/tests/survey_workflows.rs:726 |  |
| 518fe980a5624997 | true on trunk | crates/squad-core/tests/mode_recovery.rs:462-550, crates/squad-core/tests/survey_workflows.rs:1075 |  |
| e7e2d4d83051eef4 | true on trunk | crates/squad-store/tests/event_pages.rs:228, crates/squad-core/tests/m5b_replay_audit.rs:10 |  |
| 72f213db01abfc8e | true on trunk | crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/router_fencing.rs:208-250 |  |
| fe4ca0678b8ab21f | true on trunk | crates/squad-protocol/src/probe.rs:1, crates/squad-protocol/src/envelopes.rs:221-236, crates/squad-protocol/src/envelopes.rs:1337 |  |
| b81e8ef4d684e164 | cannot tell | crates/squad-protocol/src/envelopes.rs:1337; need positive and negative fixtures covering all listed conditions. |  |
| 2e2d46382a1b4246 | true on trunk | crates/squad-store/src/probe.rs:29-62, crates/squad-store/src/probe.rs:143-176 |  |
| c4f827b38186b949 | true on trunk | crates/squad-core/tests/contest_storage.rs:428-440, crates/squad-core/tests/contest_storage.rs:590-606 |  |
| 4bc6de8e63b4da4d | false | crates/squad-core/tests/prompt_requests_probe.rs:136-199, crates/squad-store/src/probe.rs:143-176 | Core probe request tests check blind role inputs and own-explanation predictions. The store persists accepted predictions. |
| 112c9e9c5ced70d1 | true on trunk | crates/squad-store/tests/readers.rs:230-258, crates/squad-core/tests/survey_workflows.rs:726 |  |
| 9cfc3f0dca7a284f | true on trunk | crates/squad-core/tests/mode_recovery.rs:462-550 |  |
| 8081cad4f54d90f6 | true on trunk | crates/squad-store/tests/event_pages.rs:228, crates/squad-core/tests/m5b_replay_audit.rs:10 |  |
| 76ce00a7fe2dc22b | true on trunk | crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/router_fencing.rs:208-250 |  |
| 732fa9e9ac5938b4 | true on trunk | crates/squad-protocol/src/config.rs:82, crates/squad-protocol/src/config.rs:773-822, setup.sh:1 |  |
| b2292df489134f10 | false | crates/squad-protocol/src/census.rs:1, crates/squad-protocol/src/envelopes.rs:361-385 | Protocol owns the typed mode payloads and registers their envelopes. |
| 9b81a7cb2eddcda1 | false | Cargo.toml:1-3, crates/squad-test-support/Cargo.toml:1 | The workspace has seven crates, including squad-test-support. |
| 9b98ee410c315a59 | true on trunk | crates/squad-protocol/src/constants.rs:9-10, crates/squad-protocol/src/config.rs:82-112 |  |
| 1e65d9017746f1f3 | true on trunk | crates/squad-protocol/src/constants.rs:16-22, crates/squad-protocol/src/parser/parser_tests.rs:178 |  |
| 99a877e2d6588685 | true on trunk | crates/squad-protocol/src/constants.rs:25-31, crates/squad-cli/src/env-help.md:36 |  |
| 075e68621ddf70a2 | true on trunk | docs/prompt-pack.md:47-61, crates/squad-core/src/prompts/inputs_grill.rs:70-95 |  |
| fedb53ed3baab0de | true on trunk | crates/squad-protocol/src/constants.rs:162-165, crates/squad-protocol/src/config.rs:788-807 |  |
| db9878ec76f9db1a | true on trunk | crates/squad-protocol/src/config.rs:773-783, crates/squad-protocol/src/envelopes.rs:1731, crates/squad-cli/src/env-help.md:5 |  |
| a22d78b9ce4d1693 | cannot tell | crates/squad-protocol/src/census.rs:9-21, crates/squad-store/src/census.rs:67; need exact eight-item and three-member checks. |  |
| c2e30871ea53d39e | cannot tell | crates/squad-protocol/src/crosscheck.rs:54-103, crates/squad-core/tests/crosscheck_policy.rs:89; need the exact cardinality validation for inventory candidates. |  |
| 79314544779ed633 | cannot tell | crates/squad-protocol/src/constants.rs:217-220; need the live HTTP 400 retry path and scope. |  |
| 91d936e810c2871d | true on trunk | crates/squad-agents/tests/agents_judge.rs:245-248, crates/squad-agents/tests/agents_judge.rs:439-504 |  |
| fa601e8b8a74f009 | cannot tell | crates/squad-protocol/src/config.rs:773-822; need the file parser and exact CLI lookup precedence. |  |
| 8d9362ea15ec1949 | true on trunk | crates/squad-cli/src/env-help.md:9, crates/squad-protocol/src/constants.rs:16-22, crates/squad-store/src/clear.rs:46 |  |
| 0f6fc1f055ed6e13 | true on trunk | crates/squad-cli/src/env-help.md:36-37, crates/squad-protocol/src/config.rs:922 |  |
| 24ca1ff00f90cb6a | cannot tell | crates/squad-protocol/src/config.rs:773-783, crates/squad-cli/src/diagnostics.rs:86; need branch evidence for example-file omission and the remainder of the seed behavior. |  |
| b569386f12c86972 | true on trunk | crates/squad-protocol/src/config.rs:591, crates/squad-agents/src/registry.rs:38, crates/squad-agents/tests/agents_resolver.rs:213 |  |
| 62726b9c621b04d2 | cannot tell | crates/squad-protocol/src/constants.rs:16-31, crates/squad-protocol/src/constants.rs:162-220; need each listed limit traced to its owning crate and runtime use. |  |
| a865998e42c02833 | cannot tell | crates/squad-protocol/src/verdict.rs:120, crates/squad-protocol/tests/verdict.rs:49-93 confirm verdict checks. Need coverage for the blanket claim about every declaration. |  |
| 651efe669085e524 | true on trunk | crates/squad-protocol/src/envelopes.rs:340, crates/squad-core/tests/room_clear.rs:18 |  |
| 66a0852047a44b04 | true on trunk | crates/squad-core/tests/tournament_workflows.rs:18, crates/squad-core/tests/tournament_workflows.rs:503, crates/squad-core/prompts/tournament.result.md:1 |  |
| b3baa92d25cbc1f6 | true on trunk | crates/squad-protocol/src/envelopes.rs:221-264, crates/squad-protocol/src/envelopes.rs:361-385, crates/squad-store/src/probe.rs:29 |  |
| ed3e75f0d8c53b44 | true on trunk | crates/squad-protocol/src/envelopes.rs:609, crates/squad-store/src/accounting.rs:188 |  |
| d792bad6491cb0c3 | cannot tell | crates/squad-core/tests/orchestrator/admission.rs:56-106; need exact wire names and complete auto-confirm dispatch path. |  |
| 8b0b5cfdefa6af63 | true on trunk | crates/squad-core/src/router/debates.rs:55-122, crates/squad-core/tests/m5b_debate_audit.rs:49, crates/squad-core/tests/e2e_room.rs:688 |  |
| 2ac168843198db17 | true on trunk | crates/squad-core/src/orchestrator/judge.rs:40, crates/squad-core/tests/m5_debate_audit.rs:200, crates/squad-core/tests/router_debates.rs:602 |  |
| f3e9844e11f1d381 | true on trunk | crates/squad-core/tests/m6_debate_recovery.rs:119 |  |
| 0ba80191e467638b | cannot tell | crates/squad-core/src/orchestrator/judge.rs:210, crates/squad-core/tests/router_debates.rs:892; need the complete transition table for each named state. |  |
| 6424b155854e10e5 | cannot tell | crates/squad-core/src/orchestrator/types.rs:9-45, crates/squad-core/src/prompts/inputs.rs:416; need every script mapped to the exact move vocabulary. |  |
| c5bd3ac732f71dc4 | cannot tell | crates/squad-core/tests/m5b_debate_audit.rs:49, crates/squad-core/tests/grill_workflows.rs:548; need the exact eligibility and griller assignment checks. |  |
| 47fe0d38e88e5e81 | cannot tell | crates/squad-core/tests/prompt_requests.rs:135-218, crates/squad-core/src/orchestrator/types.rs:39; need the exact CaseOpened field assertions. |  |
| 42aa8c36b528e77d | cannot tell | crates/squad-core/src/orchestrator/judge.rs:210, crates/squad-core/tests/agents_judge.rs:7; need request routing for both debate summons and follow-ups. |  |
| d60348bc12b63b5c | true on trunk | crates/squad-store/src/judge_repairs.rs:42, crates/squad-store/src/readers.rs:372, crates/squad-core/tests/agents_judge.rs:30 |  |
| 015ce8138786c04d | true on trunk | crates/squad-core/src/router/debates.rs:96-117, crates/squad-protocol/src/parser/review_tests.rs:161 |  |
| 166f3cb961fdf1e2 | true on trunk | crates/squad-store/src/clear.rs:46, crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/router_fencing.rs:250 |  |
| 4e1a31ab2ea812a6 | true on trunk | crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/router_fencing.rs:250 |  |
| ee34fc629f00f9dd | true on trunk | crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/room_clear.rs:130 |  |
| cb4debcc6b7956d6 | cannot tell | crates/squad-core/src/router/debates.rs:100-105; exact error assignment and bounds need tracing for the other listed cases. |  |
| 8a5b476b8e01bdaa | cannot tell | crates/squad-core/src/room.rs:83, crates/squad-cli/src/explain.rs:115; need the probe ordering and complete rendered message. |  |
| 727a2d9b2146e5e3 | true on trunk | crates/squad-protocol/src/parser/errors.rs:240, crates/squad-protocol/src/parser/validate_context_tests.rs:313, crates/squad-protocol/src/constants.rs:162, crates/squad-core/tests/orchestrator/admission.rs:151 |  |
| 6724af72daf58902 | true on trunk | crates/squad-protocol/src/parser/errors.rs:216-218 |  |
| dfe139ae6957b4c2 | true on trunk | crates/squad-protocol/src/work.rs:177, crates/squad-store/migrations/0001_initial.sql:202-225 |  |
| 804b921da3412775 | true on trunk | crates/squad-store/src/crosscheck.rs:83-107, crates/squad-core/tests/prompt_requests_crosscheck.rs:117 |  |
| cc64f462c38bb82f | cannot tell | crates/squad-core/src/orchestrator/stop.rs:1, crates/squad-core/tests/router_fencing.rs:208; need the exact protocol target mapping and pick cancellation. |  |
| 46b66e8bc87cf675 | true on trunk | crates/squad-core/src/router/census.rs:517, crates/squad-core/tests/census_workflows.rs:216 |  |
| b1da8b50d5aab627 | true on trunk | crates/squad-protocol/src/requests.rs:293 |  |
| ea59f299020c94fd | true on trunk | crates/squad-protocol/src/requests.rs:7, crates/squad-protocol/src/parser/types.rs:188 |  |
| beadebe644355703 | true on trunk | crates/squad-protocol/src/capabilities.rs:208-258, crates/squad-store/src/readers.rs:113, crates/squad-core/src/runtime/contexts.rs:79, crates/squad-agents/Cargo.toml:1 |  |
| 2939bca03f1cd26c | true on trunk | crates/squad-store/src/readers.rs:113-150, crates/squad-store/tests/readers.rs:230-258 |  |
| f2739cd70eb9567d | true on trunk | crates/squad-store/src/schema.rs:9-16 |  |
| cd9414bb004ad3a9 | true on trunk | crates/squad-store/migrations/0001_initial.sql:89 |  |
| afec03f5b8994609 | true on trunk | crates/squad-store/migrations/0001_initial.sql:210 |  |
| 8de9a5d26fc5a104 | true on trunk | crates/squad-store/migrations/0001_initial.sql:216 |  |
| 7780134f69ecc072 | true on trunk | crates/squad-store/migrations/0001_initial.sql:219 |  |
| 6f6df7a53c426de0 | true on trunk | crates/squad-store/migrations/0001_initial.sql:221 |  |
| 37ac0696db4089fe | true on trunk | crates/squad-store/migrations/0001_initial.sql:223 |  |
| 3814a28f2eeee6bc | true on trunk | crates/squad-store/migrations/0001_initial.sql:367 |  |
| 52ff1d92c5fbddee | true on trunk | crates/squad-store/migrations/0001_initial.sql:494 |  |
| 48a7f369cbb4efb9 | true on trunk | crates/squad-store/migrations/0001_initial.sql:496 |  |
| bccc6e41fe754061 | true on trunk | crates/squad-store/migrations/0001_initial.sql:518 |  |
| f32da1f925ad3ede | true on trunk | crates/squad-store/src/events.rs:13, crates/squad-store/src/events.rs:108-124 |  |
| 6f67bb25d9ad9704 | cannot tell | crates/squad-store/src/census.rs:23-58; need the pass snapshot writer and related schema columns for every named record. |  |
| 1fb4f0864ebe3c6d | true on trunk | crates/squad-store/migrations/0001_initial.sql:450-496, crates/squad-store/tests/clear.rs:7 |  |
| 15e6363532be5dcf | true on trunk | crates/squad-store/src/events.rs:1, crates/squad-store/tests/event_pages.rs:39 |  |
| b4f28d99686a8525 | true on trunk | crates/squad-core/src/prompts/inputs_tournament.rs:1, crates/squad-core/tests/tournament_workflows.rs:503 |  |
| ceec26af6bb0bdb3 | true on trunk | crates/squad-core/tests/survey_workflows.rs:197, crates/squad-core/tests/survey_workflows.rs:347 |  |
| 14153fc93ef5050f | true on trunk | crates/squad-agents/src/context.rs:101-114, crates/squad-core/prompts/debate.forfeit.md:1, crates/squad-core/prompts/debate.verdict.md:1 |  |
| b77b84788c48d395 | cannot tell | crates/squad-protocol/src/requests.rs:7, crates/squad-core/src/orchestrator/recovery.rs:9; need the exact startup probe persistence, non-room command and no-wait paths. |  |
| 2d582de18ea2d501 | cannot tell | crates/squad-core/tests/agents_judge.rs:237, crates/squad-core/tests/orchestrator/judge.rs:126; need the recovery allocation and no-recount path for the full claim. |  |
| 33cb54fee386880e | true on trunk | crates/squad-core/src/orchestrator/stop.rs:1, crates/squad-core/tests/m6_debate_recovery.rs:119 |  |
| 259104cd78c70539 | true on trunk | crates/squad-protocol/src/config.rs:376-409, crates/squad-cli/tests/configuration.rs:132 |  |
| c6181dc0ac336792 | true on trunk | crates/squad-store/tests/event_pages.rs:75, crates/squad-core/tests/room_clear.rs:18 |  |
| eab9c03cea89055a | cannot tell | crates/squad-store/src/events.rs:1, crates/squad-store/src/clear.rs:46; need retention coverage for each listed item. |  |
| 07e75cc14e46c684 | true on trunk | crates/squad-store/src/clear.rs:46, crates/squad-store/tests/clear.rs:7, crates/squad-core/tests/room_clear.rs:130 |  |
| 9b22a889547d1217 | true on trunk | crates/squad-protocol/src/parser/types.rs:188-209, crates/squad-core/src/router/tune.rs:146, crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:13 |  |
| a6cd644ef4139333 | cannot tell | crates/squad-core/src/router/tune.rs:146, crates/squad-core/src/router/bass_ackwards_prd.rs:374; need every shared contract checked against both implementations. |  |
| 3378127882144f1a | true on trunk | crates/squad-protocol/src/work.rs:10-36, crates/squad-core/src/router/tune.rs:251-271, crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:13 |  |
| b67eb520337471f9 | true on trunk | crates/squad-core/src/orchestrator/tune.rs:30-48, crates/squad-core/src/orchestrator/tune.rs:127, crates/squad-core/src/router/tune.rs:90 |  |
| 411a58792ff19c3b | true on trunk | crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:834, crates/squad-core/src/router/bass_ackwards_prd.rs:1257-1266 |  |
| 0715a66418d4158e | cannot tell | crates/squad-protocol/src/constants.rs:264, crates/squad-core/src/router/bounds.rs:225; the 1,024 visible cap is exact. Need all additional limits in the row. |  |
| 5db52430c368dcd6 | true on trunk | crates/squad-protocol/src/work.rs:14, crates/squad-protocol/src/work.rs:240, crates/squad-core/src/router/tune.rs:90 |  |
| e88c3c95b9288ebc | true on trunk | crates/squad-protocol/src/parser/types.rs:188-209, crates/squad-protocol/src/parser/types.rs:661, crates/squad-core/src/router/tune.rs:259 |  |
| 9db340439f1a3044 | true on trunk | crates/squad-protocol/src/parser/types.rs:200, crates/squad-protocol/src/parser/types.rs:662, crates/squad-protocol/src/work.rs:19-36 |  |
| a9106bfefebfe20a | cannot tell | crates/squad-protocol/src/parser/types.rs:480-500, crates/squad-core/src/router/bass_ackwards_prd.rs:374; need both seed paths and example-file omission. |  |
| a525d611e3dd29e1 | cannot tell | crates/squad-protocol/src/parser/types.rs:661-662, crates/squad-core/tests/bass_ackwards_prd_export.rs:1, crates/squad-core/tests/tune_export.rs:1; need the exact export usage and scope-to-kind definitions. |  |
| 27c536b0dbaf72cd | cannot tell | crates/squad-protocol/src/parser/errors.rs:117-124; need the exact grammar for the other refinement. |  |
| b4a74f4989c14711 | true on trunk | crates/squad-protocol/src/parser/errors.rs:117 |  |
| 3dcfd85b02ac592f | true on trunk | crates/squad-protocol/src/parser/errors.rs:119 |  |
| 112660bf2d9d074f | true on trunk | crates/squad-protocol/src/parser/errors.rs:122 |  |
| 2ade03265b15976a | true on trunk | crates/squad-protocol/src/parser/errors.rs:123 |  |
| 20404b5d416462e1 | false | crates/squad-tui/src/typeahead.rs:20-46 | The completion inventory lists $bass_ackwards_prd before $rank and $tune after $readback. |
| 3521571c3b31f6d9 | true on trunk | crates/squad-tui/src/typeahead.rs:46 |  |
| 427906df30204171 | true on trunk | crates/squad-tui/src/typeahead.rs:20-23 |  |
| 987c14c91d4efb9b | true on trunk | crates/squad-store/migrations/0019_tune.sql:1, crates/squad-store/migrations/0020_bass_ackwards_prd.sql:1, crates/squad-protocol/src/work.rs:14, crates/squad-core/src/router/tune.rs:1169 |  |
| 27bcb7308e24b2bb | true on trunk | crates/squad-protocol/src/parser/errors.rs:117-123, crates/squad-core/src/orchestrator/tune.rs:30-48, crates/squad-core/src/orchestrator/tune.rs:127 |  |
| 6a9464e60ae567b1 | cannot tell | crates/squad-core/src/router/tune.rs:146, crates/squad-core/src/router/tune.rs:1169; need default executor selection and all single-model and scoping assertions. |  |
| 13259d09b4a982ef | true on trunk | crates/squad-core/src/router/tune.rs:88-94, crates/squad-core/src/router/tune.rs:255, crates/squad-protocol/src/parser/types.rs:480 |  |
| ed4ab956a2bb8f30 | true on trunk | crates/squad-protocol/src/tune.rs:14, crates/squad-core/src/router/tune.rs:57 |  |
| d045d1fa06334cf8 | true on trunk | crates/squad-protocol/src/tune.rs:16, crates/squad-protocol/src/tune.rs:475 |  |
| 3d3dda121bc17277 | cannot tell | crates/squad-core/src/router/tune.rs:79-87, crates/squad-core/src/router/tune.rs:1447, crates/squad-protocol/src/tune.rs:475; need to verify every proposal field and bound against the exact fanout projection. |  |
| 7869c46eb932db8e | true on trunk | crates/squad-core/tests/tune_workflows.rs:696, crates/squad-protocol/src/work.rs:10-18 |  |
| c00030a411774704 | cannot tell | crates/squad-core/src/orchestrator/tune.rs:64-89, crates/squad-protocol/src/tune.rs:524; need all bounds and exact-coverage checks for the wire sheet. |  |
| ca9a2f07fa370617 | true on trunk | crates/squad-core/src/router/tune.rs:254-256, crates/squad-core/src/router/tune.rs:271 |  |
| 13ee472e7fdc1c58 | cannot tell | crates/squad-core/tests/tune_export.rs:13; need exact full-export contents, held-out regressions and lineage assertions. |  |
| 3543ce2f80124e7a | cannot tell | crates/squad-core/src/router/tune.rs:1579; need the TUI divider and progress assertions for the entire row. |  |
| b0273ee0566ab384 | true on trunk | crates/squad-core/src/router/tune.rs:72-107, crates/squad-core/src/router/tune.rs:254-271 |  |
| 9309c4f375ac3fb0 | cannot tell | crates/squad-core/src/router/bass_ackwards_prd.rs:1415, crates/squad-core/prompts/bass_ackwards_prd.done.md:1; need the exact output bounds and fresh-context assertions. |  |
| 3373f8074e7e846d | true on trunk | crates/squad-core/src/router/bass_ackwards_prd.rs:1257-1318, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:881 |  |
| 19822582147b0a45 | cannot tell | crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:834, crates/squad-protocol/src/bass_ackwards_prd.rs:603; need the exact maximum and every tree-shape invariant. |  |
| 4df00885bdadf98a | cannot tell | crates/squad-protocol/src/bass_ackwards_prd.rs:180, crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:233-244; need all cardinality and key-field checks. |  |
| 120734451cab96ec | cannot tell | crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:220, crates/squad-protocol/src/bass_ackwards_prd.rs:603; need the exact rotation and remaining readback fields. |  |
| 6bcf12d872b845d9 | true on trunk | crates/squad-protocol/src/bass_ackwards_prd.rs:603-612 |  |
| f61a7b58d06beec5 | cannot tell | crates/squad-protocol/src/bass_ackwards_prd.rs:269, crates/squad-core/src/router/bass_ackwards_prd.rs:1277; need exact one-to-one decision coverage and allowed verdict rules. |  |
| 4abca4a20fb7996f | cannot tell | crates/squad-protocol/src/bass_ackwards_prd.rs:269, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:938; need the full authorization and bounds verification for every edit variant. |  |
| 3e92b1bbceffdbcb | true on trunk | crates/squad-core/src/router/bass_ackwards_prd.rs:374, crates/squad-protocol/src/parser/types.rs:480-500, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:734 |  |
| 7b40ce2402df364b | false | crates/squad-core/src/router/bass_ackwards_prd.rs:1266, crates/squad-core/src/router/bass_ackwards_prd.rs:1302, crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:640 | The saved PRD uses exports/<slug>-<contestId>-prd.md under the data directory. |
| 9034c0cfc551e349 | cannot tell | crates/squad-core/src/router/bass_ackwards_prd.rs:1257-1318; need the report projection evidence for each listed field. |  |
| dc63992aa32942d3 | cannot tell | crates/squad-core/tests/bass_ackwards_prd_workflows.rs:644; need the TUI banner, exact dividers and interaction assertions. |  |
| 81dde1ae59189155 | true on trunk | crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:13-15, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:322 |  |
| f44721e696d30204 | false | crates/squad-core/src/router/bass_ackwards_prd.rs:1266, crates/squad-core/src/router/bass_ackwards_prd.rs:1302, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:314-322 | The saved PRD uses exports/<slug>-<id>-prd.md under the data directory, and the workflow checks its saved bytes. |
| 714f93385e586fbe | cannot tell | crates/squad-core/tests/bass_ackwards_prd_workflows.rs:734, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:881; need all hold, expiration and no-call assertions. |  |
| a30d4c2b0dbc45b2 | cannot tell | crates/squad-core/tests/bass_ackwards_prd_workflows.rs:843, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:866; need full daily-cap, quorum and partial-export behavior. |  |
| ceac607e6c9d8271 | true on trunk | scripts/release/verify_release.py:31, scripts/release/verify_release.py:176 |  |
| 5324f285b0bdba4c | true on trunk | scripts/release/verify_release.py:645-648, scripts/release/test_verify_release.py:96 |  |
| 4782e4429dc121c8 | true on trunk | scripts/release/verify_release.py:645-648, scripts/release/verify_release.py:703-713 |  |
| ddd177f78430b8eb | true on trunk | docs/reports/post-release-verification-2026-12-03/linux-build-logs/admission.json:2-7 (historical receipt) |  |
| 749b4b222be117de | true on trunk | docs/reports/post-release-verification-2026-12-03/linux-build-logs/linux-helper-build.log.gz:368-370 (decompressed historical log) |  |
| c48348d5ee9a4b1a | true on trunk | docs/reports/post-release-verification-2026-12-03/linux-build-logs/linux-pty-build.log.gz:459 (decompressed historical log), docs/reports/post-release-verification-2026-12-03/linux-build-logs/admission.json:7 |  |
| 9cc7b19b539e9d14 | true on trunk | scripts/e2e/tui.py:412-426 |  |
| 556e57b2ca9f0b30 | cannot tell | scripts/e2e/tui.py:412-426; need exact receipt or compiled marker evidence for both named hooks. |  |
| 624e290731fcacbf | cannot tell | scripts/release/verify_release.py:645-648; need the committed release baseline for the exact glibc 2.35 minimum. |  |
| f74c9e575cdd998f | true on trunk | scripts/release/verify_release.py:46-47, scripts/release/verify_release.py:703-713 |  |
| 0ecc3589d0513ebc | true on trunk | scripts/release/verify_release.py:46-47, scripts/release/verify_release.py:705 |  |
| dc1ea17a0a17bea9 | true on trunk | scripts/release/verify_release.py:705-712 |  |
| db7de0056f0db521 | true on trunk | scripts/release/verify_release.py:54, scripts/release/verify_release.py:624-630 |  |
| 58a3a4cac57766a0 | true on trunk | scripts/release/verify_release.py:52-53, scripts/release/verify_release.py:646-648 |  |
| 01666f89dc1b1dff | true on trunk | scripts/release/verify_release.py:624-630 |  |
| 693d6faf5c176df9 | cannot tell | scripts/release/verify_release.py:610; need the historical rehearsal record for the claim that live mode was never rehearsed. |  |
| e37d15a28708962a | true on trunk | scripts/release/verify_release.py:560-563 |  |
| f5875ec01e898926 | true on trunk | scripts/release/verify_release.py:52-53 |  |
| 5e443ad107409c75 | cannot tell | docs/live-smoke-2026-11-27-debug.md:7; need the original historical room receipt for reopening the stopped worker. |  |
| e32f0153a255b7a1 | cannot tell | docs/live-smoke-2026-11-27-debug.md:8; need the two original Grok receipt records and run revision. |  |
| 614277085844a524 | cannot tell | docs/live-smoke-2026-11-27-debug.md:9; need the original reconciliation receipt that confirms both amounts. |  |
| c4f3785512080d79 | cannot tell | docs/live-smoke-2026-11-27-debug.md:16; need the independent historical twelve-attempt accounting snapshot. |  |
