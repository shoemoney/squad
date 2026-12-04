| id | true on trunk / false / branch-only / cannot tell | evidence file:line | corrected wording if false |
| --- | --- | --- | --- |
| 2292841711f97ad7 | false | `crates/squad-protocol/src/contest.rs:8`; `crates/squad-protocol/src/parser/types.rs:659` | “Release trunk defines 19 contest kinds, including all nine modes specified here.” |
| d625191145266925 | cannot tell | `crates/squad-protocol/src/contest.rs:8`; The common inventory is present. Full inheritance of every listed engine behavior across all nine modes was not established. |  |
| 19c3940651a6ac24 | true on trunk | `crates/squad-protocol/src/parser/types.rs:659`; `crates/squad-protocol/src/parser/parser.rs:757`; `crates/squad-protocol/src/parser/errors.rs:135` |  |
| 6166f625192b06a7 | false | `crates/squad-core/tests/forge_workflows.rs:273`; `crates/squad-tui/src/typeahead.rs:9` | “Forge selects a fusion or retains the best original draft. Tournament selects a winning entry.” |
| d09ed208310fe11a | cannot tell | `crates/squad-tui/src/typeahead.rs:17`; The forecast description is present. The full survey comparison needs report evidence. |  |
| 6a68a256a69ccc08 | cannot tell | `crates/squad-protocol/src/parser/errors.rs:156`; `crates/squad-tui/src/typeahead.rs:13`; The comparison to debate rewarding rhetoric lacks a measurable code contract. |  |
| 8c6ad494808279a8 | cannot tell | `crates/squad-tui/src/typeahead.rs:24`; The negative assertion about all earlier modes was not established. |  |
| 7a62b89653bdcfc0 | cannot tell | `crates/squad-tui/src/typeahead.rs:29`; The negative assertion about all comparison modes was not established. |  |
| 7326f54b44bd5291 | cannot tell | `crates/squad-tui/src/typeahead.rs:45`; The description establishes ambiguity detection, but cannot guarantee uniform interpretation by every reader. |  |
| 6ca90034694cce21 | cannot tell | `crates/squad-tui/src/typeahead.rs:38`; `crates/squad-tui/src/typeahead.rs:43`; The exact Probe comparison needs workflow evidence. |  |
| 8eb1ffe60d3dfeec | cannot tell | `crates/squad-tui/src/typeahead.rs:39`; The exact Survey comparison needs workflow evidence. |  |
| 0dcfb2ed0858e423 | cannot tell | `crates/squad-tui/src/typeahead.rs:25`; The tournament single-prompt comparison needs workflow evidence. |  |
| d4e34d5564c828d3 | true on trunk | `crates/squad-core/tests/readback_workflows.rs:297`; `crates/squad-core/tests/debugging_workflows.rs:335` |  |
| 7477443dd695b012 | cannot tell | `crates/squad-protocol/src/envelopes.rs:155`; The event name is present, but all hold, claim and queue side effects were not traced. |  |
| 27f8606bd6b89692 | cannot tell | `crates/squad-protocol/src/envelopes.rs:157`; The event name is present, but expected-version fencing and all queue side effects were not traced. |  |
| f50af53c3b7fb5b8 | cannot tell | `crates/squad-core/tests/readback_workflows.rs:395`; Readback completion is covered, but partial-answer handling across the modes needs verification. |  |
| 45a805d8be8b803f | cannot tell | `crates/squad-core/tests/debugging_workflows.rs:335`; The exact stop reason and retention behavior were not traced. |  |
| c3a98680170700d9 | cannot tell | `crates/squad-core/tests/readback_workflows.rs:297`; The pause is covered, but timeout and silent-default behavior were not established. |  |
| b8c1775d1d070943 | true on trunk | `crates/squad-protocol/src/parser/parser.rs:58`; `crates/squad-protocol/src/parser/parser.rs:758` |  |
| 79f20734718f823b | true on trunk | `crates/squad-protocol/src/parser/parser.rs:68` |  |
| a0f27c24e313ed7f | true on trunk | `crates/squad-protocol/src/parser/types.rs:660`; `crates/squad-protocol/src/contest.rs:14` |  |
| f174597bac5ee2c5 | true on trunk | `crates/squad-protocol/src/parser/types.rs:663`; `crates/squad-protocol/src/contest.rs:16` |  |
| 68ad86daded77c31 | true on trunk | `crates/squad-protocol/src/parser/types.rs:664`; `crates/squad-protocol/src/contest.rs:18` |  |
| e93b3a1989c14754 | true on trunk | `crates/squad-protocol/src/parser/types.rs:665`; `crates/squad-protocol/src/contest.rs:20` |  |
| c08a8e998db43d6c | cannot tell | `crates/squad-protocol/src/parser/types.rs:64`; `crates/squad-protocol/src/parser/types.rs:666`; `crates/squad-protocol/src/contest.rs:22`; The spellings are explicit in these enums. The universal claim about every enum was not established. |  |
| 1ddc53b2850f2557 | true on trunk | `crates/squad-protocol/src/parser/types.rs:668`; `crates/squad-protocol/src/contest.rs:26` |  |
| 270c5316e5b731fa | cannot tell | `crates/squad-protocol/src/parser/types.rs:70`; `crates/squad-protocol/src/parser/types.rs:669`; `crates/squad-protocol/src/contest.rs:28`; The exact F12 binding and module layout still need verification. |  |
| e945ef7e5690fccd | true on trunk | `crates/squad-protocol/src/parser/types.rs:670`; `crates/squad-protocol/src/contest.rs:30` |  |
| cbceb0f89212522a | true on trunk | `crates/squad-protocol/src/parser/types.rs:671`; `crates/squad-protocol/src/contest.rs:32` |  |
| 85e34b9befe8b7d6 | false | `crates/squad-protocol/src/forge.rs:7`; `crates/squad-protocol/src/debugging.rs:6`; `crates/squad-tui/src/typeahead.rs:197` | “Each of these modes ships with its protocol ENABLED switch set to true.” |
| b3c7cf4fed40b798 | cannot tell | `crates/squad-protocol/src/parser/PARSER.md:7`; `crates/squad-protocol/src/parser/errors.rs:170`; `crates/squad-protocol/src/config.rs:339`; Defaults and bounds are recorded, but the full seed and freeze lifecycle was not traced. |  |
| 4c2dab1c5e45d2c8 | cannot tell | `crates/squad-protocol/src/parser/types.rs:659`; `crates/squad-protocol/src/parser/parser.rs:1266`; All nine verbs are declared. Exact AST coverage and all delimiter cases need verification. |  |
| 15408b4735b8edce | cannot tell | `crates/squad-protocol/src/parser/context.rs:15`; `crates/squad-protocol/src/parser/parser.rs:75`; `crates/squad-protocol/src/parser/parser.rs:770`; The types are present, but the two continuation paths were not both verified. |  |
| ce04102f3b019562 | true on trunk | `crates/squad-protocol/src/parser/types.rs:56`; `crates/squad-core/src/export/mod.rs:106` |  |
| 07777223f92c6c6b | cannot tell | `crates/squad-protocol/src/parser/examples.json:2661`; `crates/squad-protocol/src/parser/examples.json:3230`; No fixture-by-fixture comparison against the 166-case baseline or exhaustive error coverage was established. |  |
| b6a550d85d4e5e6b | cannot tell | `crates/squad-core/src/export/mod.rs:106`; CLI-specific report and AWAITING_HUMAN rendering need verification. |  |
| e4ceca9301ec2991 | cannot tell | `crates/squad-protocol/src/parser/parser.rs:1266`; The complete selector and PlanSource matrix across nine modes was not established. |  |
| ddd2747cd2adc400 | false | `crates/squad-protocol/src/parser/errors.rs:137` | “$negotiate needs at least four participating members; the judge is separate. Choose at least four models in /models (TUI), then retry the saved brief.” |
| 4a490c6940f8a938 | true on trunk | `crates/squad-protocol/src/parser/errors.rs:156` |  |
| bddc5871ae6e0b15 | true on trunk | `crates/squad-protocol/src/parser/errors.rs:157` |  |
| 6dc6003b0afdf24f | true on trunk | `crates/squad-protocol/src/parser/errors.rs:158`; `crates/squad-protocol/src/parser/errors.rs:159` |  |
| ac0e39e8580547b6 | true on trunk | `crates/squad-protocol/src/parser/errors.rs:168` |  |
| c923c5cc7800d542 | false | `crates/squad-tui/src/typeahead.rs:8`; `crates/squad-tui/src/typeahead.rs:43` | “The nine modes appear throughout MODE_INVENTORY.” |
| 4300b4862704fbd5 | true on trunk | `crates/squad-tui/src/typeahead.rs:10` |  |
| de73227d1c744e3b | true on trunk | `crates/squad-tui/src/typeahead.rs:18` |  |
| db2c60f1003a46fe | true on trunk | `crates/squad-tui/src/typeahead.rs:14` |  |
| 46a2377f74805b1f | true on trunk | `crates/squad-tui/src/typeahead.rs:24` |  |
| 05b486b0c82c95bd | true on trunk | `crates/squad-tui/src/typeahead.rs:30` |  |
| 7fba4df2a0385c55 | true on trunk | `crates/squad-tui/src/typeahead.rs:45` |  |
| 509fc0c4fd0b4353 | true on trunk | `crates/squad-tui/src/typeahead.rs:38` |  |
| 28b72a1e73db3a1d | true on trunk | `crates/squad-tui/src/typeahead.rs:41` |  |
| e4d300cea9f4df4a | true on trunk | `crates/squad-tui/src/typeahead.rs:25` |  |
| f8b09548706f2571 | false | `crates/squad-cli/src/mcp/mod.rs:203`; `crates/squad-cli/src/mcp/mod.rs:219`; `crates/squad-cli/src/mcp/mod.rs:251`; `crates/squad-cli/src/mcp/mod.rs:267`; `crates/squad-cli/src/mcp/mod.rs:295` | “MCP exposes roster discovery, ask, Negative Nancy, Blow It Up, Grill, Forge and tournament tools.” |
| 782d9abc141a828b | true on trunk | `crates/squad-protocol/src/forge.rs:7`; `crates/squad-protocol/tests/forge.rs:46` |  |
| 6c42f84b5de30c14 | cannot tell | `crates/squad-store/migrations/0009_new_modes.sql:37`; The migration is present, but the per-mode store test layout was not established. |  |
| fae54a801f50aefc | false | `crates/squad-agents/src/agents/forge.rs:1`; `crates/squad-agents/tests/support/offline/forge.rs:1` | “Forge’s agent source is in src/agents/forge.rs and its offline fixture is in tests/support/offline/forge.rs.” |
| 03ec192f284b76d5 | cannot tell | `crates/squad-core/src/prompts/embedded.rs:53`; `crates/squad-core/tests/forge_workflows.rs:298`; `crates/squad-core/tests/forge_export.rs:5`; The full file-template inventory, including inputs modules, was not established. |  |
| 3add9a5e7006afa4 | cannot tell | `crates/squad-tui/tests/forge_view.rs:55`; The fixture exists, but the full three-path layout for all nine modes was not established. |  |
| afe43447d0eb4f1a | cannot tell | `crates/squad-core/prompts/forge.rank.md:1`; `crates/squad-core/src/router/forge.rs:634`; Schema and quorum are evidenced. Per-voter shuffling, fresh context and fanout scope still need verification. |  |
| 54702d3140a1c50c | cannot tell | `crates/squad-core/src/router/forge.rs:645`; Exact fuser selection and persistence before dispatch were not established. |  |
| 033f044be767375f | true on trunk | `crates/squad-core/src/router/forge.rs:530`; `crates/squad-core/tests/forge_export.rs:5` |  |
| 22606c6116824f1e | cannot tell | `crates/squad-core/tests/forge_export.rs:5`; The full report and export appendix inventory was not established. |  |
| eb717f15fec145b9 | cannot tell | `crates/squad-tui/tests/forge_view.rs:55`; The two exact verdict lines and default collapse were not established. |  |
| 4b436949404dfefb | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:17`; `crates/squad-core/tests/forge_workflows.rs:298` |  |
| 60e658a56e7fddc0 | true on trunk | `crates/squad-core/src/router/forecast.rs:547`; `crates/squad-core/src/router/forecast.rs:579` |  |
| b2f009a74381f0d1 | cannot tell | `crates/squad-core/prompts/forecast.frame.md:2`; `crates/squad-core/prompts/forecast.revise.md:4`; `crates/squad-core/prompts/forecast.estimate.md:2`; `crates/squad-core/prompts/forecast.cruxes.md:2`; The two dynamic limits need evidence from request construction. |  |
| 23ca01f4cd739ea0 | cannot tell | `crates/squad-core/tests/forecast_export.rs:37`; `crates/squad-core/tests/forecast_export.rs:60`; The complete field inventory and exact signpost heading were not established. |  |
| a935d761bdaa1305 | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:24`; `crates/squad-core/tests/forecast_workflows.rs:226` |  |
| 1668e74a315b5f87 | cannot tell | `crates/squad-core/prompts/decide.options.md:1`; `crates/squad-core/src/router/decide.rs:981`; Exact fresh-context fanout and threshold were not established. |  |
| d88650426a718845 | cannot tell | `crates/squad-core/prompts/decide.score.md:1`; `crates/squad-core/src/router/decide.rs:983`; Exact token cap, shuffle and quorum were not established. |  |
| fbd6f704eb42e357 | true on trunk | `crates/squad-core/src/router/decide.rs:887`; `crates/squad-core/src/router/decide.rs:904` |  |
| 8bbcbefe7374098e | cannot tell | `crates/squad-core/prompts/decide.options.md:1`; `crates/squad-core/prompts/decide.shortlist.md:1`; `crates/squad-core/prompts/decide.criteria.md:1`; `crates/squad-core/prompts/decide.freeze.md:1`; `crates/squad-core/prompts/decide.score.md:1`; `crates/squad-core/prompts/decide.explain.md:1`; The last prompt says 1200 words, but its equivalence to W_plan was not established. |  |
| 8a6a425a808a92e0 | cannot tell | `crates/squad-core/tests/decide_export.rs:45`; `crates/squad-core/tests/decide_workflows.rs:539`; Full report and appendix fields were not established. |  |
| 94859945b118ef73 | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:31`; `crates/squad-core/tests/new_mode_counts.rs:38` |  |
| b47f924d2ce2a68c | cannot tell | `crates/squad-core/prompts/negotiate.brief.md:1`; `crates/squad-core/tests/negotiate_workflows.rs:699`; Exact input and failure-path details were not fully established. |  |
| 4c9ab0c4acf918fa | true on trunk | `crates/squad-core/src/router/negotiate.rs:559`; `crates/squad-core/src/orchestrator/negotiate.rs:53` |  |
| 8d33a1243837e199 | cannot tell | `crates/squad-core/prompts/negotiate.brief.md:1`; Exact dependsOnAssumptions and overlap enum coverage need schema evidence. |  |
| 8fc8e375f131594c | cannot tell | `crates/squad-core/tests/negotiate_workflows.rs:550`; `crates/squad-core/tests/negotiate_workflows.rs:635`; `crates/squad-core/tests/negotiate_workflows.rs:644`; Counts and early release are covered, but the general formulas were not established. |  |
| 31262c745f466950 | cannot tell | `crates/squad-core/tests/negotiate_export.rs:81`; `crates/squad-core/tests/negotiate_workflows.rs:836`; Full report and private export field coverage was not established. |  |
| 0ac9d44a58dbfe54 | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:45`; `crates/squad-core/tests/negotiate_workflows.rs:635` |  |
| 4a3f8ffaaac458a1 | cannot tell | `crates/squad-core/prompts/blow_it_up.challenge.md:3`; The prompt establishes verdict constraints, but fanout and failed-ballot behavior were not fully traced. |  |
| 34b8be884e0a98a4 | true on trunk | `crates/squad-core/src/router/blow_it_up.rs:1097`; `crates/squad-core/src/router/blow_it_up.rs:1108` |  |
| 86cb520ebacf4058 | cannot tell | `crates/squad-core/prompts/blow_it_up.attack.md:4`; `crates/squad-core/prompts/blow_it_up.challenge.md:3`; `crates/squad-core/prompts/blow_it_up.rule.md:4`; The W_plan argument at both call sites was not established. |  |
| 5ba0e6c45901743a | cannot tell | `crates/squad-core/tests/blow_it_up_export.rs:5`; `crates/squad-core/tests/blow_it_up_export.rs:36`; `crates/squad-core/tests/blow_it_up_workflows.rs:609`; Full report and export fields were not established. |  |
| c3341bfff68b672e | cannot tell | `crates/squad-tui/src/widgets/blow_it_up.rs:51`; `crates/squad-core/tests/blow_it_up_export.rs:36`; Exact banner, divider and severity color behavior was not all established. |  |
| 603ea9755090ad87 | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:52`; `crates/squad-core/tests/blow_it_up_workflows.rs:238` |  |
| 58be769a62b3351f | true on trunk | `crates/squad-core/tests/readback_workflows.rs:293`; `crates/squad-protocol/src/parser/PARSER.md:8`; `crates/squad-core/tests/new_mode_counts.rs:60` |  |
| 2fbf755a7ffd8eb1 | cannot tell | `crates/squad-core/src/router/readback.rs:605`; `crates/squad-core/src/router/readback.rs:624`; Completion is evidenced, but the exact REPORTING transition and report event spelling were not established. |  |
| f6339bce99aea0d8 | cannot tell | `crates/squad-core/tests/readback_workflows.rs:309`; `crates/squad-core/tests/readback_workflows.rs:330`; `crates/squad-core/tests/readback_workflows.rs:395`; Replacement, partial continuation and no-answer completion are evidenced, but visibility of support counts was not established. |  |
| 9be42f722111b759 | true on trunk | `crates/squad-core/src/orchestrator/readback.rs:21`; `crates/squad-core/tests/new_mode_counts.rs:59`; `crates/squad-core/tests/readback_workflows.rs:711` |  |
| e58d00055b8d6cfa | cannot tell | `crates/squad-core/tests/readback_export.rs:4`; Raw answers and final rewrite are covered, but all entries in both inventories still need verification. |  |
| caf4b0b889ab560b | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:59` |  |
| 1f9eada6822f5e83 | cannot tell | `crates/squad-core/tests/readback_workflows.rs:309`; `crates/squad-core/tests/readback_workflows.rs:325`; Exact unknown-entry and unknown-letter coverage was not established. |  |
| ba532ca72209b042 | cannot tell | `crates/squad-core/tests/readback_workflows.rs:330`; `crates/squad-core/tests/readback_workflows.rs:837`; Partial rewrite is covered, but a one-of-three byte-identity assertion was not established. |  |
| 956bb27bfd02bfb7 | cannot tell | `crates/squad-core/tests/new_mode_counts.rs:66`; `crates/squad-core/tests/debugging_workflows.rs:322`; `crates/squad-protocol/src/parser/PARSER.md:8`; The Debug loop and default are covered, but the Probe comparison was not verified. |  |
| 1767831d8cc786c8 | cannot tell | `crates/squad-core/src/router/debugging.rs:942`; `crates/squad-core/src/router/debugging.rs:971`; Exact prompt filename, failure token and export retention after judge exhaustion need verification. |  |
| e70e0847f526b7f9 | true on trunk | `crates/squad-core/tests/debugging_workflows.rs:322`; `crates/squad-core/tests/debugging_workflows.rs:415` |  |
| 16be9cb2a64cfbeb | cannot tell | `crates/squad-core/src/orchestrator/debugging.rs:22`; `crates/squad-core/tests/new_mode_counts.rs:66`; Both formulas and the six-member count are present, but early release was not established. |  |
| b889826780cbdf38 | true on trunk | `crates/squad-core/src/orchestrator/debugging.rs:89`; `crates/squad-core/tests/debugging_export.rs:35` |  |
| 84486ee88a0c7517 | cannot tell | `crates/squad-core/tests/debugging_export.rs:35`; `crates/squad-core/tests/debugging_workflows.rs:552`; Full report and export inventory was not established. |  |
| 81222530e17616c5 | cannot tell | `crates/squad-tui/src/widgets/debugging.rs:15`; The placeholder is exact, but every divider, the box and row coloring were not established. |  |
| a0223ec00d1fabf6 | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:66` |  |
| e6d4efd8323a0058 | cannot tell | `crates/squad-core/src/orchestrator/debugging.rs:33`; `crates/squad-core/tests/debugging_workflows.rs:415`; The full tally fixture matrix was not verified. |  |
| 930141d5239d97b3 | cannot tell | `crates/squad-core/prompts/trace.extract.md:1`; `crates/squad-core/src/router/trace.rs:771`; The schema and terminal reason are present, but fresh-context fanout and exact quorum still need tracing. |  |
| 3846e94842dfb761 | true on trunk | `crates/squad-core/src/router/trace.rs:587`; `crates/squad-core/src/router/trace.rs:629`; `crates/squad-core/tests/trace_export.rs:5` |  |
| 2c0d37aadd125a59 | cannot tell | `crates/squad-core/prompts/trace.extract.md:2`; The 900-word extraction cap is explicit. Dynamic word limits for the other three calls were not established. |  |
| e3a94e0bd7006eed | cannot tell | `crates/squad-core/tests/trace_export.rs:5`; `crates/squad-core/tests/trace_workflows.rs:428`; Full report and export inventories were not established. |  |
| fc3cf9ab843d440c | cannot tell | `crates/squad-core/prompts/rank.compare.md:9`; `crates/squad-core/src/router/rank.rs:599`; Some ballot rules are exact, but token cap, fresh context and quorum details were not all established. |  |
| ae0b15f098f87bf5 | true on trunk | `crates/squad-core/src/router/rank.rs:539`; `crates/squad-core/src/router/rank.rs:621`; `crates/squad-core/tests/rank_export.rs:54` |  |
| 2200535e11c3dc8d | true on trunk | `crates/squad-core/src/orchestrator/rank.rs:5` |  |
| 7ff27ed4d1b237e2 | cannot tell | `crates/squad-core/prompts/rank.compare.md:9`; The 800-word comparison cap is exact, but the explanation limit was not established. |  |
| 6106033d0ffb49cd | cannot tell | `crates/squad-core/tests/rank_export.rs:54`; `crates/squad-core/tests/rank_export.rs:91`; Full report and export inventories were not established. |  |
| f46446ae336dd9ba | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:80` |  |
| 46b445b265f27459 | true on trunk | `crates/squad-core/src/orchestrator/rank.rs:5`; `crates/squad-protocol/src/parser/errors.rs:157` |  |
| 09d2e148dc8b0d28 | cannot tell | `crates/squad-core/tests/readback_workflows.rs:945`; `crates/squad-core/tests/forge_workflows.rs:863`; Stop fencing is covered, but preflight and targeted stop semantics were not established. |  |
| fcc9e193839fbfd8 | true on trunk | `crates/squad-core/tests/new_mode_counts.rs:8`; `crates/squad-core/tests/new_mode_counts.rs:138` |  |
| 1a29a814b555283c | cannot tell | `docs/reports/perf-gates-2026-11-25/summary.json:59`; Matching five-minute macOS and Linux measurements for both renderer configurations were not established. |  |
| 5dda18467bbc8d72 | cannot tell | `crates/squad-tui/tests/banners.rs:154`; `crates/squad-tui/tests/m4b_export_audit.rs:20`; The exact licensed font provenance and export fence coverage need verification. |  |
| 0635def8978e95e2 | cannot tell | `crates/squad-tui/benches/twelve_streams.rs:58`; The benchmark is present, but a matching recorded five-minute run and all four thresholds were not established. |  |
| 994f370da4748ac4 | cannot tell | `crates/squad-tui/src/help/bindings.rs:391`; `crates/squad-tui/tests/m4b_recovery_audit.rs:12`; Pending-variable behavior was not verified. |  |
| c5857ceb91f30f9d | cannot tell | `crates/squad-tui/src/typeahead.rs:9`; Shared UTF-8 spans and the complete assignment-display contract were not traced. |  |
| 0afb1b30f5ba9d34 | cannot tell | `crates/squad-tui/src/typeahead.rs:26`; `crates/squad-tui/src/typeahead.rs:43`; Exact CENSUS_PASSES completion forms were not established. |  |
| 6bdbd2dce28eff17 | cannot tell | `crates/squad-tui/src/event_loop.rs:337`; The exact 50 ms batching contract and attempt replacement need independent source evidence. |  |
| 994cf549f593d758 | cannot tell | `crates/squad-tui/src/fx/caps.rs:13`; The exact palette and theme requirements were not all traced. |  |
| c76a6995144f886b | cannot tell | `crates/squad-tui/tests/fx_meter.rs:68`; The full test matrix in the specified file was not established. |  |
| 97cf7c4e648b8619 | true on trunk | `crates/squad-tui/tests/m4b_export_audit.rs:20` |  |
| 79d99d55f87902d5 | cannot tell | `crates/squad-tui/src/fx/banner.rs:70`; The shared banner integration is present, but font ownership and all specified paths need confirmation. |  |
| b4a702690d601443 | true on trunk | `crates/squad-tui/tests/banners.rs:77`; `crates/squad-tui/tests/banners.rs:121`; `crates/squad-tui/tests/banners.rs:138` |  |
| 4bb5e4cee84a8156 | true on trunk | `crates/squad-tui/tests/m4b_export_audit.rs:20` |  |
| d097fd37cfe80aa0 | true on trunk | `crates/squad-protocol/src/parser/types.rs:80`; `crates/squad-tui/tests/m4b_export_audit.rs:20` |  |
| 8f2e51502cc4e4cd | cannot tell | `crates/squad-tui/tests/m4b_export_audit.rs:20`; Grill-specific plan versions and complete appendix were not independently verified. |  |
| 6d087fdf5aadec8e | cannot tell | `crates/squad-tui/src/app.rs:1669`; Post-pick estimates and treatment of already billed calls were not established. |  |
| d61c82b5e314e9cf | cannot tell | `crates/squad-tui/tests/fx_census.rs:59`; Between-pass actions, patched plan and singleton hint need direct source evidence. |  |
| ccb999f9cc5d4d93 | true on trunk | `crates/squad-tui/tests/banners.rs:77`; `crates/squad-tui/tests/banners.rs:90`; `crates/squad-tui/tests/banners.rs:154` |  |
| 3a0b8d160c6508a5 | true on trunk | `crates/squad-tui/tests/m4b_export_audit.rs:20` |  |
| d7fa06b128889342 | cannot tell | `crates/squad-tui/tests/fx_pick.rs:115`; `crates/squad-tui/tests/fx_pick.rs:162`; Pick restoration is covered, but the complete interaction matrix was not verified. |  |
| 70a0c601146f7dcb | cannot tell | `docs/reports/perf-gates-2026-11-25/summary.json:59`; A matching five-minute macOS arm64 full-effects record was not located. |  |
| af84cc69c82fdbf1 | cannot tell | `crates/squad-tui/tests/fx_census.rs:59`; The exact range copy, caveat and all listed terminal states need source assertions. |  |
| 269b33693642fbf5 | true on trunk | `crates/squad-tui/tests/banners.rs:77`; `crates/squad-tui/tests/banners.rs:90`; `crates/squad-tui/tests/banners.rs:138` |  |
| 5a47a51b4c19f415 | cannot tell | `crates/squad-tui/tests/m4b_recovery_audit.rs:12`; Daily-limit refusal and all incomplete-report assertions were not independently verified. |  |
| f05a677d603ddfcc | true on trunk | `crates/squad-tui/src/fx/level.rs:5`; `crates/squad-tui/src/fx/level.rs:32`; `crates/squad-tui/src/fx/level.rs:50` |  |
| 6eb306f2eda4d222 | cannot tell | `crates/squad-tui/src/fx/caps.rs:62`; `crates/squad-tui/src/fx/caps.rs:227`; `crates/squad-tui/tests/fx_invariants.rs:268`; Exact environment precedence and downgrade coverage still need verification. |  |
| a45c5e362e77318f | cannot tell | `crates/squad-tui/src/fx/caps.rs:13`; The named palette layout, exact generated slots and full snapshot coverage were not established. |  |
| b00eb4b855b7d86c | cannot tell | `crates/squad-tui/tests/fx_verdict.rs:266`; The exact shell-environment matrix and canonical ANSI roster mapping need verification. |  |
| 1e303031be7305b8 | true on trunk | `crates/squad-tui/src/fx/clock.rs:7`; `crates/squad-tui/src/fx/clock.rs:11`; `crates/squad-tui/src/fx/clock.rs:29` |  |
| e5216380c11b1ae8 | cannot tell | `crates/squad-tui/src/fx/cue.rs:5`; `crates/squad-tui/src/fx/cue.rs:42`; `crates/squad-tui/tests/fx_invariants.rs:27`; Live/replay behavior is covered, but the protocol shape and emission path were not fully verified. |  |
| ad4679840d91dc3c | true on trunk | `crates/squad-tui/src/fx/manager.rs:16`; `crates/squad-tui/src/fx/manager.rs:324`; `crates/squad-tui/tests/fx_invariants.rs:61`; `crates/squad-tui/tests/fx_invariants.rs:116` |  |
| 27edc51815b7f70f | cannot tell | `crates/squad-tui/Cargo.toml:23`; `crates/squad-tui/src/fx/pass.rs:168`; Exact dependency and adapter confirmed. Core font ownership was not independently verified. |  |
| f55109e3f546e6d5 | cannot tell | `crates/squad-tui/src/fx/cue.rs:42`; `crates/squad-tui/tests/fx_invariants.rs:27`; The complete persistent-marker reduction path was not established. |  |
| 11e0788563727fee | cannot tell | `crates/squad-tui/src/fx/governor.rs:6`; `crates/squad-tui/src/fx/governor.rs:54`; Exact three-second hysteresis and table-driven coverage were not established. |  |
| 005c1dfb2c5d3758 | cannot tell | `crates/squad-tui/src/event_loop.rs:337`; The integration exists, but both test contracts were not verified. |  |
| 4c123e34bf391e0f | cannot tell | `crates/squad-tui/benches/fx_frame.rs:19`; A recorded measurement under 6 ms for the exact workload and viewport was not established. |  |
| 71f74fb2581790ec | true on trunk | `crates/squad-tui/tests/fx_support/mod.rs:52`; `crates/squad-tui/tests/fx_support/mod.rs:67` |  |
| 494d591370051a82 | true on trunk | `crates/squad-tui/tests/fx_invariants.rs:27`; `crates/squad-tui/tests/fx_invariants.rs:107`; `crates/squad-tui/tests/fx_invariants.rs:116` |  |
| 25fd26573cb7c204 | cannot tell | `crates/squad-tui/src/fx/chrome.rs:12`; All triggers and snapshot coverage were not established. |  |
| 04233dfe4091a585 | cannot tell | `crates/squad-tui/src/fx/status.rs:6`; Exact data source for throughput and the other status treatments were not all verified. |  |
| daa2c3bc24ec6e79 | true on trunk | `crates/squad-tui/tests/fx_meter.rs:31`; `crates/squad-tui/tests/fx_meter.rs:43`; `crates/squad-tui/tests/fx_meter.rs:196` |  |
| b55bcabd4919863b | cannot tell | `crates/squad-tui/src/fx/bubble.rs:18`; The four named effects and four snapshots each were not verified. |  |
| f90408c5aca122c2 | cannot tell | `crates/squad-tui/src/fx/dispatch.rs:14`; All three treatments and the narrow fallback were not verified. |  |
| 9c755011536fc705 | cannot tell | `crates/squad-tui/src/fx/command.rs:14`; Exact stop and clear transitions and protected glyph coverage need verification. |  |
| edebd80c67d24d02 | cannot tell | `crates/squad-tui/src/fx/particles.rs:11`; `crates/squad-tui/src/fx/particles.rs:54`; The pool size is exact, but the gravity and seed tests were not verified. |  |
| 955196d1392dc7c4 | cannot tell | `crates/squad-tui/src/fx/debate.rs:16`; All four experiences and their snapshots were not verified. |  |
| a4052ef2335c2f4d | cannot tell | No trunk filter.rs appeared in the effects inventory. A replacement implementation or exact source for all three filters was not established. |  |
| a5453de3ce7d5467 | cannot tell | `crates/squad-tui/src/fx/banner.rs:40`; `crates/squad-tui/tests/fx_banner.rs:145`; The complete transition sequence and core cache ownership were not established. |  |
| 660ac3e94328a7c9 | cannot tell | `crates/squad-tui/tests/fx_banner.rs:61`; Exact timestamps and full tier matrix were not established. |  |
| b71ed98ed5d82560 | cannot tell | `crates/squad-tui/tests/fx_banner.rs:236`; Early-token behavior needs an exact assertion. |  |
| 7fe61114838e1fde | true on trunk | `crates/squad-tui/src/fx/verdict.rs:19`; `crates/squad-tui/tests/fx_verdict.rs:61`; `crates/squad-tui/tests/fx_verdict.rs:126` |  |
| 4e69f2c55fc71fd8 | cannot tell | `crates/squad-tui/tests/fx_verdict.rs:61`; `crates/squad-tui/tests/fx_verdict.rs:113`; Both lite and narrow snapshot coverage were not verified. |  |
| 4b87bbb7683e2b2c | cannot tell | `crates/squad-tui/tests/fx_invariants.rs:640`; The reel is tested, but the exact three-round scripted sequence was not verified. |  |
| 6e47290ee1769e5f | true on trunk | `crates/squad-tui/tests/fx_meter.rs:68`; `crates/squad-tui/tests/fx_meter.rs:116`; `crates/squad-tui/tests/fx_meter.rs:228` |  |
| 0c3dfbe4be8e8fe6 | cannot tell | `crates/squad-tui/tests/fx_meter.rs:143`; `crates/squad-tui/tests/fx_meter.rs:196`; Full rollover, raised-max and variant coverage were not established. |  |
| 970085bbb010f8b1 | true on trunk | `crates/squad-tui/tests/fx_tournament.rs:78`; `crates/squad-tui/tests/fx_tournament.rs:125`; `crates/squad-tui/tests/fx_tournament.rs:135` |  |
| 82574761356623b3 | true on trunk | `crates/squad-tui/tests/fx_tournament.rs:153` |  |
| 096c106e359d6a94 | true on trunk | `crates/squad-tui/tests/fx_tournament.rs:60`; `crates/squad-tui/tests/fx_tournament.rs:98`; `crates/squad-tui/tests/fx_tournament.rs:125`; `crates/squad-tui/tests/fx_tournament.rs:153`; `crates/squad-tui/tests/fx_tournament.rs:187` |  |
| 2ee3d87a5519faa6 | cannot tell | `crates/squad-tui/src/fx/grill.rs:8`; `crates/squad-tui/tests/fx_grill.rs:130`; Full glyph preservation alongside all three treatments was not established. |  |
| 7e1c6a189bf46b9e | cannot tell | `crates/squad-tui/tests/fx_grill.rs:85`; `crates/squad-tui/tests/fx_grill.rs:130`; The complete six-scenario matrix was not verified. |  |
| 272bd7ac0bb90021 | true on trunk | `crates/squad-tui/tests/fx_pick.rs:50`; `crates/squad-tui/tests/fx_pick.rs:115` |  |
| 7d72e0e4faa2a2c8 | true on trunk | `crates/squad-tui/tests/fx_pick.rs:115`; `crates/squad-tui/tests/fx_pick.rs:162`; `crates/squad-tui/tests/fx_pick.rs:198` |  |
| 167ce7dacf70eb04 | cannot tell | `crates/squad-tui/tests/fx_pick.rs:50`; `crates/squad-tui/tests/fx_pick.rs:115`; `crates/squad-tui/tests/fx_pick.rs:162`; Ordinary-chat delivery during pending pick was not verified in these assertions. |  |
| 77fc6c98b3693160 | true on trunk | `crates/squad-tui/tests/m4b_fx_input_audit.rs:91`; `crates/squad-tui/tests/m4b_fx_input_audit.rs:113` |  |
| 6bc5006f7e66a265 | true on trunk | `crates/squad-tui/tests/fx_invariants.rs:456`; `crates/squad-tui/tests/fx_invariants.rs:514` |  |
| 36fe87ca12e7cea2 | cannot tell | `crates/squad-tui/benches/fx_frame.rs:19`; `docs/reports/perf-gates-2026-11-25/summary.json:59`; The required macOS arm64 real-widget rerun was not established. |  |
| cbef253123c7763f | cannot tell | `crates/squad-tui/src/fx/cue.rs:42`; `crates/squad-tui/tests/fx_invariants.rs:514`; Each cue’s committed-event filter still needs tracing. |  |
| d93337177d4d72a4 | cannot tell | `crates/squad-tui/tests/fx_invariants.rs:552`; `crates/squad-tui/tests/fx_invariants.rs:616`; Exact stop/failure settlement coverage was not fully verified. |  |
| d9d6604968320993 | cannot tell | `crates/squad-tui/tests/fx_banner.rs:103`; `crates/squad-tui/tests/fx_banner.rs:379`; Exact gold styling and configured banner behavior were not fully traced. |  |
| 5c3bc156dcc2360b | true on trunk | `crates/squad-tui/tests/fx_banner.rs:103`; `crates/squad-tui/tests/fx_banner.rs:307`; `crates/squad-tui/tests/fx_banner.rs:379` |  |
| 41de542476b0ea4d | cannot tell | `crates/squad-tui/tests/fx_census.rs:82`; The endpoints are covered, but all listed report elements were not independently traced. |  |
| acb9804566cb6e43 | cannot tell | `crates/squad-tui/tests/fx_census.rs:59`; `crates/squad-tui/tests/fx_census.rs:82`; Exact quiet-message assertion needs verification. |  |
| 012315b2affc4a65 | cannot tell | `crates/squad-tui/tests/fx_census.rs:101`; `crates/squad-tui/tests/fx_invariants.rs:456`; Full failure and lifecycle combination coverage was not established. |  |
| bad78c5b9f0fc2d0 | cannot tell | `crates/squad-tui/tests/fx_crosscheck.rs:94`; `crates/squad-tui/tests/fx_crosscheck.rs:120`; The full status inventory was not established. |  |
| 9214b6714ff77c95 | true on trunk | `crates/squad-tui/tests/fx_crosscheck.rs:79`; `crates/squad-tui/tests/fx_crosscheck.rs:94`; `crates/squad-tui/tests/fx_crosscheck.rs:120` |  |
| 89f844ec07b43a3c | cannot tell | `crates/squad-tui/tests/fx_crosscheck.rs:94`; `crates/squad-tui/tests/fx_crosscheck.rs:120`; Whole-matrix parity including every terminal transition was not verified. |  |
| 1c8f0ea040c77ab5 | true on trunk | `crates/squad-tui/tests/fx_survey.rs:65`; `crates/squad-tui/tests/fx_survey.rs:87` |  |
| 76c4bfc39fc50aa8 | cannot tell | `crates/squad-tui/tests/fx_survey.rs:65`; `crates/squad-tui/tests/fx_survey.rs:142`; Exact reason/confidence and record-effect assertions were not established. |  |
| 7c15332656dcfde1 | cannot tell | `crates/squad-tui/tests/fx_survey.rs:111`; `crates/squad-tui/tests/fx_invariants.rs:514`; The entire lifecycle matrix was not verified. |  |
| 92a43f0469513782 | cannot tell | `crates/squad-tui/tests/fx_probe.rs:76`; `crates/squad-tui/tests/fx_probe.rs:88`; Exact 900 ms timing was not verified. |  |
| 6715a298ae7271d8 | cannot tell | `crates/squad-tui/tests/fx_probe.rs:76`; Role/sit-out text and absence of a winner were not established. |  |
| c64f2795636c9a9d | cannot tell | `crates/squad-tui/tests/fx_probe.rs:88`; `crates/squad-tui/tests/fx_probe.rs:114`; The complete stop/replay/collapse/resize matrix was not verified. |  |
| 1489deea270dbaa5 | true on trunk | `crates/squad-tui/tests/fx_invariants.rs:456`; `crates/squad-tui/tests/fx_invariants.rs:514` |  |
| e057941f426f27fe | true on trunk | `crates/squad-tui/tests/m4b_fx_input_audit.rs:91`; `crates/squad-tui/tests/m4b_fx_input_audit.rs:113`; `crates/squad-tui/tests/m4b_fx_integration_audit.rs:53` |  |
| 5eb480e4d23b5365 | cannot tell | `crates/squad-tui/benches/fx_frame.rs:19`; `crates/squad-tui/src/fx/cue.rs:5`; `crates/squad-tui/src/fx/manager.rs:16`; Both caps are exact. Required measured cross-platform timing and workload fidelity were not established. |  |
| eca1e79658188d98 | true on trunk | `crates/squad-cli/src/args.rs:238` |  |
| 03193f8bb2615e28 | true on trunk | `crates/squad-cli/src/args.rs:238` |  |
| 11c149362c8794d2 | cannot tell | `crates/squad-protocol/src/constants.rs:4`; This is the single-room constant, but persistent session behavior, clear and key namespaces need separate verification. |  |
| eded839db2be1fdf | false | `crates/squad-protocol/src/constants.rs:16`; `crates/squad-protocol/src/constants.rs:19`; `crates/squad-protocol/src/constants.rs:22`; `crates/squad-protocol/src/parser/parser_tests.rs:219` | “ROUNDS defaults to 10 and accepts 1–20. Inline $ROUNDS=n changes the room variable.” |
| d731f9ffcb611364 | cannot tell | `crates/squad-tui/src/app.rs:1669`; The complete stop and subsequent judge workflow was not established. |  |
| 0684df0b4b7572ce | cannot tell | `crates/squad-protocol/src/constants.rs:43`; The fixed rubric, scoring bounds and tiebreaker path need judge prompt and validation evidence. |  |
| 3c6ae67fad86f3a5 | cannot tell | `crates/squad-protocol/src/constants.rs:34`; `crates/squad-protocol/src/constants.rs:37`; `crates/squad-protocol/src/constants.rs:40`; Defaults exist, but room-level adjustability of both caps was not established. |  |
| 33dd11f235d8df6a | cannot tell | `crates/squad-protocol/src/constants.rs:162`; `crates/squad-protocol/src/constants.rs:165`; Both defaults are exact. The full session/day and confirmation predicate were not traced. |  |
| 9d2a6f3b08006a4d | cannot tell | `crates/squad-protocol/src/constants.rs:73`; `crates/squad-protocol/src/constants.rs:76`; Reasoning budget constants are present, but defaults and visibility for every model path were not verified. |  |
| 4b7867d061944941 | cannot tell | `crates/squad-protocol/src/parser/errors.rs:202`; The quote requirement is explicit, but complete context isolation and selector behavior were not established. |  |
| bd61e0e50e6024ea | cannot tell | `crates/squad-protocol/src/parser/types.rs:674`; Reveal is reserved. Quote routing, nick inclusion and bypass exclusivity were not fully established. |  |
| 4d1fd07c551fd204 | false | `crates/squad-protocol/src/parser/errors.rs:224` | “$debate needs at least two candidates. Use /models to add members; a judged debate also needs a separate judge.” |
| 06819b0ebddc21b7 | false | `crates/squad-cli/src/args.rs:238`; `crates/squad-cli/src/args.rs:278` | “The release ships a terminal CLI with an MCP server subcommand.” |
| ff49c7f1b2f96508 | false | `crates/squad-store/src/lib.rs:10`; `crates/squad-cli/src/args.rs:273` | “The release uses SQLite for local storage and provides squad setup.” |
| 5313959b2d417772 | false | `crates/squad-tui/Cargo.toml:23`; `crates/squad-cli/src/args.rs:238` | “M4’s implemented interface is the Rust terminal UI.” |
| cff70b526502e8d2 | cannot tell | `crates/squad-protocol/src/parser/errors.rs:224`; The exact round-zero behavior and prior-solution cases were not established. |  |
| 751027f34a3b3fde | cannot tell | The default, composition and judge exclusion for persona need prompt-builder evidence. |  |
| caf17fa3e89ba259 | cannot tell | `crates/squad-protocol/src/constants.rs:10`; The roster cap is exact, but default count and duplicate model identity handling were not verified. |  |
| 850004ff8c2cf92e | false | `crates/squad-store/src/lib.rs:10` | “Squad uses SQLite for its local store.” |
| abe480cf2890cdf7 | cannot tell | The exact user.name setting, default prose and display name were not established. |  |
| 7c96e3ccc32b4a9a | false | `crates/squad-cli/src/args.rs:238`; `crates/squad-cli/src/args.rs:278` | “The shipped interactive interface is terminal-based.” |
| b2fa597144785920 | cannot tell | setup.sh:1; The script exists, but the complete fresh-host dependency and launch promise was not established. |  |
| 150834d893816ca1 | true on trunk | `crates/squad-protocol/src/constants.rs:16`; `crates/squad-protocol/src/constants.rs:19`; `crates/squad-protocol/src/constants.rs:22` |  |
| c63b40fd8e31fe39 | false | `crates/squad-cli/src/args.rs:52`; `crates/squad-cli/src/args.rs:304` | “The CLI supports an environment file, and squad models lists the configured roster.” |
| e07cb0ab8d142b20 | true on trunk | `crates/squad-tui/src/fx/level.rs:16`; `crates/squad-tui/src/fx/level.rs:32`; `crates/squad-tui/tests/fx_banner.rs:61`; `crates/squad-tui/tests/fx_verdict.rs:61` |  |
| 699c49de191b4b43 | cannot tell | `crates/squad-protocol/src/constants.rs:162`; `crates/squad-tui/tests/fx_meter.rs:228`; Exact daily scope and admission cutoff across paid paths were not fully established. |  |
| 496f1f1717987191 | cannot tell | `crates/squad-protocol/src/parser/errors.rs:216`; `crates/squad-tui/tests/fx_tournament.rs:78`; Minimum entrants and ranking UI are evidenced. Fixed judge identity, payload isolation and every round rule were not verified. |  |
| 5ecbebb7d7bc2e19 | cannot tell | `crates/squad-protocol/src/constants.rs:25`; `crates/squad-tui/tests/fx_grill.rs:130`; The default is exact, but the full floor, rebuild and question-cap contract needs verification. |  |
| f263144963a0ccc0 | cannot tell | `crates/squad-tui/tests/fx_pick.rs:50`; `crates/squad-tui/tests/fx_pick.rs:115`; Exact direct-form and cancellation semantics were not fully traced. |  |
| 99e114a58ef2fe6c | cannot tell | `crates/squad-tui/src/typeahead.rs:26`; `crates/squad-tui/src/typeahead.rs:43`; Both modes exist, but source provenance of the brainstorm is not established by their declarations. |  |
| 095df7fef3ea82fe | cannot tell | `crates/squad-protocol/src/census.rs:538`; `crates/squad-tui/src/typeahead.rs:44`; Full cross-lens coverage and census participation semantics were not established. |  |
| 4465b4c2a45cae8b | cannot tell | `crates/squad-protocol/src/census.rs:17`; `crates/squad-protocol/src/census.rs:535`; The interval and empty wording are evidenced. Exact quiet gating, storage and display precision still need verification. |  |
| f4e708cb704a809d | false | `crates/squad-protocol/src/contest.rs:8`; `crates/squad-protocol/src/parser/types.rs:659` | “Release trunk defines 19 contest kinds, including these nine modes.” |
| e3bf9b75f49eddb5 | cannot tell | `crates/squad-protocol/src/contest.rs:22`; `crates/squad-protocol/src/contest.rs:250`; `crates/squad-protocol/src/forge.rs:7`; Historical ordering and the entire artifact validation/gating contract were not established. |  |
| 773cb9ed6da93e4b | cannot tell | `crates/squad-protocol/src/parser/parser.rs:68`; `crates/squad-protocol/src/parser/parser.rs:758`; `crates/squad-core/tests/readback_workflows.rs:308`; Full expiry, room claim and silent-default behavior were not established. |  |
| c83d04de8bdaa3da | cannot tell | `crates/squad-protocol/src/parser/PARSER.md:7`; `crates/squad-protocol/src/parser/errors.rs:170`; The round defaults and bounds are exact. Optional seeding and the full Forecast revision contract were not verified. |  |
| a663e05cdfe4c418 | cannot tell | `crates/squad-core/src/orchestrator/forge.rs:33`; `crates/squad-core/tests/forge_workflows.rs:298`; `crates/squad-core/tests/forge_workflows.rs:425`; The detailed scoring, length and judge blinding predicates were not fully established. |  |
| e433fac1fb235fc0 | cannot tell | `crates/squad-core/tests/forecast_workflows.rs:226`; `crates/squad-core/tests/forecast_workflows.rs:575`; Full exact pooling and split formulas still need verification. |  |
| 13a06526fc719984 | cannot tell | `crates/squad-core/prompts/decide.freeze.md:1`; `crates/squad-core/prompts/decide.score.md:1`; `crates/squad-core/tests/new_mode_counts.rs:31`; Exact tally formulas and margin threshold were not verified. |  |
| e4a24fc00079db25 | cannot tell | `crates/squad-core/prompts/negotiate.brief.md:1`; `crates/squad-core/src/orchestrator/negotiate.rs:27`; `crates/squad-core/tests/negotiate_workflows.rs:550`; Every formula, private delivery path and outcome rule was not independently established. |  |
| 65a31fac9a4e9561 | cannot tell | `crates/squad-core/prompts/blow_it_up.challenge.md:5`; `crates/squad-core/tests/new_mode_counts.rs:52`; Full vector validation and counting rules were not independently traced. |  |
| 3e1576422dfbc238 | cannot tell | `crates/squad-core/src/orchestrator/readback.rs:21`; `crates/squad-core/tests/readback_workflows.rs:837`; Exact cap, anchoring and each terminal condition need verification. |  |
| 422150cb3e11b1ab | cannot tell | `crates/squad-core/src/orchestrator/debugging.rs:22`; `crates/squad-core/src/orchestrator/debugging.rs:33`; `crates/squad-core/tests/debugging_workflows.rs:415`; The full selection and status contract was not verified. |  |
| 9b23684b6f342944 | cannot tell | `crates/squad-core/src/orchestrator/trace.rs:22`; `crates/squad-core/tests/trace_workflows.rs:510`; Exact matcher normalization and verifier eligibility rules were not all established. |  |
| 743a043163be3a53 | cannot tell | `crates/squad-core/src/orchestrator/rank.rs:23`; `crates/squad-core/src/orchestrator/rank.rs:41`; `crates/squad-core/src/orchestrator/rank.rs:100`; The detailed MM constants and cycles/explainer contract were not all verified. |  |
| 1f28a5ef781322d6 | cannot tell | `crates/squad-protocol/src/parser/types.rs:661`; The two verbs are exact, but personal approval and brainstorm provenance require recorded owner evidence. |  |
| 3f35dff05998f1fd | cannot tell | `crates/squad-protocol/src/contest.rs:9`; `crates/squad-store/migrations/0019_tune.sql:36`; `crates/squad-store/migrations/0020_bass_ackwards_prd.sql:36`; Historical branch integration order was not established. |  |
| e1a5f371c9286a86 | cannot tell | `crates/squad-protocol/src/parser/PARSER.md:8`; Defaults are documented. Exact bounds, seed names and freeze behavior were not fully traced. |  |
| fe9d253db91a7117 | cannot tell | `crates/squad-core/src/orchestrator/tune.rs:64`; The full blinded assignment and evaluation protocol was not established. |  |
| d0751518e7b6a85f | cannot tell | `crates/squad-protocol/src/parser/errors.rs:117`; Executor eligibility is explicit, but exact selector grammar and the default bare judge execution were not verified. |  |
| bfca784834f8b66a | cannot tell | `crates/squad-core/tests/new_mode_counts.rs:87`; The six-member preflight is exact, but all general caps, formulas and executor-call counts were not established. |  |
| b553ce4f79d6e3c6 | cannot tell | `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:18`; `crates/squad-core/tests/new_mode_counts.rs:115`; The six-member call count is exact, but the full stage and validation inventory was not established. |  |
| 6b5268e8776c11a3 | cannot tell | `crates/squad-core/src/runtime/bass_ackwards_prd.rs:215`; Exact filename, atomic write/recovery and each fallback branch were not fully established. |  |
| c6b7e15731f4542d | cannot tell | `crates/squad-core/tests/new_mode_counts.rs:129`; `crates/squad-protocol/src/parser/PARSER.md:8`; Human-review option and six-member counts are evidenced. Complete prompt and stop/resume behavior was not established. |  |
| 59d915c13f0c6424 | cannot tell | `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:164`; Exact patch cap, operation inventory and all stage-specific restrictions were not established. |  |
| f331ca2a651bb17d | true on trunk | `crates/squad-core/src/orchestrator/rank.rs:70`; `crates/squad-protocol/src/parser/errors.rs:135` |  |
| da7d75a0b1a4817a | true on trunk | crates/squad-test-support/src/lib.rs:8; `crates/squad-cli/tests/pty.rs:225`; `crates/squad-cli/tests/offline_fixture.rs:837` |  |
| 8861a120be02f126 | true on trunk | `crates/squad-agents/tests/agents_integration.rs:843`; `docs/ci-wait-audit.md:105` |  |
| ad113708f8c50b1b | true on trunk | `crates/squad-cli/tests/offline_fixture.rs:732` |  |
| e72e72185baff203 | true on trunk | `crates/squad-cli/tests/ux_r4_cli.rs:480`; `crates/squad-cli/tests/ux_r4_cli.rs:492`; `docs/ci-wait-audit.md:107` |  |
| 690f3fcb30024ba4 | true on trunk | `crates/squad-cli/tests/ux_r4_cli.rs:566`; `docs/ci-wait-audit.md:108` |  |
| 5c1f3d7a585fbcd3 | true on trunk | `crates/squad-cli/tests/ux_r4_recovery.rs:115`; `docs/ci-wait-audit.md:109` |  |
| 9be47d31718cb7cb | true on trunk | `crates/squad-tui/tests/ux_r4_terminal.rs:147`; `crates/squad-tui/tests/ux_r4_terminal.rs:747`; `docs/ci-wait-audit.md:110` |  |
| 53f66f607f2eeec9 | true on trunk | `crates/squad-tui/tests/ux_r4_terminal.rs:923`; `docs/ci-wait-audit.md:111` |  |
| 3239199ceb7b9f87 | true on trunk | `crates/squad-tui/src/terminal.rs:886`; `docs/ci-wait-audit.md:112` |  |
| 259f8bd33af83f26 | true on trunk | `crates/squad-cli/tests/free_judge.rs:203`; `docs/ci-wait-audit.md:127` |  |
| cc0041bb2fd30ea4 | true on trunk | `crates/squad-cli/tests/mcp.rs:1124`; `docs/ci-wait-audit.md:128` |  |
| 87dae8bb12a33cd5 | true on trunk | `crates/squad-cli/tests/offline_fixture.rs:824`; `crates/squad-cli/tests/offline_fixture.rs:852`; `docs/ci-wait-audit.md:129` |  |
| b9f04eca4791456a | true on trunk | `crates/squad-cli/tests/onramp.rs:924`; `docs/ci-wait-audit.md:130` |  |
| 7d62a88ffbb5d60a | true on trunk | `docs/ci-wait-audit.md:131`; `crates/squad-cli/tests/pty.rs:225` |  |
| 03e3b803ce934338 | true on trunk | `crates/squad-cli/tests/release.rs:15`; `docs/ci-wait-audit.md:132` |  |
| 34ca71b0a3f865e0 | true on trunk | `crates/squad-tui/tests/event_loop_shell.rs:52`; `docs/ci-wait-audit.md:133` |  |
| b3c423c6ec8b530c | true on trunk | `crates/squad-cli/tests/pty.rs:225`; `docs/ci-wait-audit.md:137` |  |
| d114c5ee114f455d | true on trunk | `crates/squad-cli/tests/pty.rs:1065`; `crates/squad-cli/tests/pty.rs:1069`; `docs/ci-wait-audit.md:139` |  |
| 72cd0a791c443c3d | true on trunk | `crates/squad-cli/tests/pty.rs:1065`; `crates/squad-cli/tests/pty.rs:1069`; `docs/ci-wait-audit.md:139` |  |
| 81f961d172229720 | true on trunk | `crates/squad-cli/tests/offline_fixture.rs:837` |  |
| 1a0e72e2acde425a | true on trunk | `crates/squad-agents/src/catalog/mod.rs:18`; `crates/squad-agents/tests/catalog.rs:168` |  |
| 294a59fe23309bee | true on trunk | `crates/squad-agents/src/catalog/mod.rs:18`; `crates/squad-agents/tests/catalog.rs:168` |  |
| afaad1c73f7f3928 | true on trunk | `docs/ci-wait-audit.md:205`; `crates/squad-cli/Cargo.toml:63`; `crates/squad-tui/Cargo.toml:33`; `crates/squad-cli/tests/offline_fixture.rs:837` |  |
| 171ffad063d9664e | true on trunk | `docs/ci-wait-audit.md:211 (historical validation record)` |  |
| fbfb3d524f440478 | true on trunk | `docs/ci-wait-audit.md:214 (historical validation record)` |  |
| 890c2fa6837ad30f | true on trunk | `docs/ci-wait-audit.md:225 (historical load measurements)` |  |
| a3395c22a0cd7054 | cannot tell | `docs/ci-wait-audit.md:234`; The historical report names the paths, but the raw local files and their retention were not independently established. |  |
| 422983ef9efbc9ae | cannot tell | `docs/ci-wait-audit.md:234`; The historical report names the paths, but the raw local files and their retention were not independently established. |  |
| ba18bc5ac6ecff36 | cannot tell | `docs/ci-wait-audit.md:238`; `docs/ci-wait-audit.md:248`; The historical output is reproduced in the report, but the named raw file was not independently established. |  |
| 49c5b0d6a350f3e4 | cannot tell | `docs/ci-wait-audit.md:251`; `docs/ci-wait-audit.md:256`; The report records the result, but the raw file and assertion comparison were not independently established. |  |
| 116992be9d9ca80a | true on trunk | `docs/ci-wait-audit.md:284 (historical investigation)`; `crates/squad-cli/tests/pty.rs:371` |  |
| 047b15d36cd1b4d6 | true on trunk | `docs/ci-wait-audit.md:284 (historical investigation)`; `crates/squad-cli/tests/pty.rs:371` |  |
| e30ef50ceaf55f60 | true on trunk | `docs/ci-wait-audit.md:284 (historical investigation)`; `crates/squad-cli/tests/pty.rs:371` |  |
| 6ecb09742de7ad54 | true on trunk | `docs/ci-wait-audit.md:295 (historical fix record)`; `crates/squad-cli/tests/pty.rs:225`; `crates/squad-cli/tests/pty.rs:390` |  |
| 95c24391a02df774 | true on trunk | `docs/e2e/tui-slice-b-results.json:237`; `docs/e2e/tui-slice-b-results.json:600`; `crates/squad-tui/src/app.rs:1248 (historical failure receipts and message literal)` |  |
| 215aac79da65137b | true on trunk | `docs/e2e/tui-slice-b-results.json:15`; `docs/e2e/tui-slice-b-results.json:62`; `docs/e2e/tui-slice-b-report.md:15 (historical runs)` |  |
| f33d65892f7af845 | true on trunk | `docs/e2e/tui-slice-b-results.json:1626`; `docs/e2e/tui-slice-b-results.json:1636`; `docs/e2e/tui-slice-b-results.json:1644`; `docs/e2e/tui-slice-b-report.md:19 (historical runs)` |  |
| 3ad618f5bedf34c7 | true on trunk | `docs/e2e/tui-slice-b-results.json:14`; `docs/e2e/tui-slice-b-results.json:18`; `docs/e2e/tui-slice-b-results.json:61`; `docs/e2e/tui-slice-b-report.md:21 (historical record)` |  |
| b6707aecb37d3a92 | true on trunk | `docs/e2e/tui-slice-b-results.json:1651`; `docs/e2e/tui-slice-b-report.md:23 (historical gate)` |  |
| b4a699f75740ed40 | true on trunk | `docs/e2e/tui-slice-b-results.json:2020`; `docs/e2e/tui-slice-b-report.md:25 (historical isolated run)` |  |
| 469859600ad5963a | true on trunk | `docs/e2e/tui-slice-b-results.json:2040`; `docs/e2e/tui-slice-b-report.md:26 (historical isolated run)` |  |
| b49978bdd8a355de | true on trunk | `docs/e2e/tui-slice-b-results.json:1651`; `docs/e2e/tui-slice-b-report.md:28 (historical gate)` |  |
| d072a5063eebf9c2 | cannot tell | `docs/e2e/tui-slice-b-report.md:30`; Historical cleanup is reported, but local deletion and service state were not independently verified. |  |
| 66161b52540ea1fc | true on trunk | `docs/e2e/tui-slice-b-report.md:32`; `docs/e2e/tui-slice-b-results.json:13 (historical procedure and binary receipts)` |  |
| fb6cd359d9ff9e5d | cannot tell | `docs/e2e/tui-slice-b-report.md:36`; The change is recorded, but the current F1 routing precedence was not traced. |  |
| 63b00fbf4dbb7609 | cannot tell | `docs/e2e/tui-slice-b-report.md:37`; The change is recorded, but the admitted follow-up routing was not traced. |  |
| 5b47b2a40e412016 | cannot tell | `docs/e2e/tui-slice-b-report.md:38`; The historical fix is recorded, but the exact current string and first-Esc handler were not established. |  |
| b24143a38680243d | cannot tell | `docs/e2e/tui-slice-b-report.md:39`; The historical fix is recorded, but the exact current string and Ctrl+C handler were not established. |  |
| ffb03011ea603068 | true on trunk | `docs/e2e/tui-slice-b-report.md:56`; `docs/e2e/tui-slice-b-results.json:237`; `docs/e2e/tui-slice-b-results.json:600 (historical scope and expected failures)` |  |
| a35667a20005fcff | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:7 (historical Linux procedure); `docs/install-proof/README.md:16 (earlier trunk record)` |  |
| 9fbb532ae693dfc5 | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:24 (historical dry-run result) |  |
| 8519bc7ef33423dc | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:27 (historical published-asset matrix) |  |
| 0d77b7291cd48b5f | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:30 (historical verification procedure) |  |
| 2e95406c7292cf0d | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:44 (historical maintainer checks); `docs/install-proof/README.md:14 (earlier Homebrew attempt)` |  |
| 9665575bca574979 | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:57 (historical platform and fixture counts) |  |
| 92f4e9111b1b0b2f | cannot tell | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:59; The branch observation is recorded, but exact action count and key handling in branch and trunk code were not verified. |  |
| bc7d5109f1f9ec57 | cannot tell | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:60; The branch observation is recorded, but both quote render paths were not independently verified. |  |
| 18cf10aedbd16f9f | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:69 (historical recording provenance and scope) |  |
| a18b146056dfc9ca | branch-only | origin/docs/v1.0.0-final-sync:docs/install-proof/README.md:80 (historical diagram-rendering record) |  |
| 2d58870bd0bff6e7 | cannot tell | `docs/review-kit/v3/sample-index.md:7`; The historical path is recorded, but present artifact availability was not established. |  |
| de0b2df25d9a0e99 | true on trunk | `docs/review-kit/v3/sample-index.md:36 (historical key observation)` |  |
| a4888454dd6940e6 | true on trunk | `docs/review-kit/v3/sample-index.md:40 (historical key observation)` |  |
| 07b44939f49ce839 | true on trunk | `docs/review-kit/v3/sample-index.md:45 (historical key observation)` |  |
| 62f308a0c8a3fe13 | true on trunk | `docs/review-kit/v3/sample-index.md:49 (historical key observation)` |  |
| d5a67e44c97c8e0a | true on trunk | `docs/review-kit/v3/sample-index.md:55 (historical lifecycle report)` |  |
| 7cba1347c33cf131 | true on trunk | `docs/review-kit/v3/sample-index.md:66 (historical window measurements)` |  |
| fb22210506533785 | branch-only | origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/index.md:5; origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/build.json:1; origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/evidence/hero/edit.json:1 (historical capture provenance) |  |
| 534b292165cb634a | branch-only | origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/index.md:31; origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/evidence/price-prompt/measure.json:3 (historical media metrics) |  |
| 4f0366229791a42c | branch-only | origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/index.md:32; origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/evidence/price-prompt-close/measure.json:3 (historical media metrics) |  |
| cfefca2d0d540491 | branch-only | origin/docs/v1.0.0-final-sync:docs/media/v1.0.0/index.md:41 (historical recording boundary and capped quote) |  |
| d364bfc085ef75aa | true on trunk | `docs/investigations/rejected-96e5ace-integration.md:7 (historical candidate table)` |  |
| c981d7cd21db3223 | true on trunk | `docs/investigations/rejected-96e5ace-integration.md:12 (historical candidate and baseline results)` |  |
| 9f9c16e5621ce22b | true on trunk | `docs/media/v0.8.0/README-swap.md:14 (historical media inventory)` |  |
| fa7e2088975aa574 | false | `crates/squad-protocol/src/contest.rs:250`; `crates/squad-protocol/src/contest.rs:297`; `crates/squad-store/src/lib.rs:18`; `crates/squad-store/src/leases.rs:135` | “ContestTransition and ContestArtifact live in contest.rs. The store exposes leases, which implements work claims.” |
