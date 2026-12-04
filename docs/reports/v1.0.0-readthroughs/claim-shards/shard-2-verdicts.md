| id | true on trunk / false / branch-only / cannot tell | evidence file:line | corrected wording if false |
| --- | --- | --- | --- |
| fb1b5bfcec1c4375 | cannot tell | crates/squad-protocol/src/parser/context.rs:141–148 defines the shared parser and validator. Both entry points and their acceptance paths need to be traced. |  |
| 35764e6805e37b04 | cannot tell | crates/squad-protocol/src/parser/types.rs:575 declares SubmissionMeta. The full ownership and dependency claim needs a declaration-by-declaration check. |  |
| ec8c0ef090aa0b1c | cannot tell | crates/squad-protocol/src/config.rs:291 and crates/squad-protocol/src/config.rs:350 confirm the round keys. The complete override and constant inventory needs confirmation. |  |
| 7d235569d8184ab5 | false | crates/squad-agents/src/openrouter.rs:184–235 | max_tokens is the model-capped visible allowance plus the reasoning reservation. OpenAI, xAI and Anthropic use effort, Google uses low effort, and other reasoning models use reasoning.max_tokens. Unsupported explicit effort is rejected. |
| d3cf109b501ddcc7 | true on trunk | crates/squad-protocol/src/parser/lexer.rs:84–128 |  |
| 1f52e4ede74d9654 | false | crates/squad-protocol/src/parser/types.rs:659–681 and crates/squad-protocol/src/parser/parser.rs:81–96 | Use one executable $ command per submission. The parser recognizes the 19 verbs listed in the verb registry, subject to mode availability. |
| a013aefb8cbe3944 | true on trunk | crates/squad-protocol/src/parser/lexer.rs:38, crates/squad-protocol/src/parser/parser.rs:405–439 and crates/squad-protocol/src/parser/parser.rs:598–605 |  |
| 6ea076c20759daa0 | true on trunk | crates/squad-protocol/src/parser/parser.rs:188–192, crates/squad-protocol/src/parser/parser.rs:236–244 and crates/squad-protocol/src/parser/parser.rs:390–491 |  |
| d199187870f85aff | false | crates/squad-protocol/src/config.rs:494–514 and crates/squad-core/src/room.rs:473 | SQUAD_MODEL_<NICK> supplies environment roster entries. The room also has its own roster. |
| 70f9258419fe278c | false | crates/squad-protocol/src/parser/types.rs:517–528 and crates/squad-protocol/src/parser/parser.rs:114–127 | The three listed variables expand to their effective values. Five more room variables are in the registry. |
| 46effb68ecacd5fd | true on trunk | crates/squad-protocol/src/config.rs:291, crates/squad-protocol/src/parser/types.rs:438, crates/squad-protocol/src/parser/parser.rs:114–127,772–790, and crates/squad-core/src/room.rs:1008–1035 |  |
| 195387d8987d396a | true on trunk | crates/squad-protocol/src/config.rs:352, crates/squad-protocol/src/parser/types.rs:445, crates/squad-protocol/src/parser/parser.rs:114–127,772–790, and crates/squad-core/src/room.rs:1008–1035 |  |
| f427e62d53742f5e | true on trunk | crates/squad-protocol/src/parser/types.rs:452–456 and crates/squad-cli/tests/foundations_audit.rs:4 and crates/squad-cli/tests/release.rs:1222 |  |
| e6fb0dd56054769b | true on trunk | crates/squad-protocol/src/parser/parser.rs:19–44, crates/squad-protocol/src/parser/parser.rs:114–127, crates/squad-protocol/src/parser/parser.rs:788–790 and crates/squad-protocol/src/parser/types.rs:517–528 |  |
| 6087f0191751eea4 | true on trunk | crates/squad-protocol/src/parser/parser.rs:508–510 and crates/squad-core/src/router/references.rs:4–35,75–90 |  |
| 73b531bef53c9336 | true on trunk | crates/squad-protocol/src/parser/parser.rs:193–199, crates/squad-protocol/src/parser/parser.rs:500–523 and crates/squad-protocol/src/parser/errors.rs:212–213,229–230 |  |
| 81b004105319f6eb | true on trunk | crates/squad-protocol/src/parser/parser.rs:294–339 |  |
| 93a0b3ca0fa39011 | cannot tell | crates/squad-protocol/src/parser/parser.rs:173–185,372–388 confirms exclusion from entrants. The default judging workflow needs confirmation. |  |
| e68a3b38e43b7de4 | cannot tell | crates/squad-protocol/src/parser/parser.rs:173–185,390–491 confirms the selector handling. The scripts' judge stages need confirmation. |  |
| e4d3cb30096a63d1 | true on trunk | crates/squad-protocol/src/parser/parser.rs:212–233 and crates/squad-protocol/src/parser/errors.rs:222 |  |
| 53351ae249745412 | true on trunk | crates/squad-protocol/src/parser/parser.rs:170–199,294–342 |  |
| e1382dfc87019a9b | true on trunk | crates/squad-protocol/src/parser/lexer.rs:38–44 and crates/squad-protocol/src/parser/parser.rs:173–175,294–340 |  |
| bbb8f42de7ac1bf5 | true on trunk | crates/squad-protocol/src/parser/parser.rs:330–341,590–605 |  |
| 3b1b2f48cfe34a64 | cannot tell | crates/squad-protocol/src/parser/parser.rs:330–342 and crates/squad-protocol/src/parser/types.rs:438–442 support direct mode and its default. The row introduces an example that is outside the quoted line. |  |
| b4eaff96268b6be9 | cannot tell | crates/squad-protocol/src/parser/parser.rs:330–340 confirms how judging is requested. The terminal status and later judging path need confirmation. |  |
| 8190a75a9cb0df18 | true on trunk | crates/squad-protocol/src/parser/parser.rs:187,372–388,590–704 |  |
| 2874862166320099 | true on trunk | crates/squad-protocol/src/parser/parser.rs:212–233,343–369,590–704 |  |
| b6e6123a4596796c | true on trunk | crates/squad-protocol/src/parser/parser.rs:187,466–478,590–704 |  |
| 9f7ae287bfb8eb7c | true on trunk | crates/squad-protocol/src/parser/parser.rs:187,480–491,590–704 |  |
| 69a0d2146512045e | true on trunk | crates/squad-protocol/src/parser/parser.rs:170–192,330–341 |  |
| 9abc35dcccfb0aa2 | true on trunk | crates/squad-protocol/src/parser/parser.rs:188–190,294–328 |  |
| e18980fbb0ca3ab6 | true on trunk | crates/squad-protocol/src/parser/parser.rs:170–192,294–328,529–589 |  |
| e0538762dca6c729 | true on trunk | crates/squad-protocol/src/parser/parser.rs:299–311 and crates/squad-protocol/src/parser/errors.rs:227 |  |
| 8c7cd6c84fcd0c75 | false | crates/squad-protocol/src/parser/parser.rs:299–304 and crates/squad-protocol/src/parser/errors.rs:224 | $debate needs at least two candidates. Use /models to add members; a judged debate also needs a separate judge. |
| d5970463a13c0577 | false | crates/squad-protocol/src/parser/parser.rs:330–333 and crates/squad-protocol/src/parser/errors.rs:207 | $debate requires exactly two distinct debaters. Name exactly two existing members before $debate. Use /models to add a second member only if the room has fewer than two; a judged debate also needs a separate judge. |
| 0249386e0939064a | true on trunk | crates/squad-protocol/src/parser/parser.rs:188–192,343–369 and crates/squad-core/tests/grill_workflows.rs:714 |  |
| dde6e80656b5685f | true on trunk | crates/squad-protocol/src/parser/errors.rs:218 and crates/squad-core/tests/grill_workflows.rs:714 |  |
| fcc0179033bd8d84 | true on trunk | crates/squad-protocol/src/parser/parser.rs:188–192,343–369 |  |
| 350bf648a9dfe436 | true on trunk | crates/squad-protocol/src/parser/parser.rs:188–192,294–328 |  |
| b50b3d49bcac947d | true on trunk | crates/squad-protocol/src/parser/parser.rs:170–192,294–328,529–589 |  |
| 0c05d6f5c38f3783 | true on trunk | crates/squad-protocol/src/parser/parser.rs:299–311 and crates/squad-protocol/src/parser/errors.rs:228 |  |
| 09afe9e113ef51a8 | true on trunk | crates/squad-protocol/src/parser/parser.rs:299–304 and crates/squad-protocol/src/parser/errors.rs:226 |  |
| b3df11e3c45befbb | true on trunk | crates/squad-protocol/src/parser/parser.rs:343–349 and crates/squad-protocol/src/parser/errors.rs:220 |  |
| 5f96374d84a0d3be | cannot tell | crates/squad-protocol/src/parser/parser.rs:372–388 confirms the syntax and AST. The implied judging and absence of a pick need confirmation in the engine. |  |
| fc9d5d6b20cb82a2 | false | crates/squad-protocol/src/parser/parser.rs:372–379 | Tournament needs at least 3 entrants; {count} selected. Add @members or choose them in /models; Esc cancels and keeps your draft. |
| a7ebfff1f7ed5faa | true on trunk | crates/squad-protocol/src/parser/parser.rs:381–382 and crates/squad-protocol/src/parser/errors.rs:217 |  |
| c4d7dc3111ead3b2 | cannot tell | crates/squad-core/src/orchestrator/stop.rs:33 confirms pick_cancelled. Transcript retention and the exact TUI Escape timing need confirmation. |  |
| 66f3f0a3a846f0cf | false | crates/squad-protocol/src/parser/parser.rs:772–790 and crates/squad-protocol/src/parser/types.rs:517–528 | /set NAME value updates any setting in the room-variable registry. /set lists settings and ranges. |
| caff4981ddce9d7e | true on trunk | crates/squad-protocol/src/parser/parser.rs:792–808 |  |
| 777f4b6278138864 | true on trunk | crates/squad-protocol/src/parser/parser.rs:792–808 |  |
| 085f1cecd87f8e06 | true on trunk | crates/squad-protocol/src/parser/parser.rs:813–822 and crates/squad-core/src/router/mod.rs:898–904 |  |
| 704a7ab1d98affd8 | true on trunk | crates/squad-protocol/src/parser/parser.rs:824–833 and crates/squad-core/src/router/mod.rs:929 |  |
| 082b09fdf976a7c3 | false | crates/squad-protocol/src/parser/parser.rs:875–922 | Use /export scope [id] for Markdown. Scope is required and includes room and mode scopes. The room scope takes no ID. |
| b2b7f49fd2c4f84f | true on trunk | crates/squad-protocol/src/parser/parser.rs:835–846 and crates/squad-protocol/src/parser/controls_tests.rs:69–166 |  |
| f427cd35a7f58ffa | true on trunk | crates/squad-protocol/src/parser/parser.rs:848–873 and crates/squad-protocol/src/parser/controls_tests.rs:195–276 |  |
| 143421170a24ddca | true on trunk | crates/squad-protocol/src/parser/parser.rs:929–935 and crates/squad-core/src/router/mod.rs:930 |  |
| 24f7319d97dc71a9 | cannot tell | crates/squad-protocol/src/parser/parser.rs:929–935 and crates/squad-core/src/router/mod.rs:584 establish routing. The exact set of displayed roster fields needs confirmation. |  |
| 27915cef22eae766 | true on trunk | crates/squad-protocol/src/parser/parser.rs:929–949,949–976 |  |
| de35a63c26952e4d | cannot tell | crates/squad-protocol/src/parser/parser.rs:835–846 and crates/squad-protocol/src/parser/controls_tests.rs:69–166 support syntax and quote checks. Hold reacquisition and queue ordering need confirmation. |  |
| 2656dbec0a2f8c84 | cannot tell | crates/squad-protocol/src/parser/parser.rs:848–873 and crates/squad-protocol/src/parser/controls_tests.rs:195–276 support target binding and stale checks. The M1 and M5 implementation chronology needs historical evidence. |  |
| 08884c042eb1cfe3 | false | crates/squad-protocol/src/parser/parser.rs:772–789 and crates/squad-protocol/src/parser/types.rs:438–442 | Wrong /set arity shows “Use /set NAME VALUE; /set lists settings and ranges.” followed by “Try: /set ROUNDS 10”. Zero arguments opens settings. |
| 7bb371891c70a3e8 | true on trunk | crates/squad-protocol/src/parser/parser.rs:813–822 and crates/squad-core/src/router/mod.rs:898–904 |  |
| 25b893336e16bdc5 | true on trunk | crates/squad-core/src/room.rs:965–972 and crates/squad-protocol/src/parser/parser.rs:875–922 |  |
| 333912ba7ac668aa | cannot tell | crates/squad-agents/src/resolver.rs:659–683 confirms config-driven resolution. The lifetime claim for every completion needs confirmation against runtime model switching. |  |
| a0c5d63a97b926d5 | true on trunk | crates/squad-protocol/src/parser/types.rs:674–682 and crates/squad-protocol/src/parser/parser.rs:88–92 |  |
| a7ca856c9ad06693 | true on trunk | crates/squad-protocol/src/parser/parser.rs:47–50 and crates/squad-protocol/src/parser/errors.rs:182,319 |  |
| a10f5766a16e21a4 | true on trunk | crates/squad-protocol/src/parser/parser.rs:51–53 and crates/squad-protocol/src/parser/errors.rs:183,320 |  |
| 1a7c46d0ae1d48e8 | false | crates/squad-protocol/src/parser/errors.rs:324,408–417 | INVALID_COMMAND. “Unknown mode; did you mean ${best}?” then “Try: @all ${best} <prompt>”. |
| f03eceb203dc63da | true on trunk | crates/squad-protocol/src/parser/parser.rs:82–86 and crates/squad-protocol/src/parser/errors.rs:189,326 |  |
| 510bc84e3b4afe48 | false | crates/squad-protocol/src/parser/errors.rs:329,418–428 | INVALID_COMMAND. “Unknown variable; did you mean {best}? Valid: {names}.” then “Try: /set {best} {default}”. |
| db6e11e2ab54df5e | true on trunk | crates/squad-protocol/src/parser/parser.rs:54–62,500–513 and crates/squad-protocol/src/parser/errors.rs:197,334 |  |
| 9be031d482778e43 | true on trunk | crates/squad-protocol/src/parser/parser.rs:514–522 and crates/squad-protocol/src/parser/errors.rs:198,335 |  |
| e3dd49ec7f22d145 | false | crates/squad-protocol/src/parser/parser.rs:330–333 and crates/squad-protocol/src/parser/errors.rs:207,343 | INVALID_COMMAND. “$debate requires exactly two distinct debaters. Name exactly two existing members before $debate. Use /models to add a second member only if the room has fewer than two; a judged debate also needs a separate judge.” |
| 675ca4039c225f65 | true on trunk | crates/squad-protocol/src/parser/errors.rs:210,345 |  |
| a58dd6980048b31f | true on trunk | crates/squad-protocol/src/parser/errors.rs:211,346 |  |
| c822482e0243556c | false | crates/squad-protocol/src/parser/parser.rs:372–379 and crates/squad-protocol/src/parser/errors.rs:351 | TOURNAMENT_ENTRANTS_REQUIRED. “Tournament needs at least 3 entrants; {count} selected. Add @members or choose them in /models; Esc cancels and keeps your draft.” |
| cafc544ebbf5299a | true on trunk | crates/squad-protocol/src/parser/parser.rs:360–361 and crates/squad-protocol/src/parser/errors.rs:219,354 |  |
| 3b426303a17a6dc2 | true on trunk | crates/squad-protocol/src/parser/parser.rs:347–348 and crates/squad-protocol/src/parser/errors.rs:220,355 |  |
| b6b99ba339651a3a | false | crates/squad-protocol/src/parser/parser.rs:299–304 and crates/squad-protocol/src/parser/errors.rs:224,358 | INVALID_COMMAND. “$debate needs at least two candidates. Use /models to add members; a judged debate also needs a separate judge.” |
| f81f2de2d8fe1329 | true on trunk | crates/squad-protocol/src/parser/parser.rs:299–304 and crates/squad-protocol/src/parser/errors.rs:226,359 |  |
| 1f355acf9400d3a7 | true on trunk | crates/squad-protocol/src/parser/parser.rs:398–403 and crates/squad-protocol/src/parser/errors.rs:243,370 |  |
| b2637c508eec5bd5 | true on trunk | crates/squad-protocol/src/parser/parser.rs:398–403 and crates/squad-protocol/src/parser/errors.rs:244,371 |  |
| af3956371b6eab1a | false | crates/squad-protocol/src/parser/parser.rs:480–483 and crates/squad-protocol/src/parser/errors.rs:247,373 | PROBE_PARTICIPANTS_REQUIRED. “$probe needs at least four participating members; the judge is separate. Choose at least four models in /models (TUI), then retry the saved brief. An odd selection leaves the last member out.” |
| 38f95603ff05148b | true on trunk | crates/squad-protocol/src/parser/parser.rs:840–842,946 and crates/squad-protocol/src/parser/errors.rs:191,328 |  |
| a1b8996560a60065 | false | crates/squad-protocol/src/parser/errors.rs:174–175,315 | INVALID_STATE_TRANSITION. “Nothing is waiting; /continue resumes a paused plan or review.” then “Try: @all $census Draft a plan”. |
| 6c90cfd4e7ccb96e | true on trunk | crates/squad-protocol/src/parser/controls_tests.rs:166 and crates/squad-protocol/src/parser/errors.rs:177–178,316 |  |
| 20c0d0d65ba8d1eb | true on trunk | crates/squad-protocol/src/parser/parser.rs:848–867,947 and crates/squad-protocol/src/parser/errors.rs:191,328 |  |
| 26cbcedd69ef40c6 | true on trunk | crates/squad-protocol/src/parser/controls_tests.rs:233 and crates/squad-protocol/src/parser/errors.rs:180,317 |  |
| 68cdd6ba1884e957 | true on trunk | crates/squad-protocol/src/parser/controls_tests.rs:276 and crates/squad-protocol/src/parser/errors.rs:181,318 |  |
| 72c4c0f34ca6f34c | false | crates/squad-protocol/src/parser/parser.rs:860–864 and crates/squad-protocol/src/parser/errors.rs:331,430–435 | Malformed cellId: INVALID_COMMAND, “Invalid cellId; find IDs in /export room.” then “Try: /export room”. A stale cell yields CROSSCHECK_ACCEPTANCE_STALE. |
| e803a57f7e870ef0 | cannot tell | crates/squad-protocol/src/parser/errors.rs:214,239–241 and crates/squad-protocol/src/constants.rs:162 establish templates and the default cap. The occupied-kind list and exact current daily-max output need confirmation. |  |
| 15edd01c7a4f0b9a | true on trunk | crates/squad-protocol/src/parser/types.rs:438–456 and crates/squad-protocol/src/parser/types.rs:575 |  |
| a76814fca1f7477b | true on trunk | crates/squad-protocol/src/parser/parser.rs:529–589 |  |
| bf47c7dd7f63b0c2 | false | crates/squad-protocol/src/config.rs:417–425 and crates/squad-protocol/src/parser/parser.rs:529–589 | @all excludes the named configured members. The remaining default members are claude, fable, openai, gemini, and perplexity. |
| dc102c185ea9374c | true on trunk | crates/squad-protocol/src/parser/parser.rs:529–589 |  |
| df0e1d38a1f44a55 | true on trunk | crates/squad-protocol/src/parser/errors.rs:210 and crates/squad-protocol/src/parser/parser.rs:949–951 |  |
| 53c4c3a90591305c | true on trunk | crates/squad-protocol/src/parser/lexer.rs:84–128 and crates/squad-protocol/src/parser/parser.rs:590–704 |  |
| 2f2f925a5fd32b2a | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–154 |  |
| 15332bcef22f3888 | true on trunk | crates/squad-protocol/src/parser/parser.rs:772–790 and crates/squad-protocol/src/parser/types.rs:438–442 |  |
| 51b5194533aafff2 | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–127,187,590–704 |  |
| cb1604c4e941657b | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–154 |  |
| 1c1ad028d2c656d0 | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “ROUNDS must be an integer from 1 to 20.” followed by “Try: /set ROUNDS 10”. |
| 0603ca4d370ad29d | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “ROUNDS must be an integer from 1 to 20.” followed by “Try: /set ROUNDS 10”. |
| 6b41393969c8b321 | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “ROUNDS must be an integer from 1 to 20.” followed by “Try: /set ROUNDS 10”. |
| 7c785e3345bc2e6f | false | crates/squad-protocol/src/parser/errors.rs:418–428 and crates/squad-protocol/src/parser/types.rs:517–528 | “Unknown variable; did you mean {best}? Valid: {names}.” then “Try: /set {best} {default}”. |
| 63911ef241cbdded | false | crates/squad-protocol/src/parser/parser.rs:330–333 and crates/squad-protocol/src/parser/errors.rs:207 | “$debate requires exactly two distinct debaters. Name exactly two existing members before $debate. Use /models to add a second member only if the room has fewer than two; a judged debate also needs a separate judge.” |
| df7a984cce3fa8bf | true on trunk | crates/squad-protocol/src/parser/parser.rs:929–939 |  |
| f9aa1116332170cc | true on trunk | crates/squad-protocol/src/parser/parser.rs:929–939 |  |
| 189af896c6539c93 | true on trunk | crates/squad-protocol/src/parser/parser.rs:929–939 and crates/squad-core/src/router/mod.rs:930 |  |
| e7a5f448952ca2c6 | true on trunk | crates/squad-protocol/src/parser/parser.rs:792–811 |  |
| d4dd4a6219dcca6f | true on trunk | crates/squad-protocol/src/parser/parser.rs:792–811 and crates/squad-protocol/src/config.rs:422 |  |
| 7b259df71f4fe2de | true on trunk | crates/squad-protocol/src/parser/parser.rs:792–800 and crates/squad-protocol/src/parser/errors.rs:191 |  |
| 7bb49ffc46fdc5b3 | true on trunk | crates/squad-protocol/src/parser/parser.rs:813–822 |  |
| f47c6d82ea570173 | true on trunk | crates/squad-protocol/src/parser/parser.rs:813–822 and crates/squad-core/src/router/mod.rs:898–904 |  |
| 8cff443eb1b935d3 | true on trunk | crates/squad-protocol/src/parser/parser.rs:824–833 |  |
| 0e98f60c786ac093 | true on trunk | crates/squad-protocol/src/parser/parser.rs:824–833 and crates/squad-core/src/router/mod.rs:929 |  |
| fd1ec230762e5599 | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| 87286acd5d5efc61 | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| eb18f8f6c552e4b6 | false | crates/squad-protocol/src/parser/parser.rs:705–710,875–877 | “Invalid export scope or arguments; see /help export.” then “Try: /export room”. |
| 39701da819b2efaf | false | crates/squad-protocol/src/parser/parser.rs:730–737 and crates/squad-protocol/src/parser/errors.rs:399–406 | “Unknown command; did you mean /{best}? See /help.” then “Try: /{best}”. |
| 62ad1c51597c39ac | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–154 and crates/squad-protocol/src/parser/types.rs:445–449 |  |
| 10aa1efa63609ebe | true on trunk | crates/squad-protocol/src/parser/parser.rs:772–790 and crates/squad-protocol/src/parser/types.rs:445–449 |  |
| 7cc15fb00d2c11ee | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “GRILL_ROUNDS must be an integer from 1 to 10.” followed by “Try: /set GRILL_ROUNDS 2”. |
| b656a38b86bc2ac4 | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “GRILL_ROUNDS must be an integer from 1 to 10.” followed by “Try: /set GRILL_ROUNDS 2”. |
| c091beef1212f6bf | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–154 |  |
| 349a76c9e334b9dc | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–139 |  |
| 4bc5c86090b75fe2 | false | crates/squad-protocol/src/config.rs:417–425 and crates/squad-protocol/src/parser/parser.rs:372–388,529–589 | Tournament with all seven default entrants. |
| ecaea1190c185181 | false | crates/squad-protocol/src/config.rs:417–425 and crates/squad-protocol/src/parser/parser.rs:372–388,529–589 | Tournament with six default entrants after excluding muse. |
| 80644fa1b8740aee | false | crates/squad-protocol/src/parser/parser.rs:372–379 | “Tournament needs at least 3 entrants; 2 selected. Add @members or choose them in /models; Esc cancels and keeps your draft.” |
| e14a4c15d6135c97 | true on trunk | crates/squad-protocol/src/parser/parser.rs:381–382 and crates/squad-protocol/src/parser/errors.rs:217 |  |
| dde9652430c7b3f7 | cannot tell | crates/squad-protocol/src/parser/parser.rs:294–328 establishes question-first mode and default judging. The two-member pick after the answers needs engine evidence. |  |
| 3cb321711b0c8020 | false | crates/squad-protocol/src/config.rs:417–425 and crates/squad-protocol/src/parser/parser.rs:294–328,529–589 | Question-first debate with six default candidates after excluding muse. |
| 0c13de85cf9e8b03 | cannot tell | crates/squad-protocol/src/parser/parser.rs:294–328 establishes question-first grill. The later one-member pick needs engine evidence. |  |
| b73552b3f4edfafd | true on trunk | crates/squad-protocol/src/parser/parser.rs:236–244 and crates/squad-protocol/src/parser/errors.rs:210 |  |
| 3cb2db4c8bdff7db | cannot tell | crates/squad-core/src/orchestrator/stop.rs:33 establishes pick_cancelled. Retention of the collected answers needs confirmation. |  |
| d886a719bdbc2826 | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| 820fc8044cff18b4 | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| b55c7f33a1a62c2e | true on trunk | crates/squad-protocol/src/parser/parser.rs:390–403 and crates/squad-protocol/src/parser/errors.rs:243 |  |
| 9cc58f53f6308bf3 | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–154 and crates/squad-protocol/src/parser/types.rs:452–456 |  |
| 6325325a83c1a19d | true on trunk | crates/squad-protocol/src/parser/parser.rs:772–790 and crates/squad-protocol/src/parser/types.rs:452–456 |  |
| 0298b92970b680f4 | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “CENSUS_PASSES must be an integer from 1 to 5.” followed by “Try: /set CENSUS_PASSES 2”. |
| b000422781396779 | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “CENSUS_PASSES must be an integer from 1 to 5.” followed by “Try: /set CENSUS_PASSES 2”. |
| ce52cc2600a0321a | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “CENSUS_PASSES must be an integer from 1 to 5.” followed by “Try: /set CENSUS_PASSES 2”. |
| 9a90020f1429c6e1 | false | crates/squad-protocol/src/parser/parser.rs:19–44 and crates/squad-protocol/src/parser/errors.rs:454–462 | “CENSUS_PASSES must be an integer from 1 to 5.” followed by “Try: /set CENSUS_PASSES 2”. |
| 9c170c04fa731a9a | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–139 |  |
| b8542845d7c616ae | true on trunk | crates/squad-protocol/src/parser/parser.rs:390–403 and crates/squad-protocol/src/parser/errors.rs:244 |  |
| 2f362fcd0fc1ade0 | false | crates/squad-protocol/src/config.rs:417–425 and crates/squad-protocol/src/parser/parser.rs:480–491 | Probe parses seven default members and the extracted brief. |
| 7f9c6ac9fcc5de55 | false | crates/squad-protocol/src/config.rs:417–425, crates/squad-protocol/src/parser/parser.rs:480–491 and crates/squad-core/src/router/probe.rs:161 | Excluding muse selects six default members. No member sits out for an even count. |
| 8768fe75888cab38 | false | crates/squad-protocol/src/parser/parser.rs:176–185,480–483 and crates/squad-protocol/src/parser/errors.rs:247 | “$probe needs at least four participating members; the judge is separate. Choose at least four models in /models (TUI), then retry the saved brief. An odd selection leaves the last member out.” |
| 438ba92bf2f0c6ab | true on trunk | crates/squad-protocol/src/parser/parser.rs:480–491 and crates/squad-protocol/src/parser/errors.rs:270 |  |
| 45558c34412561d5 | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| b281fad1fed2db0e | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| 2d5f75ca02de0b07 | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| 236fba1b8796730a | true on trunk | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 |  |
| 12d8ae65b58dcca2 | false | crates/squad-protocol/src/parser/parser.rs:114–127,187 and crates/squad-protocol/src/parser/types.rs:438–456 | Inline assignments stage before expansion. The last assignment per name wins. An invalid assignment rejects the entire submission. |
| 750a94df74aad729 | cannot tell | crates/squad-protocol/src/parser/parser.rs:88–96 shows disabled-mode refusal. Help, completion and idle-tip filtering still need confirmation. |  |
| f3d3f9901848ea34 | true on trunk | crates/squad-protocol/src/parser/parser.rs:1090–1101,1217–1225,1235–1240 and crates/squad-protocol/src/parser/types.rs:660 |  |
| e0e4f663055fb493 | true on trunk | crates/squad-protocol/src/parser/parser.rs:1090–1101,1217–1225,1241–1246 and crates/squad-protocol/src/parser/types.rs:663 |  |
| 3393d67de02b7f61 | true on trunk | crates/squad-protocol/src/parser/parser.rs:1169–1178,1247–1257 and crates/squad-core/src/orchestrator/decide.rs:86 |  |
| abb01ff5a095e259 | true on trunk | crates/squad-protocol/src/parser/parser.rs:1076–1081,1090–1101,1259–1265 and crates/squad-protocol/src/parser/types.rs:665 |  |
| d13218dbed4dc56c | true on trunk | crates/squad-protocol/src/parser/parser.rs:1063–1074,1194–1215,1266–1273 and crates/squad-protocol/src/parser/types.rs:666 |  |
| 05f57d5b9383364a | true on trunk | crates/squad-protocol/src/parser/parser.rs:1063–1074,1194–1215,1286–1294 and crates/squad-protocol/src/parser/types.rs:668 |  |
| 931db529980cac83 | true on trunk | crates/squad-protocol/src/parser/parser.rs:1090–1101,1295–1301 and crates/squad-protocol/src/parser/types.rs:669 |  |
| 87d873f1ec6be368 | false | crates/squad-protocol/src/parser/parser.rs:1302–1325 | $trace takes a question and 1–12 total sources. Pasted sources follow -- separators and quoted sources append. |
| d4e5ade53ff3fe32 | cannot tell | crates/squad-protocol/src/parser/parser.rs:1169–1178,1327–1337 confirms the criterion and 3–40 items. The 60-word limit needs runtime validation evidence. |  |
| 0be93985ab02555e | true on trunk | crates/squad-protocol/src/parser/parser.rs:1352–1386,1407–1417 and crates/squad-protocol/src/parser/types.rs:661 |  |
| f2518a9e4e8dd55d | true on trunk | crates/squad-protocol/src/parser/parser.rs:1090–1101,1217–1234 and crates/squad-protocol/src/parser/types.rs:662 |  |
| c0195d42f6a81d97 | true on trunk | crates/squad-protocol/src/parser/parser.rs:1396–1405 |  |
| 84ec5e6374b78e4e | true on trunk | crates/squad-protocol/src/parser/parser.rs:758–770 and crates/squad-protocol/src/parser/controls_tests.rs:195–215 |  |
| cf072fd0084bab05 | cannot tell | crates/squad-protocol/src/parser/parser.rs:68–79,835–846 supports choice tokens and /continue syntax. Human-step completion with omitted input needs confirmation. |  |
| 5b08d53b00d293f1 | true on trunk | crates/squad-protocol/src/parser/parser.rs:114–127,772–790 and crates/squad-protocol/src/parser/types.rs:459–463 |  |
| 1045d6aaf8dac01f | cannot tell | crates/squad-protocol/src/parser/parser.rs:114–127,1420–1427 demonstrates effective values in the parsed input. The full environment seed mapping and preflight pricing freeze need confirmation. |  |
| de41cc7c3cc75bcc | cannot tell | crates/squad-protocol/src/parser/parser.rs:875–899 establishes scope spelling. The row is a fragment and does not include the claimed total. |  |
| 1eb1ca7a88c772ea | cannot tell | crates/squad-core/src/room.rs:965–978 demonstrates shared room resources. The packaging and full in-process delivery claim needs entry-point evidence. |  |
| 5c68334615794d0e | false | Cargo.toml:1–3,23–28 and crates/squad-test-support/Cargo.toml:1–3 | The workspace has six product crates plus squad-test-support. |
| debdd09d37172fa5 | true on trunk | crates/squad-protocol/src/config.rs:427–439 and setup.sh:1 |  |
| f046cd93298c4b9a | false | crates/squad-protocol/src/config.rs:427–487,1072 | SquadConfig loads the selected environment file with Squad’s literal parser. Process variables take precedence. |
| 18bfe2a9b97ed06c | true on trunk | crates/squad-protocol/src/config.rs:291, crates/squad-protocol/src/parser/types.rs:438, crates/squad-protocol/src/parser/parser.rs:114–127,772–790, and crates/squad-core/src/room.rs:1008–1035 |  |
| a1fb9bc34aabbecd | true on trunk | crates/squad-protocol/src/config.rs:352, crates/squad-protocol/src/parser/types.rs:445, crates/squad-protocol/src/parser/parser.rs:114–127,772–790, and crates/squad-core/src/room.rs:1008–1035 |  |
| b7f256aba2c707e3 | true on trunk | crates/squad-protocol/src/parser/types.rs:452–456,517–528, crates/squad-protocol/src/parser/parser.rs:114–127,772–790 and crates/squad-cli/tests/release.rs:1222 |  |
| 5a52129e1f74cd84 | cannot tell | crates/squad-protocol/src/config.rs:417–425,494–514,597 confirms the seven defaults and roster key parsing. The full validation fixture inventory needs confirmation. |  |
| 26388fe225faff64 | cannot tell | crates/squad-protocol/src/constants.rs:16,25 and crates/squad-protocol/src/parser/parser.rs:51 confirm some limits. The ownership of every listed constant needs confirmation. |  |
| aa019a02d6575ad2 | cannot tell | crates/squad-protocol/src/config.rs:350–352 confirms two of the listed diagnostics. The full optional environment setting inventory needs confirmation. |  |
| 5a47792386626a47 | cannot tell | crates/squad-protocol/src/config.rs:417–425 confirms the seven-seat roster. No measurement receipt establishing the stated machine and CI setup was located. |  |
| e4a64a6497422707 | cannot tell | crates/squad-protocol/src/config.rs:417–425 confirms the current seven-seat roster. A timed fan-out acceptance fixture for the six-mailbox target is needed. |  |
| dc0972291a7ca9a0 | cannot tell | crates/squad-tui/src/event_loop.rs:1 identifies the event loop. A timed provider-chunk-to-render fixture is needed. |  |
| 75437503af43d522 | cannot tell | crates/squad-tui/src/event_loop.rs:1 identifies the event loop. A live p95 receipt with separate provider wait is needed. |  |
| 9c16358414111d5b | cannot tell | crates/squad-tui/src/event_loop.rs:1 identifies the event loop. A deterministic first-token fixture asserting both timings is needed. |  |
| 2c448c9301669395 | cannot tell | crates/squad-core/src/room.rs:965 identifies shared room access. A replay timing assertion for 100 items is needed. |  |
| 8b56b06dc411892c | cannot tell | crates/squad-protocol/src/config.rs:417–425 establishes the shipped roster. A 30-minute streaming RSS receipt is needed. |  |
| 06e14a299efbe132 | cannot tell | crates/squad-tui/src/event_loop.rs:1 identifies the TUI loop. A 500-message RSS receipt is needed. |  |
| 65789785e7309d91 | cannot tell | crates/squad-tui/src/event_loop.rs:1 identifies the TUI loop. A benchmark harness asserting the sample count, warm-up and provider split is needed. |  |
| 4b9dd340464ceff2 | cannot tell | crates/squad-protocol/src/config.rs:417–425,597 establishes the roster and nickname path. The performance fixture and duplicate-model persona coverage need confirmation. |  |
| a683e89ca136d633 | cannot tell | crates/squad-protocol/src/config.rs:417–425 establishes the default roster size. A 12-stream effects benchmark and its thresholds need confirmation. |  |
| f1bac1d11f84c217 | true on trunk | crates/squad-store/src/storage.rs:21–28 and crates/squad-core/src/router/mod.rs:1742 |  |
| d1aa2b06758e66e7 | cannot tell | crates/squad-core/src/router/mod.rs:930 routes /clear to store mutation. Retention, deletion coverage and transaction/VACUUM ordering need confirmation. |  |
| d6ef3734f9715a1e | cannot tell | crates/squad-protocol/src/config.rs:417–425 establishes the default roster. An exhaustive recipient-subset canary test is needed. |  |
| 059888bc619f41f4 | cannot tell | crates/squad-agents/src/agents/mod.rs:677 identifies one execution interface. The compile-fail cases for both readers and the room feed need confirmation. |  |
| 2fc82658e13ff0cc | cannot tell | crates/squad-agents/tests/agents_integration.rs:71 exercises context preservation. The held-member and frozen-boundary test coverage needs confirmation. |  |
| 044a415f91212ecd | cannot tell | crates/squad-protocol/src/parser/parser.rs:294–328 establishes question-first parsing. The exact canonical fixture text and all state transitions need confirmation. |  |
| 2c03443d41206255 | cannot tell | crates/squad-core/tests/orchestrator/admission.rs:249 covers judged and unjudged endings. The listed standalone and case-follow-up coverage needs confirmation. |  |
| 9c24646e55a71cdf | cannot tell | crates/squad-core/tests/agents_judge.rs:95 covers cancellation. A fixture for no retroactive scoring and unjudged round dispatch is needed. |  |
| 0d2ce60e4b21bc83 | cannot tell | crates/squad-protocol/src/parser/parser.rs:372–388 establishes entrant validation. The ranking, replay and failure assertions need confirmation. |  |
| c61bf7e0183455d0 | cannot tell | crates/squad-protocol/src/parser/parser.rs:343–369 establishes the grill participant split. Rotation, question cap, PASS and rebuild assertions need confirmation. |  |
| f90074b1ff227dd2 | cannot tell | crates/squad-agents/tests/agents_census.rs:5 covers census answer validation. Lens rotation and all evidence limits need confirmation. |  |
| ac5fce628bcc3353 | cannot tell | crates/squad-cli/tests/output.rs:33 covers pending scoring output shapes. The exact TUI states and complete snapshot list need confirmation. |  |
| bcee2ff23e62bca6 | cannot tell | crates/squad-tui/src/widgets/pick.rs:21–22 verifies both headings. The exact input hints and candidate rendering need confirmation. |  |
| 746712b3382078bf | cannot tell | crates/squad-tui/src/event_loop.rs:337 confirms next_wake scheduling. Exact timing, idle and input-priority behavior need confirmation. |  |
| a4b56c40c331189b | cannot tell | crates/squad-store/src/accounting.rs:818 is one accounting interface. Evidence of the full metrics inventory and diagnostic logging is needed. |  |
| c2b3247be52c6c10 | cannot tell | crates/squad-protocol/src/config.rs:797–803 and crates/squad-protocol/src/constants.rs:162–165 confirm both defaults. The complete persistence and enforcement requirements need confirmation. |  |
| 7d2a253b9a290a13 | cannot tell | crates/squad-core/tests/agents_judge.rs:147 covers scoring exhaustion and daily-limit repair refusal. Preflight's full call-count calculation needs confirmation. |  |
| b77830c5317e72b5 | cannot tell | crates/squad-protocol/src/parser/parser.rs:390–491 identifies the four input kinds. Exact estimates for each paid script and remaining-budget comparison need confirmation. |  |
| f4dfa6c8e64ab401 | cannot tell | crates/squad-store/src/accounting.rs:818 identifies accounting. The generation lookup and unresolved-cost path need confirmation. |  |
| c3ad3761aeb6eee6 | cannot tell | crates/squad-protocol/src/parser/errors.rs:239–241 and crates/squad-protocol/src/constants.rs:162 establish the template and default. Dispatch/queue behavior and exact rendered default text need confirmation. |  |
| 2076c29912cb7e46 | cannot tell | setup.sh:169–177 confirms exclusive creation and permissions. Exact example equivalence and no-echo behavior across all branches need confirmation. |  |
| 9559b6858160f231 | cannot tell | crates/squad-protocol/src/parser/parser.rs:792–811 verifies stop syntax. A TUI fixture for Paste versus Key handling and the full shortcut list is needed. |  |
| 29238b6a86fc47f9 | true on trunk | crates/squad-store/src/room_lock.rs:52 and crates/squad-core/tests/m6_limits.rs:55 |  |
| e0c6368ed47821d5 | cannot tell | crates/squad-protocol/src/parser/parser.rs:792–811 verifies stop actions. The terminal debate state, transcript and judging effects need confirmation. |  |
| 238c4d3fe9cf6a30 | true on trunk | crates/squad-store/src/storage.rs:18–28 |  |
| 5ca589f559d56271 | cannot tell | crates/squad-core/tests/agents_judge.rs:147,178 covers exhaustion and late accounting. Final-judge scheduling after all round scores needs confirmation. |  |
| 857d3011d9b23e9c | cannot tell | crates/squad-store/src/storage.rs:18–30 confirms the ceiling and recovery text. Replay and context-budget mitigation need confirmation. |  |
| 6a0200a5ccfbf9fc | cannot tell | setup.sh:8,169–177 verifies the entry point and file preservation. M7's complete platform verification evidence is needed. |  |
| 6f1f7171922fbb8e | cannot tell | crates/squad-protocol/src/parser/parser.rs:949–975 confirms examples and scopes. The documentation and workflow inventory needs a full cross-check. |  |
| 6c62115d427b642c | cannot tell | crates/squad-protocol/src/config.rs:439 locates the effective configuration loader. The complete option inventory and doctor output need confirmation. |  |
| ebd69f18853b7eec | true on trunk | crates/squad-protocol/src/parser/types.rs:452–456 and crates/squad-cli/tests/foundations_audit.rs:4 and crates/squad-cli/tests/release.rs:1222 |  |
| 98c020d1b34f8a4d | cannot tell | crates/squad-protocol/src/parser/parser.rs:875–922 confirms parser exports. The complete installed command and flag matrix needs confirmation. |  |
| e22bdf7af63e6cf6 | cannot tell | crates/squad-protocol/src/parser/parser.rs:875–922 and crates/squad-core/src/room.rs:965–972 confirm parser and API export. Offline CLI and supporting-record inclusion need confirmation. |  |
| 14633ceeae586b6a | cannot tell | crates/squad-protocol/src/parser/parser.rs:957 identifies the help example. A timed demonstration receipt for the exact requested sequence is needed. |  |
| 747e59eafd14dc43 | cannot tell | crates/squad-tui/src/widgets/pick.rs:21 confirms the title. A timed demonstration receipt showing the pick and confirmation fields is needed. |  |
| 5e714cab083f745f | true on trunk | crates/squad-protocol/src/parser/types.rs:674–682 and crates/squad-protocol/src/parser/parser.rs:88–92 |  |
| b6e7413f146d638b | true on trunk | crates/squad-protocol/src/parser/types.rs:659–681 and crates/squad-protocol/src/parser/parser.rs:88–92 show the release registry excludes $lattice. |  |
| 61122f6e2bb9f336 | true on trunk | crates/squad-protocol/src/parser/types.rs:659–681 and crates/squad-protocol/src/parser/parser.rs:88–92 show the release registry excludes $delphi. |  |
| c20aa1f7a6325be4 | true on trunk | crates/squad-protocol/src/parser/types.rs:659–681 and crates/squad-protocol/src/parser/parser.rs:88–92 show the release registry excludes $assemble. |  |
| 5592eaf26bf8d457 | cannot tell | crates/squad-protocol/src/parser/types.rs:659–681 shows no named verb for this proposal. Evidence of a composed grill-to-census loop and stop rule is needed. |  |
| 7eadc749fbef50f5 | true on trunk | docs/live-smoke-2026-11-25.md:3 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 3fdc773a3c216ffb | true on trunk | docs/live-smoke-2026-11-25.md:8 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 969d4235d1ad89f7 | true on trunk | docs/live-smoke-2026-11-25.md:9 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 013707f79bb5ecae | true on trunk | docs/live-smoke-2026-11-25.md:10 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 0caafcdfdbce8470 | true on trunk | docs/live-smoke-2026-11-25.md:12 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| d9d6b6775966cd4f | true on trunk | docs/live-smoke-2026-11-25.md:13 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| d7bd4d91cab38924 | true on trunk | docs/live-smoke-2026-11-25.md:15 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 6609c79568b811ea | true on trunk | docs/live-smoke-2026-11-25.md:23 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| e0e2d1c6c096a5e6 | true on trunk | docs/live-smoke-2026-11-25.md:24 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| efa7d9cadc86bebe | true on trunk | docs/live-smoke-2026-11-25.md:25 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| d32bff260e279eaa | true on trunk | docs/live-smoke-2026-11-25.md:26 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| bf4603a75d08f6e6 | true on trunk | docs/live-smoke-2026-11-25.md:27 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 0560bbca0f2cfec7 | true on trunk | docs/live-smoke-2026-11-25.md:28 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| b91f12b168f8931f | true on trunk | docs/live-smoke-2026-11-25.md:29 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 9b60690bb4194aef | true on trunk | docs/live-smoke-2026-11-25.md:30 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| b7b274f4ba8cfde4 | true on trunk | docs/live-smoke-2026-11-25.md:31 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 0245293c99a6d28f | true on trunk | docs/live-smoke-2026-11-25.md:32 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 9d8c8c7ad907267f | true on trunk | docs/live-smoke-2026-11-25.md:33 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 9a0ab00cba24e876 | true on trunk | docs/live-smoke-2026-11-25.md:34 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| f435af816bc2e59e | true on trunk | docs/live-smoke-2026-11-25.md:35 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 29ceb2af321d30cd | true on trunk | docs/live-smoke-2026-11-25.md:36 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 441e52249f9f8066 | true on trunk | docs/live-smoke-2026-11-25.md:37 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| d0bd9172ad99647d | true on trunk | docs/live-smoke-2026-11-25.md:38 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 552b84406b6fcc72 | true on trunk | docs/live-smoke-2026-11-25.md:39 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| a26ad7408e0462be | true on trunk | docs/live-smoke-2026-11-25.md:40 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 3f9be498eeea1d92 | true on trunk | docs/live-smoke-2026-11-25.md:41 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| ab8e13ad01e3edf9 | true on trunk | docs/live-smoke-2026-11-25.md:42 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 328f96041a18097a | true on trunk | docs/live-smoke-2026-11-25.md:43 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 4d05e08515495bd2 | true on trunk | docs/live-smoke-2026-11-25.md:44 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 0dca433e54120140 | true on trunk | docs/live-smoke-2026-11-25.md:46 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 55c8ebef162b647b | true on trunk | docs/live-smoke-2026-11-25.md:59 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 011ab750c5c686a0 | true on trunk | docs/live-smoke-2026-11-25.md:78 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| fb8c568d6fd50a68 | true on trunk | docs/live-smoke-2026-11-25.md:80 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| 593f175c75700a37 | true on trunk | docs/live-smoke-2026-11-25.md:89 and docs/live-smoke-2026-11-25.md:7 (historical smoke-test receipt) |  |
| a1a442adb0489e07 | cannot tell | docs/live-smoke-2026-11-25.md:91 records where the raw local evidence was kept. The uncommitted artifacts are needed to verify their contents. |  |
| 4e279bc5bf0ea245 | cannot tell | crates/squad-protocol/tests/config.rs:440–505 establishes settings coverage. All roster, persona, user-name and judge fixture assertions need confirmation. |  |
| 6cb3369c02bf82fe | cannot tell | crates/squad-protocol/src/config.rs:335–337,939–966 and crates/squad-protocol/tests/config.rs:445–504 support defaults, diagnostics and precedence. The optional-variable documentation location needs confirmation. |  |
| 01bb99c7fd7b414a | true on trunk | crates/squad-agents/Cargo.toml:10–33 and crates/squad-agents/src/lib.rs:3–13 |  |
| dfd2477f3a24220c | cannot tell | crates/squad-protocol/src/config.rs:797–803,907,967 establishes some settings. The complete documented defaults and fixture list need confirmation. |  |
| 4fc6cf1f39735c86 | true on trunk | crates/squad-protocol/src/config.rs:350 and crates/squad-protocol/src/parser/types.rs:452–456 and crates/squad-cli/tests/foundations_audit.rs:4–39 |  |
| 4f0bb2e3198cb269 | true on trunk | crates/squad-cli/Cargo.toml:15–17 and crates/squad-cli/src/main.rs:46 |  |
| 72faffae06a43466 | true on trunk | crates/squad-agents/Cargo.toml:10–24 and crates/squad-agents/src/lib.rs:3–13 |  |
| 4ba8916847d17611 | cannot tell | crates/squad-protocol/src/parser/controls_tests.rs:195 identifies one fixture. The temporary-data and snapshot harnesses in all three crates need confirmation. |  |
| d26e6b4a086d9404 | true on trunk | crates/squad-protocol/src/config.rs:9,427–439,939–967 |  |
| f640a988a97e6c93 | true on trunk | crates/squad-protocol/src/config.rs:335–337,939–966 and crates/squad-protocol/tests/config.rs:285–292,440–504 |  |
| 71ac116add936954 | true on trunk | crates/squad-protocol/src/constants.rs:64,70,116,201–202,240 |  |
| 656b53e36f0da165 | true on trunk | crates/squad-protocol/src/config.rs:146,797–803,907,967 and crates/squad-protocol/src/parser/types.rs:444–449 |  |
| 7a5dd88bd8d6b1df | cannot tell | crates/squad-protocol/src/config.rs:885,907,966 confirms explicit-setting provenance. Assertions for both settings and the downstream capability decisions need confirmation. |  |
| 62d6ac087f512ccb | true on trunk | crates/squad-protocol/src/config.rs:350 and crates/squad-protocol/src/parser/types.rs:452–456 and crates/squad-protocol/tests/foundations_audit.rs:5 |  |
| a967a64bb9a3b0ef | cannot tell | .gitignore:2 and setup.sh:176 confirm the ignore rule and use of the example. Verbatim equivalence needs a matched reference. |  |
| b6eaa3f33634a774 | false | crates/squad-protocol/tests/config.rs:440–505 | Banner and effects defaults, process overrides and empty-value errors are tested in crates/squad-protocol/tests/config.rs. |
| d2967d84654cf5d1 | false | crates/squad-protocol/tests/config.rs:465–505 | The protocol configuration tests exercise file and process precedence for the added settings. |
| 82fea148f8dd0aba | true on trunk | crates/squad-cli/tests/foundations_audit.rs:4–39 and crates/squad-protocol/src/config.rs:439–487 |  |
| f647f60b8942e7a8 | true on trunk | setup.sh:64–108 |  |
| db97517113ac113c | true on trunk | setup.sh:64–127 |  |
| 36f168dd6d9aabd7 | true on trunk | setup.sh:44–61 |  |
| 7b8c9ecd12c06d2c | true on trunk | setup.sh:17–18,32,145–156 |  |
| 5e1e6caf07399c56 | true on trunk | setup.sh:169–205 |  |
| ea86cd3b2bd78072 | true on trunk | setup.sh:209–235 |  |
| 2a5397cb7aaa8867 | true on trunk | setup.sh:8,32–39,169–177,209 |  |
| 16671dd37bd506b3 | true on trunk | .github/workflows/ci.yml:192–220,227–259 |  |
| 9103c772c3a93e42 | cannot tell | setup.sh:8 lists the flags. The complete README inventory against the release definitions needs confirmation. |  |
| bff72dc4c488e0ec | cannot tell | crates/squad-protocol/src/config.rs:335–337,939–966 establishes the values and defaults. The matching README entries need confirmation. |  |
| 0085dfc2b75277c8 | cannot tell | crates/squad-protocol/src/config.rs:797–803,907,967 establishes several settings. Complete matching README coverage and example equivalence need confirmation. |  |
| 91d941fe91584bee | cannot tell | crates/squad-protocol/src/parser/types.rs:452–456 and crates/squad-cli/tests/release.rs:1222 establish persisted census behavior. The specified README links, judge settings and build order need confirmation. |  |
| f4b0069dfc0e2f1e | true on trunk | docs/demo/captures/chain-100x30/index.md:3,6 and docs/demo/captures/chain-100x30/002-default-build.txt:1 (offline synthetic capture) |  |
| 97b5f4bd070eb5ca | true on trunk | docs/demo/captures/chain-100x30/index.md:3,7 and docs/demo/captures/chain-100x30/003-default-tournament.txt:1 (offline synthetic capture) |  |
| cd11db6db1ac9812 | true on trunk | docs/demo/captures/chain-100x30/index.md:3,9 and docs/demo/captures/chain-100x30/005-default-participants.txt:1 (offline synthetic capture) |  |
| f29e46928bcb2e91 | true on trunk | docs/demo/captures/chain-100x30/index.md:3,10 and docs/demo/captures/chain-100x30/006-default-start.txt:1 (offline synthetic capture) |  |
| 005456963afc46a5 | true on trunk | docs/demo/captures/chain-100x30/index.md:3,14 and docs/demo/captures/chain-100x30/010-default-next-0.txt:1 (offline synthetic capture) |  |
| 37057a1556202c0f | true on trunk | docs/demo/captures/chain-100x30/index.md:3,18 and docs/demo/captures/chain-100x30/014-default-next-1.txt:1 (offline synthetic capture) |  |
| 671f8373927cec56 | true on trunk | docs/demo/captures/chain-100x30/index.md:3,22 and docs/demo/captures/chain-100x30/018-default-next-2.txt:1 (offline synthetic capture) |  |
| f2cc17b53fbfb304 | true on trunk | docs/demo/captures/chain-100x30/index.md:3,26 and docs/demo/captures/chain-100x30/022-default-next-3.txt:1 (offline synthetic capture) |  |
| 1d7a71b6d018b73d | true on trunk | docs/demo/captures/chain-100x30/index.md:3,30 and docs/demo/captures/chain-100x30/026-default-next-4.txt:1 (offline synthetic capture) |  |
| 29dcd6d58eb347ac | true on trunk | docs/demo/captures/chain-100x30/index.md:3,32 and docs/demo/captures/chain-100x30/028-default-leave-reader.txt:1 (offline synthetic capture) |  |
| b7354f782d55b656 | cannot tell | crates/squad-protocol/src/parser/parser.rs:1229–1234 confirms the mode. The exact follow-up confirmation wording needs a TUI assertion. |  |
| 85c3700308ad8fb0 | cannot tell | crates/squad-cli/tests/stage_admission.rs:872 identifies the PRD follow-up workflow. The exact finding-disposition input forms need confirmation. |  |
| b23c409bdba33688 | cannot tell | crates/squad-protocol/src/parser/parser.rs:730–737 establishes shared slash parsing. Each menu's input routing needs confirmation before asserting universal coverage. |  |
| a701550ea6ca2863 | cannot tell | crates/squad-cli/tests/mcp.rs:1989 establishes a context-fit refusal fixture. The exact TUI choice list needs confirmation. |  |
| 3bf27712d540953f | cannot tell | crates/squad-protocol/src/parser/parser.rs:1102–1103,1134–1154 confirms --rounds, default 3, and the 1–5 range. Both attack phases and revision ownership need engine evidence. |  |
| 370799a23ebc86f2 | cannot tell | crates/squad-cli/tests/stage_admission.rs:31 addresses stage approval. Reservation, retry and forfeiture behavior for the planned mode needs confirmation. |  |
| c2843084832403b3 | cannot tell | crates/squad-tui/src/widgets/pick.rs:21–22 locates one selection widget. The specified generic menu behavior needs widget or PTY evidence. |  |
| a49a831323e22f60 | cannot tell | crates/squad-protocol/src/parser/types.rs:659–673 confirms 19 executable verb names. The claimed door placement and referenced PR table need confirmation. |  |
| d4cd811d81bb5de7 | cannot tell | crates/squad-cli/src/args.rs:29,953–958 confirms --expert. The toggle, one-line decisions and exact three-contest offer need confirmation. |  |
| 4da1c92df2850a27 | cannot tell | crates/squad-cli/src/mcp/mod.rs:300–316 confirms tournament and confirmation tools. The claimed common argument defaults, notification and saved-path contract need verification across all four registrations. |  |
| 90606fb603228ef0 | true on trunk | docs/e2e/validation-mcp-data-installed.md:5 (historical installed-build receipt) |  |
| d377b287e29e914d | true on trunk | docs/e2e/validation-mcp-data-installed.md:59 (historical installed-build receipt) |  |
| 12130e3a4a29931f | true on trunk | docs/e2e/validation-mcp-data-installed.md:66 (historical installed-build receipt) |  |
| 6ae78d13ba8f7d9e | true on trunk | docs/e2e/validation-mcp-data-installed.md:89 (historical installed-build receipt) |  |
| f2a04724d4a98357 | true on trunk | docs/e2e/validation-mcp-data-installed.md:92 (historical installed-build receipt) |  |
| 46f40c04972d2b74 | cannot tell | origin/docs/v1.0.0-final-sync:docs/release/v1.0.0-runbook.md:68 lists the proposed artifacts. The exact artifact manifest from a release job needs confirmation. |  |
| d139ff4366ffb6e0 | cannot tell | origin/docs/v1.0.0-final-sync:docs/release/v1.0.0-runbook.md:93 describes the distinction. A verifier assertion for weak versus required symbols is needed. |  |
| 4f81964127a22067 | cannot tell | origin/docs/v1.0.0-final-sync:docs/release/v1.0.0-runbook.md:131 specifies the scenario. A PTY receipt for both quit keys, exit 0 and terminal restoration without a credential is needed. |  |
| 1ab6b9517c82d465 | cannot tell | origin/docs/v1.0.0-final-sync:docs/release/v1.0.0-runbook.md:370 records the rehearsal requirement. A container invocation receipt covering all names is needed. |  |
| 2a362faa7a64c66c | cannot tell | crates/squad-cli/tests/send.rs:316,396 verifies some send output and references. The complete output inventory and --yes and no-wait behavior need confirmation. |  |
| 5d15af93ee0ef2f2 | true on trunk | crates/squad-cli/tests/doctor.rs:127,218 |  |
| 9becec992deb8b77 | cannot tell | crates/squad-core/src/router/debugging.rs:512,836–857 confirms terminal handling and insufficient hypotheses. The full proposal, repair, replacement, retained-evidence and quota paths need confirmation. |  |
