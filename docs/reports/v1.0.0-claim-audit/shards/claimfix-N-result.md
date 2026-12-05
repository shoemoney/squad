| id | verdict | evidence file:line | one-line note |
| --- | --- | --- | --- |
| c7784ffbea64597e | true | `docs/reports/v0.2.0-debug-reconciliation/summary.json:29` | The reconciliation receipt records the path and unchanged attempt count. |
| 9cfaed5650b34fa2 | true | `d4f0225:crates/squad-protocol/src/config.rs:390` | The dated source has six defaults and the fixture README documents the isolated zero-rate bug. |
| 77381f675893a9da | unverifiable | `docs/live-smoke-2026-11-27-debug.md:33` | The historical binary and checksum refer to a private temporary build. |
| cd7eabacf40df730 | true | `docs/reports/v0.2.0-debug-fixture/summary.json:3` | The saved run records exit 0, COMPLETE and isolated. |
| 22e9acd73b8fe4c1 | unverifiable | `docs/reports/v0.2.0-debug-fixture/summary.json:16` | The initial estimate and reservation are recorded, but the sampled peak has no retained series. |
| d1488398b6605648 | unverifiable | `docs/reports/v0.2.0-debug-fixture/summary.json:11` | The receipt verifies spend; it does not independently establish the sampled peak. |
| a7e885f3401516de | true | `docs/reports/v0.2.0-debug-fixture/summary.json:7` | The saved run gives elapsed time, final zero reservation and zero unknown calls. |
| 6138509f0957e42f | true | `docs/reports/v0.2.0-debug-fixture/README.md:13` | Three committed probes record the operator's answer continuations. |
| 0b6533a80596250a | unverifiable | `docs/reports/v0.2.0-debug-fixture/README.md:17` | The receipt mentions the illustrative patch, but the exact report text is outside Git. |
| 45f1111cb7cf8cc8 | unverifiable | `docs/reports/v0.2.0-debug-fixture/summary.json:2` | The receipt corroborates the dated path; private files cannot be rechecked. |
| a65a0d21ee686a7a | false | `crates/squad-core/src/prompts/embedded.rs:1` | Templates are under crates/squad-core/prompts and use include_str!. |
| 1168dcdfc8898365 | true | `crates/squad-protocol/src/config.rs:678` | Foundations owns the configured user name, personas and limits. |
| 6d2a1decc89da14c | true | `crates/squad-protocol/src/parser/types.rs:676` | The four names are reserved verbs and templates do not register commands. |
| 80d425f28662772d | false | `Cargo.toml:3` | The workspace glob includes the seventh crate, squad-test-support. |
| daeea57b381ad2a8 | true | `crates/squad-cli/src/env-help.md:9` | The round values are seeds and protocol provides the fixed limits. |
| ff3358445f3fba41 | true | `crates/squad-cli/src/diagnostics.rs:103` | Stored census passes take precedence and the step supplies its own prompt limit. |
| c897f2d17a07ce44 | true | `crates/squad-store/src/history.rs:102` | The store defers held projections until release and work fixes the history boundary. |
| 16a84e686c7d3def | true | `crates/squad-core/src/orchestrator/driver.rs:515` | A manual judge plan for a stopped debate is judge-only; question-first picks request judging. |
| ec6d2fe013614058 | true | `crates/squad-core/src/orchestrator/tournament.rs:246` | Judging uses round-local anonymized material and a separate judge also serves as peer fallback. |
| c4c44fd6e10dfed4 | true | `crates/squad-core/prompts/room.system.md:59` | The embedded member instructions contain this wording. |
| 91d5557808616f62 | true | `crates/squad-core/src/prompts/inputs.rs:65` | Configured member personas are excluded from judge compositions. |
| 7f06a85a76815cbb | true | `crates/squad-core/src/prompts/inputs.rs:321` | Opening uses the registered debate opening template. |
| a31b68762e1bebf4 | true | `crates/squad-core/src/prompts/inputs.rs:329` | Setup renders topic, instruction and original solutions with the setup template. |
| 719ae55e94af3b1a | true | `crates/squad-agents/src/agents/grill.rs:59` | Contest task requests use the application user name and their registered task template. |
| 8f14dea29eed6e8c | true | `crates/squad-agents/src/context.rs:113` | Application notices are framed as user messages. |
| e3392a5a0de197e6 | true | `crates/squad-core/src/router/tournaments.rs:1030` | The router renders each entrant's own result. |
| 1d4b52af13b4c923 | true | `crates/squad-core/src/router/tournaments.rs:1102` | The final tournament render uses the final placing template. |
| eacdadb21e014180 | false | `crates/squad-agents/src/agents/grill.rs:44` | Shared-floor history is sent in user messages without a name field. |
| 4bd6b7075cd85582 | true | `crates/squad-core/src/prompts/inputs.rs:163` | Case material is placed into the authorized judge task. |
| eeb906da794506f9 | true | `crates/squad-core/src/prompts/inputs_crosscheck.rs:69` | Repair fields feed the selected task composition. |
| fa67e34333cbb899 | true | `crates/squad-core/src/prompts/inputs_census.rs:27` | The renderer receives the actor's data and schema from the assigned step. |
| a148bf083f934e2c | true | `crates/squad-core/prompts/crosscheck.audit.md:1` | The fresh audit uses its dedicated task template. |
| e21e969e8a799cef | true | `crates/squad-agents/src/judge.rs:102` | Judge work uses the rendered system and single application user message. |
| 9c1afc4f3e48bc51 | true | `crates/squad-core/src/prompts/inputs.rs:149` | Round zero uses ordinary turn words and suppresses the closing requirement. |
| fa0c5ed794761f69 | not a claim | `crates/squad-core/src/prompts/embedded.rs:300` | This standalone filename labels a template excerpt. |
| 4948f592694bb701 | false | `crates/squad-core/src/router/tournaments.rs:301` | Tournament entries retain room words and have a separate visible ceiling of up to 8,192 tokens. |
| a7ea7e0e31393678 | true | `crates/squad-core/prompts/grill.question.md:10` | The shipped prompt asks for at most 150 words. |
| 03a3668109e4a111 | false | `crates/squad-protocol/src/grill.rs:259` | The validator accepts questions up to 200 words. |
| a9d4fcc3f5ba9923 | true | `crates/squad-core/prompts/grill.answer.md:7` | The embedded answer prompt describes a single shared word budget. |
| 519636dec3ddda02 | false | `crates/squad-core/src/prompts/inputs_grill.rs:69` | An explicit focus word ceiling can lower the configured rebuild limit. |
| 54e6141374a70c6b | true | `crates/squad-core/src/prompts/inputs_census.rs:27` | The mode prompt takes assigned data and an instantiated output schema. |
| 7247255be1476268 | true | `crates/squad-agents/src/agents/mod.rs:220` | Structured mode judges get the fixed mode effort and visible ceiling. |
| 4e8d84b6b7f9827d | true | `crates/squad-core/prompts/census.hunt.md:18` | The embedded prompt applies one generated-prose limit. |
| f2ea9572c93b3024 | true | `crates/squad-core/prompts/census.hunt.md:20` | The embedded prompt gives the three-quarters target. |
| 2adb7a464261970a | false | `crates/squad-protocol/src/census.rs:455` | The internal headline has an empty-result branch and public export rewrites the count label. |
| 8a7759ee2ce86b94 | true | `crates/squad-core/prompts/survey.revote.md:13` | The embedded revote prompt includes the evidential-limit instruction. |
| 9a7e413163dca82a | true | `crates/squad-core/prompts/survey.report.md:29` | The report prompt counts prose across the whole object. |
| 019a395f828e4096 | true | `crates/squad-core/prompts/survey.report.md:33` | The report prompt states the oversize rejection condition. |
| e4d5fbade62a2c11 | true | `crates/squad-core/prompts/probe.predict.md:15` | The prediction prompt limits the reply to supplied outcome IDs. |
| 6eb0a0005e623fbb | true | `crates/squad-core/prompts/probe.report.md:42` | The report prompt calls for explaining the evidence limit. |
| b5bf86474f645c68 | true | `crates/squad-core/src/prompts/inputs.rs:48` | The base member prompt takes nicks from configured agents in order. |
| d520f728ddfe2bfd | true | `crates/squad-protocol/src/config.rs:678` | The configured default is the user. |
| 61aedcc5c666545b | true | `crates/squad-core/src/prompts/inputs.rs:359` | The member prompt receives the target's configured persona. |
| 66f6c747705ea7b6 | true | `crates/squad-protocol/src/constants.rs:34` | The ordinary word limit is 500 and tournament entries use the room limit. |
| de4034c007635223 | true | `crates/squad-core/src/prompts/inputs.rs:149` | Round zero and nonfinal turns use the ordinary turn value; numbered finals use the final value. |
| d2848e682e8717f4 | true | `crates/squad-core/src/router/grill.rs:153` | The frozen answer word budget comes from turn_words. |
| 803746b87fb752cc | false | `crates/squad-core/src/prompts/inputs_grill.rs:90` | Both derived field limits have a floor of one; the historical overshoot measurements are uncorroborated. |
| 1314d72ad630ef0a | false | `crates/squad-core/src/prompts/inputs_grill.rs:69` | The renderer clamps the configured limit when focus specifies a smaller ceiling. |
| 937cf9312ce216be | true | `crates/squad-core/src/prompts/inputs_survey.rs:60` | The rendered word limit is supplied with the step data and schema. |
| fb79f4f1b0f2a97f | false | `crates/squad-agents/src/judge.rs:117` | Round scoring uses low effort, but ordinary final verdict effort comes from the assigned binding. |
| 41a101e5a39112bf | true | `crates/squad-core/src/prompts/load.rs:19` | Only registered files are loaded and missing overrides retain embedded defaults. |
| acb4aebd15030bfa | true | `crates/squad-core/src/router/forecast.rs:924` | Forecast uses fixed frame and revision limits and configured room and plan limits. |
| def4561c22e3069d | true | `crates/squad-core/prompts/decide.score.md:1` | The decision prompts define the listed step limits. |
| 4849ac979b0aceed | true | `crates/squad-core/src/router/blow_it_up.rs:171` | Challenge and ruling use plan words; the attack template specifies 700. |
| ef56b638e80a95be | true | `crates/squad-core/src/router/trace.rs:879` | Trace uses plan and room limits by step, with a fixed 900-word extraction template. |
| 59788f579f94d3c3 | true | `crates/squad-core/src/router/rank.rs:727` | Rank compares within 800 words and explains within room words. |
| c5840f7e7bb75c09 | false | `v0.8.0:crates/squad-tui/src/now_what.rs:1208` | The shipped leave option reads Back to the room. |
| 2caf5cf178e4ce1d | true | `v0.8.0:crates/squad-protocol/src/parser/types.rs:648` | The released alias resolves to Negative Nancy and the tool documents the round range. |
| c784c176e33857c1 | true | `v0.8.0:README.md:610` | The tagged release documents 19 built-in palettes and the picker controls. |
| 6f76c2a545d87ade | true | `v0.8.0:crates/squad-cli/src/mcp/mod.rs:141` | The tool specifies two attack halves, a full revision and the listed range. |
| 3e0ec11ab277194a | true | `v0.8.0:crates/squad-cli/src/mcp/backend/modes.rs:252` | This tool rejects a rounds setting and returns ranked surviving findings. |
| 20e7c0c339adcdfc | true | `v0.8.0:crates/squad-cli/src/mcp/mod.rs:173` | Entrants vote, the judge can break ties and rounds follow entrant count. |
| 91d3c8452c480753 | true | `v0.8.0:crates/squad-cli/src/mcp/mod.rs:189` | The first selected member leads; default three, range one to ten. |
| 02228c806e2008e6 | true | `v0.8.0:crates/squad-cli/src/mcp/backend/modes.rs:316` | Forge disallows a rounds override and its tool describes drafting, critique and fusion. |
| aa829f8ee20ebfaa | false | `v0.8.0:crates/squad-cli/src/mcp/backend/modes.rs:252` | The proposed roadmap wording implies general round controls; only Negative Nancy and Grill accept them. |
| c5cd492c037ea678 | true | `676a336c:README.md:172` | Both pins were v0.7.0 at the draft baseline; the tag uses v0.8.0. |
| 25967dabfbe8839a | true | `v0.8.0:README.md:539` | The screenshot still showed v0.7.0 at the tagged release, as described by its alt text. |
| d956d8899d6d73cc | true | `676a336c:README.md:1693` | The historical key table lacked Ctrl+G; the release added it. |
| a0f7e915c4965840 | true | `676a336c:README.md:2061` | The baseline CLI section lacked the flags; the tagged README documents them. |
| d98b6fca58eea294 | false | `676a336c:README.md:2407` | The variable entry refers to the theme-list command rather than spelling out the names. |
| aaafbf521d0f49b1 | true | `scripts/review-kit/v2/journeys.py:59` | The harness makes results read-only, then verifies an explicit nonempty recovery save. |
| 7237c5e99c00cc2d | true | `scripts/review-kit/v2/journeys.py:109` | The chaos case verifies reader, nonempty PRD, distinct failures and Enter-only dispatch. |
| d7e557e6e6beda9b | true | `scripts/review-kit/v2/journeys.py:90` | The chaos fixture drives a synthetic contest and its follow-up steps. |
| 5adb6df05b70eebb | true | `scripts/review-kit/v2/harness.py:50` | The gate suppresses HTTP logging and its captured events omit credentials and bodies. |
| 7ff5b65076cf31b2 | true | `scripts/review-kit/v2/journeys.py:173` | The matrix enumerates the screens, dispatches the five keys and records paired captures. |
| 7716ca400c599b7c | true | `scripts/review-kit/v2/journeys.py:197` | The bounded observation records exit receipts and explicitly checks F1. |
| b6998dcd10ae0416 | true | `scripts/review-kit/v2/journeys.py:297` | The suite schedules the five lifecycle cases for each size. |
| be3ad6be16478011 | true | `scripts/review-kit/v2/harness.py:213` | The lifecycle checks cancellation first, then restoration calls quit and checks terminal state. |
| f11e937e1b85285f | true | `crates/squad-tui/src/review_state.rs:125` | The post-initialization fault is feature-gated. |
| 036ade144b358b21 | true | `scripts/review-kit/v2/run-all.sh:5` | The runner exports auto when no mode was specified. |
| 7bc380d9ec02894f | unverifiable | `docs/review-kit/v3/report.md:136` | The dated native run is recorded, but the host's permission state cannot be rechecked from Git. |
| 550070cb2c298070 | unverifiable | `docs/review-kit/v3/report.md:142` | The run records working native geometry; the prior 22-point host observation is private. |
| 569685a2463f5783 | true | `scripts/review-kit/v2/mac_capture.py:37` | Metadata extraction records terminal details, display metadata and scale. |
| e36fd86a33216bef | true | `scripts/review-kit/v2/journeys.py:247` | Explicit native mode raises the preflight failure. |
| 41d16174b928abae | true | `scripts/review-kit/v2/journeys.py:234` | Explicit rasterised mode skips native preflight. |
| 58430983f03562f3 | unverifiable | `docs/review-kit/v2/README.md:155` | The historical runner binary path is host-local. |
| fe0c03f33759827f | true | `scripts/review-kit/v2/mac_capture.py:42` | AppleScript subprocess calls have a 15-second timeout. |
| 7ff377f6e05fff9d | true | `scripts/review-kit/v2/drive.py:59` | The old driver exposes strict native capture; the executable runner also performs preflight. |
