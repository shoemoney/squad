# Squad group F claim review

Source: `origin/main` and `origin/release-1.0.0` at `c91f93f7d011de9372efbb6d81cbfd42eef2f4c9`.

| ID | Verdict | Evidence | Note |
|---|---|---|---|
| 20404b5d416462e1 | fixed | crates/squad-tui/src/typeahead.rs:20-46 | Bass Ackwards follows Forecast and Tune follows Readback. |
| 7b40ce2402df364b | fixed | crates/squad-core/src/router/bass_ackwards_prd.rs:1266, crates/squad-core/src/router/bass_ackwards_prd.rs:1302, crates/squad-core/src/orchestrator/bass_ackwards_prd.rs:640 | The writer uses a -prd.md suffix. |
| f44721e696d30204 | fixed | crates/squad-core/src/router/bass_ackwards_prd.rs:1266, crates/squad-core/src/router/bass_ackwards_prd.rs:1302, crates/squad-core/tests/bass_ackwards_prd_workflows.rs:314-322 | The workflow reads the saved file and checks its byte count. |
| 1fb61396dbf0dbd2 | fixed | crates/squad-protocol/src/config.rs:866; crates/squad-protocol/src/roster.rs:10 | The environment override defaults to the free ERNIE model. |
| 1ad7ac4d4f90cce1 | fixed | crates/squad-protocol/src/config.rs:875; crates/squad-protocol/src/constants.rs:201; crates/squad-agents/src/registry.rs:210; crates/squad-agents/src/openrouter.rs:184; crates/squad-agents/src/openrouter.rs:209 | The request uses provider-specific effort or a token budget. |
| d7bd6adeac3cb30e | fixed | crates/squad-core/prompts/grill.question.md:3; crates/squad-core/prompts/grill.question.md:9; crates/squad-core/prompts/grill.question.md:20; crates/squad-protocol/src/constants.rs:46; crates/squad-protocol/src/grill.rs:259 | The template asks for 150 words and the protocol validates against the 200-word constant. |
| 1ef7fdb034759044 | reader wrong | crates/squad-store/src/accounting.rs:634; crates/squad-store/src/accounting.rs:694; crates/squad-store/src/accounting.rs:731; crates/squad-store/src/accounting.rs:736–775 | The reader confirms the documented trunk behavior. The change is explicitly marked pending. |
| ff5878445c80f102 | fixed | crates/squad-store/src/accounting.rs:133; crates/squad-store/src/accounting.rs:159; crates/squad-store/src/accounting.rs:185; crates/squad-store/src/accounting.rs:160–182 | The refusal reports the cost and remaining session budget when available. |
| 2292841711f97ad7 | fixed | crates/squad-protocol/src/contest.rs:8; crates/squad-protocol/src/parser/types.rs:659 | The nine-mode scope is historical. The release defines nineteen kinds. |
| 6166f625192b06a7 | fixed | crates/squad-core/tests/forge_workflows.rs:273; crates/squad-tui/src/typeahead.rs:9; crates/squad-core/tests/forge_workflows.rs:425–430 | The workflow covers both fusion and original winners. |
| 85e34b9befe8b7d6 | fixed | crates/squad-protocol/src/forge.rs:7; crates/squad-protocol/src/debugging.rs:6; crates/squad-tui/src/typeahead.rs:197 | The scaffold instruction is historical. All nine release switches are true. |
| ddd2747cd2adc400 | fixed | crates/squad-protocol/src/parser/errors.rs:137 | The current string distinguishes participating members from the judge. |
| c923c5cc7800d542 | fixed | crates/squad-tui/src/typeahead.rs:8; crates/squad-tui/src/typeahead.rs:43 | The inventory distributes the nine entries throughout the list. |
| f8b09548706f2571 | fixed | crates/squad-cli/src/mcp/mod.rs:203; crates/squad-cli/src/mcp/mod.rs:219; crates/squad-cli/src/mcp/mod.rs:251; crates/squad-cli/src/mcp/mod.rs:267; crates/squad-cli/src/mcp/mod.rs:295; crates/squad-cli/src/mcp/mod.rs:360–367 | Preserved the M8 plan and recorded the wider release tool list. |
| fae54a801f50aefc | fixed | crates/squad-agents/src/agents/forge.rs:1; crates/squad-agents/tests/support/offline/forge.rs:1 | Preserved the worker file plan and noted the shipped Forge fixture path. |
| eded839db2be1fdf | fixed | crates/squad-protocol/src/constants.rs:16; crates/squad-protocol/src/constants.rs:19; crates/squad-protocol/src/constants.rs:22; crates/squad-protocol/src/parser/parser_tests.rs:219 | The release default is 10 and the accepted range is 1–20. |
| 4d1fd07c551fd204 | reader wrong | crates/squad-protocol/src/parser/errors.rs:224; crates/squad-protocol/src/parser/parser.rs:294–305, crates/squad-protocol/src/parser/validate_context.rs:67 | A question-first debate can collect more than two candidates. The parser still requires exactly two debaters. |
| 06819b0ebddc21b7 | fixed | crates/squad-cli/src/args.rs:238; crates/squad-cli/src/args.rs:278 | The release provides a terminal interface and an MCP server command. |
| ff49c7f1b2f96508 | fixed | crates/squad-store/src/lib.rs:10; crates/squad-cli/src/args.rs:273 | The local store is SQLite and the CLI includes setup. |
| 5313959b2d417772 | fixed | crates/squad-tui/Cargo.toml:23; crates/squad-cli/src/args.rs:238 | Preserved the M4 decision and recorded the shipped terminal interface. |
| 850004ff8c2cf92e | fixed | crates/squad-store/src/lib.rs:10 | The shipped local store is SQLite. |
| 7c96e3ccc32b4a9a | fixed | crates/squad-cli/src/args.rs:238; crates/squad-cli/src/args.rs:278 | Preserved the desktop feature decision and recorded the shipped interface. |
| c63b40fd8e31fe39 | fixed | crates/squad-cli/src/args.rs:52; crates/squad-cli/src/args.rs:304; crates/squad-protocol/src/config.rs:493–518 | The release merges process overrides and seeds a default roster when needed. |
| f4e708cb704a809d | fixed | crates/squad-protocol/src/contest.rs:8; crates/squad-protocol/src/parser/types.rs:659 | Preserved the original count and recorded the nineteen release kinds. |
| 82e51d7e7d9d4fbd | fixed | scripts/e2e/run-tui.sh:4; scripts/e2e/tui.py:382–398,413–417,570 | The fixture path is a default with two supported overrides. |
| b358c27d9cd20da0 | fixed | Cargo.toml:3,23–28; crates/squad-agents/Cargo.toml:10–29 | The workspace glob includes squad-test-support. |
| a2a292efec843f5c | fixed | crates/squad-protocol/src/config.rs:866–873; crates/squad-protocol/src/roster.rs:10 | The default judge is the free ERNIE model, with an environment override. |
| 4b24490989a90977 | fixed | crates/squad-protocol/src/config.rs:646–675; crates/squad-core/src/orchestrator/judge.rs:8–28 | Fallbacks default to roster order and filter by nick and resolved model. |
| 075f36d383385945 | fixed | crates/squad-tui/src/wizard.rs:1425–1469; crates/squad-tui/src/help/bindings.rs:103–140; crates/squad-tui/src/wizard.rs:1545–1589 | Preserved the picker plan and recorded the shipped row, details and free-model shortcut. |
