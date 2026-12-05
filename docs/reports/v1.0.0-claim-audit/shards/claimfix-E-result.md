# Squad documentation claim review (group E)

Source audited at `c91f93f7d011de9372efbb6d81cbfd42eef2f4c9` on both `origin/main` and `origin/release-1.0.0`.

| ID | Verdict | Evidence | Note |
|---|---|---|---|
| 9a0905a4ee726911 | fixed | `crates/squad-tui/src/accessibility.rs:15`, `crates/squad-protocol/src/config.rs:536` | Both environment controls are accepted and absent from the table. |
| 5486629d40129943 | fixed | `crates/squad-protocol/src/constants.rs:196`, `crates/squad-protocol/src/constants.rs:248`, `crates/squad-core/src/router/census.rs:263` | Several mode judges use fixed medium effort. Tournament uses fixed high. |
| b2292df489134f10 | reader wrong | `crates/squad-protocol/src/census.rs:1`, `crates/squad-protocol/src/envelopes.rs:361` | The claim assigns specification ownership to PRD 08 and already makes the protocol Rust types normative for built modes. |
| 93eb2f8cb3ab3f88 | fixed | `Cargo.lock:1196`, `crates/squad-core/src/banner/mod.rs:13` | Kept the dated library decision and added the release font details. |
| e5e5784eaa4fdb53 | fixed | `crates/squad-tui/src/theme/palette.rs:260`, `crates/squad-tui/src/theme/palette.rs:267` | Dark-theme gold is the accent. Rules use the terminal default. |
| 7ab6df79d52990ab | fixed | `crates/squad-tui/src/fx/debate.rs:36`, `crates/squad-tui/src/fx/debate.rs:294` | The tally keeps its 400 ms timing and uses available width up to 30 cells. |
| a97ef96b733e2270 | fixed | `crates/squad-tui/src/fx/banner.rs:185`, `crates/squad-tui/src/fx/banner.rs:368` | Final-round art uses red and gold halves with shared entrance timing. |
| 2f4089e58ace1341 | fixed | `crates/squad-tui/src/fx/command.rs:39`, `crates/squad-tui/src/fx/command.rs:114` | The 280 ms style-only wipe requires full effects, colour and synchronized output. |
| 2ff19172086db513 | fixed | `crates/squad-tui/src/fx/verdict.rs:350` | The winning nameplate uses reverse video for the 120 ms beat. |
| 70d1a3168554b635 | fixed | `crates/squad-tui/src/fx/verdict.rs:219`, `crates/squad-tui/src/fx/verdict.rs:290` | Confetti can still render during the first 100 ms of background undimming. |
| d64ff378a9009412 | fixed | `Cargo.toml:3`, `crates/squad-test-support/Cargo.toml:2` | The workspace includes the test support crate. |
| ef7bb415cdaf91db | fixed | `crates/squad-tui/src/widgets/input.rs:103`, `crates/squad-tui/src/widgets/input.rs:142`, `crates/squad-tui/src/ui.rs:486` | A single-line draft needs two rows with its title. Live rendering puts spending in the header. |
| a6b9040b3b940fe6 | fixed | `crates/squad-tui/src/widgets/budget.rs:87`, `crates/squad-tui/src/widgets/budget.rs:277` | Updated the matching mock rows to show the accounting label. The meter uses spare cells. |
| 3e062c5d06f8388f | fixed | `crates/squad-tui/src/help/bindings.rs:701`, `crates/squad-tui/src/ui.rs:898` | The active-work footer shows search, focus, help and stop. |
| a0ae2c86d95a1226 | fixed | `crates/squad-tui/src/help/bindings.rs:701`, `crates/squad-tui/src/ui.rs:898` | The same active-work footer fits the narrow mock. |
| 024c3f2e96d7d33d | fixed | `crates/squad-protocol/src/parser/errors.rs:207` | Used the complete validation message. |
| 8f3677f7c9bb8eb1 | fixed | `crates/squad-tui/src/app.rs:1756`, `crates/squad-tui/tests/app_shell.rs:24` | Used the displayed Escape confirmation. |
| cf74ceeb715a42b2 | fixed | `crates/squad-tui/src/help/bindings.rs:195`, `crates/squad-tui/src/app.rs:2707`, `crates/squad-tui/src/app.rs:2787` | F7 reaches report details. F5 handles the Crosscheck grid or completed report. |
| 98b422f6f7b6e331 | reader wrong | `crates/squad-core/src/banner/mod.rs:11`, `crates/squad-core/src/banner/mod.rs:13` | Standard and Small are the embedded default and compact fonts described by the claim. The cited path is crate-relative shorthand. |
| d43ea3aa9bbb99b0 | fixed | `crates/squad-tui/src/ui.rs:477`, `crates/squad-tui/src/widgets/budget.rs:241`, `crates/squad-tui/src/widgets/budget.rs:277` | The live header prioritizes exact amounts and draws a meter in spare cells. |
| 2f05edd262a3354b | fixed | `crates/squad-tui/src/app.rs:2707`, `crates/squad-tui/src/app.rs:2748` | Documented the Details and Crosscheck Grid actions. |
| 25cf1740b68d29ca | fixed | `crates/squad-tui/src/search.rs:179`, `crates/squad-tui/src/help/bindings.rs:249` | Search advertises Enter and Down for next, and Shift+Enter and Up for previous. |
| bec884cf50df6d63 | fixed | `crates/squad-tui/src/help/bindings.rs:204`, `crates/squad-tui/src/app.rs:2108` | Interrupt cancels work or a cost preview before considering quit. |
| e6ea941d857ec3e6 | fixed | `crates/squad-agents/tests/isolation.rs:4`, `crates/squad-agents/Cargo.toml:10` | Recorded the release test location and dependency boundary. |
| f82ee4f5e6fd5373 | fixed | `crates/squad-core/tests/room_judge.rs:109`, `crates/squad-core/tests/room_judge.rs:211`, `crates/squad-core/tests/orchestrator/judge.rs:153` | Recorded the suites covering rulings and verdicts. |
| 7f68baf37c7a326a | fixed | `crates/squad-core/tests/contest_storage.rs:250`, `crates/squad-core/tests/e2e_room.rs:688`, `crates/squad-core/tests/grill_workflows.rs:548`, `crates/squad-tui/tests/preflight.rs:235` | Recorded release coverage for pick validation, answer reuse and post-pick preflight. |
| 528c5951a2a3b353 | fixed | `crates/squad-core/tests/contest_storage.rs:325`, `crates/squad-core/tests/m5b_debate_audit.rs:166`, `crates/squad-tui/tests/m4b_fx_input_audit.rs:113` | Recorded the release checks for stopped picks, retained replies and Escape handling. |
| d81cf55efefca561 | fixed | `crates/squad-core/tests/census_tally.rs:180`, `crates/squad-protocol/src/census.rs:413`, `crates/squad-protocol/src/census.rs:538` | Recorded where tally checks and estimate logic live. |
| 801979d4ecbc51a6 | fixed | `crates/squad-core/tests/crosscheck_policy.rs:75`, `crates/squad-core/tests/crosscheck_room.rs:200` | Recorded the release grid, cap and assignment suites. |
| e51b9e87ed1dad6c | fixed | `crates/squad-cli/tests/m6_performance.rs:31`, `crates/squad-tui/benches/composed_streams.rs:95`, `docs/performance.md:342`, `docs/performance.md:347` | Recorded the CLI latency and memory gate, the TUI full-effects benchmark and both receipts. |
| d1a6975f59873d74 | fixed | `crates/squad-tui/tests/m6_effects.rs:12`, `crates/squad-tui/tests/m6_effects.rs:41` | Recorded the actual governor and idle-frame suite. |
| a0f28993dc6acfce | fixed | `crates/squad-core/tests/orchestrator/admission.rs:333`, `crates/squad-protocol/src/constants.rs:64`, `crates/squad-protocol/src/constants.rs:116`, `crates/squad-protocol/src/constants.rs:201` | Recorded the reservation check and the protocol constants it relies on. |
| ce5fed51e6cea86e | fixed | `crates/squad-core/tests/orchestrator/judge.rs:262`, `crates/squad-core/tests/orchestrator/judge.rs:363`, `crates/squad-core/tests/agents_judge.rs:147`, `crates/squad-core/tests/agents_judge.rs:178` | Recorded the suites covering manual preflight, prior scores and late accounting. |
| 73f7297e142f836f | fixed | `crates/squad-core/tests/census_workflows.rs:258`, `crates/squad-core/tests/crosscheck_room.rs:222`, `crates/squad-core/tests/survey_workflows.rs:212`, `crates/squad-core/tests/probe_workflows.rs:320` | Recorded the release workflow suites that assert call counts. |
| 60a8cff51b06b32f | fixed | `crates/squad-core/tests/agents_judge.rs:95`, `crates/squad-core/tests/agents_judge.rs:178`, `crates/squad-core/tests/room_judge.rs:211`, `crates/squad-core/tests/orchestrator/judge.rs:262` | Recorded where cancellation and later-judge coverage live. |
| efad84a64d785a43 | fixed | `crates/squad-cli/src/main.rs:739`, `crates/squad-cli/src/main.rs:765`, `crates/squad-cli/tests/lifecycle.rs:53`, `crates/squad-core/tests/room_lifecycle.rs:72`, `crates/squad-cli/tests/send.rs:686` | Recorded the release open-policy and send checks, and the models and doctor early returns. |
