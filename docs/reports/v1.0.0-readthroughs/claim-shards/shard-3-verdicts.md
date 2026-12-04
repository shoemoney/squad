| id | true on trunk / false / branch-only / cannot tell | evidence file:line | corrected wording if false |
| --- | --- | --- | --- |
| 0a55d5e3c56abc3f | cannot tell | Single-front-end invariant unproven at crates/squad-cli/Cargo.toml:16 |  |
| 69be8c725513ee13 | true on trunk | `crates/squad-protocol/src/lib.rs:12`, `crates/squad-protocol/src/lib.rs:21`, `crates/squad-protocol/src/lib.rs:28-38` |  |
| e11f2b3d4ee313f2 | true on trunk | `crates/squad-store/src/schema.rs:15`, `crates/squad-store/src/commit.rs:1`, `crates/squad-store/src/readers.rs:6` |  |
| 5a1982b45b02b962 | true on trunk | `crates/squad-agents/src/lib.rs:85-96` |  |
| e41243197f51be48 | true on trunk | `crates/squad-core/src/lib.rs:18-27`, `crates/squad-core/src/banner/mod.rs:14-17`, `crates/squad-core/src/room.rs:281` |  |
| 8808e8218fc09707 | true on trunk | crates/squad-tui/Cargo.toml:20; crates/squad-tui/src/room_adapter.rs:94-107 |  |
| 01c626c216f01c8b | true on trunk | `crates/squad-cli/Cargo.toml:16`, `crates/squad-cli/src/args.rs:6-17`, `crates/squad-cli/src/lib.rs:11-24` |  |
| 5c385d0c66ceaebc | cannot tell | crates/squad-agents/tests/isolation.rs:4 confirms compile-fail tests; need executor wiring |  |
| 2ea7c9f40e6c3ada | true on trunk | `rust-toolchain.toml:2-3`, `Cargo.lock:1`, `.github/workflows/ci.yml:114-145`, `.github/workflows/mac-perf.yml:45-47` |  |
| 9a0905a4ee726911 | false | `crates/squad-cli/src/args.rs:18-19`, `crates/squad-cli/src/args.rs:64-66`, `crates/squad-protocol/src/constants.rs:78-153` | Configuration also accepts `SQUAD_PLAIN` and `SQUAD_CATALOG`. Protocol defines compile-time limits. |
| be108d2d4694f370 | true on trunk | `crates/squad-protocol/src/constants.rs:194` |  |
| 334ade227a525597 | true on trunk | `crates/squad-protocol/src/constants.rs:15-22`, `crates/squad-protocol/src/parser/parser_tests.rs:210` |  |
| 5486629d40129943 | false | `crates/squad-protocol/src/constants.rs:196-206`, `crates/squad-protocol/src/config.rs:840-890` | Medium for members and census, crosscheck, survey and probe judges. Low for `judge.round`. Other final judges default to high. |
| eadcc5b538099d3e | true on trunk | `crates/squad-protocol/src/constants.rs:78-88` |  |
| b2a28016a5ebcb97 | true on trunk | `crates/squad-protocol/src/constants.rs:95` |  |
| af1400ecc0bfb193 | true on trunk | `crates/squad-protocol/src/constants.rs:156` |  |
| c757f0c94526a12e | true on trunk | `crates/squad-protocol/src/constants.rs:158-159` |  |
| 1cfebf01ff4215b0 | cannot tell | crates/squad-protocol/src/constants.rs:162 confirms $150; need session storage scope |  |
| 913cec485b99b678 | true on trunk | `crates/squad-protocol/src/constants.rs:165` |  |
| 624f9b2abf601207 | true on trunk | `crates/squad-protocol/src/constants.rs:98` |  |
| 90305aa485155a62 | true on trunk | `crates/squad-protocol/src/constants.rs:100-104` |  |
| b3e782b441848a82 | true on trunk | `crates/squad-protocol/src/constants.rs:171` |  |
| 5362c0f268190183 | true on trunk | `crates/squad-protocol/src/constants.rs:173-177` |  |
| 76627cf9a0384ad2 | true on trunk | `crates/squad-protocol/src/constants.rs:24-31`, `crates/squad-protocol/src/parser/parser_tests.rs:210` |  |
| 97d2b9cbbb1c2785 | true on trunk | `crates/squad-protocol/src/constants.rs:46`, `crates/squad-protocol/src/grill.rs:259` |  |
| 1edc1ab1c1241271 | true on trunk | `crates/squad-protocol/src/constants.rs:37`, `crates/squad-protocol/src/config.rs:917` |  |
| 19c516fd470d9b23 | true on trunk | `crates/squad-protocol/src/config.rs:922`, `crates/squad-protocol/src/constants.rs:49` |  |
| 852a876731aa5f8a | true on trunk | `crates/squad-protocol/src/constants.rs:67` |  |
| bf8cd23c8e748fc0 | true on trunk | `crates/squad-protocol/src/constants.rs:189` |  |
| 838f07a940f355c2 | true on trunk | `crates/squad-protocol/src/parser/types.rs:452-456`, `crates/squad-protocol/src/envelopes.rs:1731` |  |
| b8ffbb79c4e952bd | cannot tell | crates/squad-core/src/router/mod.rs:939 shows deferred VACUUM; need retention and accounting evidence |  |
| b72998028afb1ad0 | true on trunk | `crates/squad-protocol/src/config.rs:12-30`, `crates/squad-protocol/src/config.rs:427-434`, `crates/squad-cli/src/args.rs:52-63` |  |
| 3bd861d334263453 | true on trunk | `crates/squad-cli/src/args.rs:52-54`, `crates/squad-protocol/src/config.rs:991-1001` |  |
| 81c7dbf35bd9a970 | true on trunk | `crates/squad-protocol/src/config.rs:472-485`, `crates/squad-protocol/src/config.rs:493-525`, `crates/squad-protocol/src/config.rs:991-1011` |  |
| 10fd273ca66a21cc | cannot tell | crates/squad-protocol/src/config.rs:486-489 establishes file base; need flag path resolution |  |
| 276ac22bb378776a | true on trunk | `crates/squad-protocol/src/config.rs:19` |  |
| 8103df0257297f88 | cannot tell | crates/squad-protocol/src/config.rs:966 confirms fx explicit; need validation and lite paths |  |
| 7c53a8144bf0ffcd | cannot tell | Table header at docs/prd/05-foundations-room-api-and-cli.md:274; no behavior to verify |  |
| b95a8350465fd784 | true on trunk | crates/squad-cli/src/env-help.md:9; crates/squad-protocol/src/constants.rs:15-22 |  |
| 40fbecb5dc93e426 | true on trunk | `crates/squad-protocol/src/config.rs:417-425`, `crates/squad-protocol/src/config.rs:560-620`, `crates/squad-protocol/src/config.rs:1013-1019` |  |
| 7d0de843ae07446e | true on trunk | `crates/squad-protocol/src/config.rs:418`, `crates/squad-protocol/src/config.rs:560-620` |  |
| fe255fcee6a520ce | true on trunk | `crates/squad-protocol/src/config.rs:419`, `crates/squad-protocol/src/config.rs:560-620` |  |
| 0a2fa52d75d1757e | true on trunk | `crates/squad-protocol/src/config.rs:420`, `crates/squad-protocol/src/config.rs:560-620` |  |
| 68838ef6e794bfd1 | true on trunk | `crates/squad-protocol/src/config.rs:421`, `crates/squad-protocol/src/config.rs:560-620` |  |
| 2183399bfe9ddf3c | true on trunk | `crates/squad-protocol/src/config.rs:422`, `crates/squad-protocol/src/config.rs:560-620` |  |
| 8f872c2ab8f34e89 | true on trunk | `crates/squad-protocol/src/config.rs:423`, `crates/squad-protocol/src/config.rs:560-620` |  |
| ad0481e1bb292d81 | true on trunk | `crates/squad-protocol/src/config.rs:424`, `crates/squad-protocol/src/config.rs:560-620` |  |
| 5a34ce05513bdc1a | true on trunk | `crates/squad-protocol/src/config.rs:866-873`, `crates/squad-protocol/src/roster.rs:10` |  |
| e301605ff87b3a1c | true on trunk | crates/squad-cli/src/env-help.md:19; crates/squad-protocol/src/config.rs:678 |  |
| bab01a170a543497 | true on trunk | crates/squad-cli/src/env-help.md:20; crates/squad-agents/src/context.rs:63-64 |  |
| 15414d99281a503b | true on trunk | `crates/squad-protocol/src/config.rs:786-793`, `crates/squad-protocol/src/config.rs:1046`, `crates/squad-protocol/src/constants.rs:162` |  |
| 6002e756e5df39eb | true on trunk | `crates/squad-protocol/src/config.rs:794-803`, `crates/squad-protocol/src/config.rs:1046`, `crates/squad-protocol/src/constants.rs:165` |  |
| a283829ae187276c | true on trunk | `crates/squad-protocol/src/config.rs:916`, `crates/squad-protocol/src/constants.rs:34` |  |
| 7e9aacae306c479b | true on trunk | `crates/squad-protocol/src/config.rs:917`, `crates/squad-protocol/src/constants.rs:37` |  |
| 87e3b481412ead82 | true on trunk | `crates/squad-protocol/src/config.rs:918-921`, `crates/squad-protocol/src/constants.rs:40` |  |
| d019ca3a0c2aa199 | true on trunk | `crates/squad-protocol/src/config.rs:840-865`, `crates/squad-protocol/src/constants.rs:196-198` |  |
| 0a09150e11c6c749 | true on trunk | `crates/squad-protocol/src/config.rs:870-890`, `crates/squad-protocol/src/constants.rs:200-206` |  |
| f78030c064c2f81a | true on trunk | `crates/squad-protocol/src/config.rs:650-677`, `crates/squad-cli/src/env-help.md:28` |  |
| 193d5461f23340b3 | cannot tell | crates/squad-protocol/src/config.rs:822 confirms path setting; need embedded fallback and directory validation |  |
| 17a0cd8c5263d646 | true on trunk | `crates/squad-protocol/src/config.rs:376-409`, `crates/squad-cli/src/env-help.md:30` |  |
| 5d5475a88d73d185 | true on trunk | `crates/squad-protocol/src/config.rs:926-938` |  |
| 5c3654c21771f5f7 | true on trunk | `crates/squad-protocol/src/config.rs:939-949`, `crates/squad-cli/src/env-help.md:33` |  |
| 8ec1e6ca032ec6d7 | true on trunk | `crates/squad-protocol/src/config.rs:955-966`, `crates/squad-cli/src/env-help.md:35` |  |
| 4e5d50d5a97a72b6 | true on trunk | `crates/squad-protocol/src/constants.rs:24-31`, `crates/squad-cli/src/env-help.md:36` |  |
| a8fb749c5163e60d | true on trunk | `crates/squad-protocol/src/config.rs:922`, `crates/squad-protocol/src/constants.rs:49`, `crates/squad-cli/src/env-help.md:37` |  |
| e840aaf1d6690557 | true on trunk | `crates/squad-protocol/src/config.rs:618-649`, `crates/squad-cli/src/env-help.md:38` |  |
| 866965d6eda3a6b4 | true on trunk | `crates/squad-protocol/src/config.rs:967`, `crates/squad-cli/src/env-help.md:39` |  |
| 1bc8e8428a0a63fd | cannot tell | crates/squad-protocol/src/config.rs:773-785 confirms setting; need template omission and persistence evidence |  |
| 9112d0e28edb561a | true on trunk | `crates/squad-protocol/src/config.rs:417-425`, `crates/squad-protocol/src/config.rs:560-617` |  |
| 7df8f047a0513f36 | true on trunk | `crates/squad-protocol/src/config.rs:493-525`, `crates/squad-protocol/src/config.rs:560-585`, `crates/squad-protocol/src/config.rs:650-677` |  |
| 8a5ae55a08038526 | cannot tell | crates/squad-protocol/src/config.rs:580-649 supports roster validation; need restart and judge context evidence |  |
| 19aaacf90d7c8b74 | cannot tell | crates/squad-protocol/src/parser/parser.rs:952 supports assignment; need restart precedence |  |
| b2a5e82a72b42725 | cannot tell | crates/squad-protocol/src/parser/parser.rs:952 supports assignment; need restart precedence |  |
| 4d07e51b6b07f236 | cannot tell | crates/squad-cli/tests/release.rs:1222 covers restart precedence. Need proof for the settings scope of the other three modes. |  |
| 3165e9b8d2f5b14c | true on trunk | `crates/squad-protocol/src/config.rs:291` |  |
| ea607c897fef3577 | true on trunk | `crates/squad-protocol/src/config.rs:292` |  |
| abe941ca74ec8ca4 | true on trunk | `crates/squad-protocol/src/config.rs:307` |  |
| 2c1802e22fc618ca | true on trunk | `crates/squad-protocol/src/config.rs:308` |  |
| a1fc810306c8d4fa | true on trunk | `crates/squad-protocol/src/config.rs:310` |  |
| 6db5b1d49ea58a09 | true on trunk | `crates/squad-protocol/src/config.rs:316` |  |
| a8816f31edfef599 | true on trunk | `crates/squad-protocol/src/config.rs:321-324` |  |
| 36bffd16634e9b47 | true on trunk | `crates/squad-protocol/src/config.rs:329` |  |
| 5c016bd7bd01f076 | true on trunk | `crates/squad-protocol/src/config.rs:335` |  |
| 5f45885b0e39af39 | true on trunk | `crates/squad-protocol/src/config.rs:337` |  |
| 1621a09352897ca7 | true on trunk | `crates/squad-protocol/src/config.rs:352` |  |
| 21585dc7f61ba024 | true on trunk | `crates/squad-protocol/src/config.rs:349-351` |  |
| 6566d749e0a6d265 | cannot tell | crates/squad-cli/src/export.rs:19 confirms offline export call; need doctor check independence |  |
| 48d3f90ce23358d1 | false | `setup.sh:17-18`, `setup.sh:32-33`, `setup.sh:145` | Install `cargo-nextest` and `cargo-insta` with `--dev-tools`. Runtime-only is the default. |
| 8d39f9daada2cfb6 | true on trunk | `setup.sh:30-36`, `setup.sh:44-60` |  |
| 36312525d38a11e5 | true on trunk | `setup.sh:17`, `setup.sh:32`, `setup.sh:145` |  |
| 9595529f5c70551a | true on trunk | `setup.sh:20`, `setup.sh:35`, `setup.sh:209` |  |
| f471b08a6747f791 | true on trunk | `setup.sh:8-21`, `setup.sh:36` |  |
| db47b7659687b22c | cannot tell | setup.sh:44-60 and crates/squad-core/src/banner/mod.rs:14-17 support sudo and fonts; need complete setup side effects check |  |
| 07d41d2337625f91 | cannot tell | Isolated signature fragment at docs/prd/05-foundations-room-api-and-cli.md:489; need corresponding public method |  |
| 6ebcfee98f99fe8c | false | `crates/squad-protocol/src/parser/types.rs:50-80`, `crates/squad-core/src/room.rs:1118` | Protocol defines export scopes including newer modes. Core renders Markdown and exposes room and offline export. |
| 10783899a1313203 | true on trunk | crates/squad-cli/tests/release.rs:964; crates/squad-core/src/room.rs:1118; crates/squad-core/src/banner/mod.rs:14-17 |  |
| da4e2717bee14e43 | true on trunk | `crates/squad-cli/src/args.rs:11` |  |
| 95ec86b04dcade4e | cannot tell | Need startup output and clear handler evidence; crates/squad-cli/src/args.rs:11 only describes session selection |  |
| 1a2d73efbce0843f | true on trunk | `crates/squad-cli/src/args.rs:55-57`, `crates/squad-protocol/src/config.rs:376-409` |  |
| d5a0b2b0078f8bec | cannot tell | crates/squad-core/src/room.rs:647 and crates/squad-protocol/src/requests.rs:119 show submit and a typed request; need full validation and admission trace |  |
| 8e3970226dc70cff | cannot tell | Need all per-mode projection fields and resume paths |  |
| 184aa1b6e391ad37 | cannot tell | crates/squad-core/src/room.rs:1067 confirms local day; need accounting and reservation projection |  |
| cdaac6eeff0a53be | true on trunk | `crates/squad-protocol/src/parser/errors.rs:240`, `crates/squad-protocol/src/constants.rs:162` |  |
| 32eb890739a176e2 | cannot tell | Need initial paging and older page trigger |  |
| 2bccd2a88ec5f3e0 | cannot tell | Need TUI banner transition and transcript insertion path |  |
| 464b195fcd08a9a8 | cannot tell | Need shared delta schema and TUI merge checks |  |
| 374ed63d507eb899 | cannot tell | crates/squad-core/src/room.rs:717 identifies clear; need TUI reset of all listed state |  |
| dc578865264b9655 | cannot tell | crates/squad-protocol/src/constants.rs:153 confirms byte limit; need all input forms |  |
| 92b898bcc8b22feb | cannot tell | crates/squad-protocol/src/constants.rs:159 confirms limit; need replyTo validation |  |
| 744014f4ab52f5d6 | cannot tell | Need preflight parser validation and all listed output |  |
| 5bac159f077a3117 | cannot tell | Need cancel path and no provider or transcript assertions |  |
| 4c9eb629c3e519e0 | cannot tell | Need stop all fencing for queued work and pending picks |  |
| 941cd014570aa8ba | cannot tell | Need request wire shape and pick validation |  |
| 2313edd5a4f8871f | cannot tell | Need pending pick stop reason and exact spelling |  |
| 1c4f2e4f70bdac49 | true on trunk | `crates/squad-cli/src/args.rs:52-54` |  |
| b18971c764767e83 | true on trunk | `crates/squad-cli/src/args.rs:55-57` |  |
| 3dfd8e908b0fb366 | cannot tell | crates/squad-cli/src/args.rs:58-60 confirms flag and JSON lines; need all three record kinds |  |
| ad3aa05c092c9c9f | true on trunk | `crates/squad-cli/src/args.rs:61-63` |  |
| 026ebb2d0cbbed12 | cannot tell | Need exact help flags in committed help or test |  |
| 83e84b475bb58c9c | cannot tell | crates/squad-cli/src/args.rs:9 defines version; need exact short and long flags in snapshot or test |  |
| 2e714bdb8847bfd0 | cannot tell | crates/squad-cli/src/args.rs:382 and crates/squad-protocol/src/constants.rs:156 confirm flag and limit constant; need sequence resolution |  |
| 47b6ed62c0a326c6 | true on trunk | `crates/squad-cli/src/args.rs:383-385` |  |
| adcf3db315450b38 | true on trunk | `crates/squad-cli/src/args.rs:15-17`, `crates/squad-cli/src/args.rs:715` |  |
| ef8e13e98cdc9bb8 | true on trunk | `crates/squad-cli/src/args.rs:394`, `crates/squad-cli/tests/real_room.rs:115`, `crates/squad-cli/tests/send_no_wait.rs:7` |  |
| fe29a8a77481b64c | cannot tell | Need wait scope and independent failure test |  |
| 603469a89493d102 | cannot tell | Need all four modes' output fields and attribution paths |  |
| bce02c4e38997363 | cannot tell | crates/squad-cli/src/send.rs:334 confirms follow-up submission branch; need TTY and noninteractive admission conditions |  |
| 8a833fd0d8d9c7d9 | cannot tell | crates/squad-cli/src/args.rs:385 confirms flag; need all admission guards and pick behavior |  |
| 1978da8785b23bdf | cannot tell | Need explicit human residual-risk action and coverage for --yes |  |
| 02bcf36f203a0bc4 | true on trunk | `crates/squad-cli/tests/real_room.rs:115`, `crates/squad-cli/tests/send_no_wait.rs:7-30`, `crates/squad-cli/src/send.rs:220` |  |
| e39d5ebddc6b575d | cannot tell | crates/squad-cli/src/args.rs:15-17 confirms JSON flag; need stream and type contract |  |
| 8be350e0b5169bfb | false | `crates/squad-cli/src/export.rs:19`, `crates/squad-core/src/room.rs:965`, `crates/squad-core/src/room.rs:1118` | The CLI calls `squad_core::room::export_offline`. TUI export uses `RoomHandle::export`. |
| 3b302fcc4255f1d9 | cannot tell | Need export assertions for round scores reasons tallies and unscored markers |  |
| 4a8488443d96c5ec | cannot tell | crates/squad-core/tests/census_export.rs:10 covers the report. Need all listed fields and pass boundaries verified. |  |
| be036f57c20fa92c | cannot tell | Need newest-first sort and exact session list format |  |
| ea8ea72dfb9efa75 | cannot tell | Need exit paths for all listed commands |  |
| 62039d71531787d3 | cannot tell | Need doctor lock and catalog fetch checks |  |
| 42cc7e8abeff14a8 | cannot tell | Need configuration diagnostic fields and validation output |  |
| 04a00aaa7f8832fa | cannot tell | crates/squad-cli/src/doctor.rs:71-74 confirms failure wording; need exact success and warning cases |  |
| 5f0a87a0c338b30a | cannot tell | Need doctor --env flag and exact coverage of nonsecret values |  |
| 9679986e46d3a329 | cannot tell | Need bus logger event coverage and schema |  |
| 6dac54527472df46 | cannot tell | Need bus log body filtering and exclusion evidence |  |
| 6df2647494dcd404 | false | `crates/squad-protocol/src/parser/types.rs:50-85`, `crates/squad-protocol/src/parser/parser.rs:952-955` | The shared parser supports additional v1 forms and export scopes. |
| 73fe725189b93704 | true on trunk | `crates/squad-protocol/src/parser/parser.rs:955`, `crates/squad-protocol/src/parser/parser_tests.rs:210`, `crates/squad-core/src/router/mod.rs:907` |  |
| c76228a9637d8bf3 | cannot tell | Need stop all fencing for judging and pending picks |  |
| 612cd38b6a57bd45 | cannot tell | Need named stop parser and contest handler |  |
| 1ce68d0a0ff52618 | cannot tell | Need judge target selection and stopped debate validation |  |
| 8f12f0e1547034fe | cannot tell | Need parser regen target and eligibility validation |  |
| 8b6978437b54d215 | false | `crates/squad-protocol/src/parser/types.rs:50-85` | `/export <scope> [id]` also accepts newer mode scopes including `tune` and `bass_ackwards_prd`. |
| 75b34814feb77140 | true on trunk | `crates/squad-core/src/room.rs:717`, `crates/squad-core/src/router/mod.rs:930-939` |  |
| b0b5b7378c30ff39 | true on trunk | `crates/squad-core/src/router/mod.rs:578-590` |  |
| 954416e070e2e323 | true on trunk | `crates/squad-core/src/router/mod.rs:578-590` |  |
| f8946e6fc74a37d5 | cannot tell | crates/squad-core/tests/e2e_room.rs:229. Need a release implementation or test covering the full behavior around `$ROUNDS`. |  |
| 4eff6b3b92927fa4 | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 738b80a1c32a6c1a | cannot tell | crates/squad-cli/tests/accessibility_scripting.rs:745. Need a release implementation or test covering the full behavior around `$tune`. |  |
| 4a11a77a1332adb3 | cannot tell | crates/squad-cli/tests/accessibility_scripting.rs:745. Need a release implementation or test covering the full behavior around `$tune`. |  |
| 5223a6dd3bc97b6a | cannot tell | crates/squad-cli/tests/accessibility_scripting.rs:745. Need a release implementation or test covering the full behavior around `$tune`. |  |
| 886cec4840fcddb3 | cannot tell | crates/squad-cli/tests/send_commands.rs:13. Need a release implementation or test covering the full behavior around `/help`. |  |
| 2cabed56f926c3cc | cannot tell | crates/squad-agents/src/agents/mod.rs:122. Need a release implementation or test covering the full behavior around `Tune`. |  |
| 5d7c2e3e84dc0f3c | false | `crates/squad-protocol/src/tune.rs:6`, `crates/squad-protocol/src/bass_ackwards_prd.rs:6` | Both protocol modules now set `ENABLED = true`. |
| b2093c8e26befd25 | cannot tell | crates/squad-core/src/orchestrator/crosscheck.rs:532. Need a release implementation or test covering the full behavior around `ContestTransition`. |  |
| 7e2f2bcdcf3a3f29 | cannot tell | crates/squad-agents/src/agents/census.rs:172. Need a release implementation or test covering the full behavior around `attempt limit`. |  |
| 5dd030dce42af13a | true on trunk | `crates/squad-protocol/src/parser/types.rs:480-493`, `crates/squad-protocol/src/parser/types.rs:524-525` |  |
| e96364a294c526dc | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-protocol/tests/contests.rs`. |  |
| a6e0573bcf8b2004 | cannot tell | crates/squad-cli/src/mcp/backend.rs:289. Need a release implementation or test covering the full behavior around `ParsedInput`. |  |
| 7c3af59217a878cc | cannot tell | crates/squad-cli/tests/accessibility_scripting.rs:745. Need a release implementation or test covering the full behavior around `$tune`. |  |
| 350798b029000e70 | cannot tell | crates/squad-agents/src/agents/bass_ackwards_prd.rs:1. Need a release implementation or test covering the full behavior around `bass ackwards prd`. |  |
| a84166e5736c060f | cannot tell | crates/squad-agents/src/accounting.rs:236. Need a release implementation or test covering the full behavior around `ErrorCode`. |  |
| f267e247a9e8c9a9 | cannot tell | crates/squad-protocol/src/parser/new_modes_tests.rs:54. Need a release implementation or test covering the full behavior around `examples.json`. |  |
| 70b4ea7f5e8ff289 | cannot tell | crates/squad-protocol/src/requests.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-protocol/src/requests.rs`. |  |
| 5b98bd02a10ca3c5 | cannot tell | crates/squad-store/src/schema.rs:110. Need a release implementation or test covering the full behavior around `0019 tune.sql`. |  |
| 60b239a5d6692f6b | cannot tell | crates/squad-core/src/router/tune.rs:837. Need a release implementation or test covering the full behavior around `tune.execute`. |  |
| 712a7debf1cb1831 | cannot tell | crates/squad-agents/src/agents/bass_ackwards_prd.rs:1. Need a release implementation or test covering the full behavior around `bass ackwards prd`. |  |
| 78bff7ef537ac57a | cannot tell | crates/squad-core/src/router/executor.rs:1. Need declarations or assertions covering the full claim about `executor.rs`. |  |
| e947e41c67f2db92 | true on trunk | `crates/squad-core/tests/executor_call.rs:121` |  |
| e892ba42c9d070be | true on trunk | `crates/squad-core/src/export/mod.rs:1375-1425` |  |
| 77ad921294587b13 | cannot tell | crates/squad-cli/tests/release.rs:541. Need a release implementation or test covering the full behavior around `crates/squad-core/prompts/manifest.json`. |  |
| 9100bbf3bbdb3a31 | true on trunk | `crates/squad-core/tests/executor_call.rs:41-67` |  |
| 961720f55abc20ad | cannot tell | crates/squad-core/tests/contest_storage.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/contest_storage.rs`. |  |
| 6a182f64094d2823 | cannot tell | crates/squad-core/tests/contest_engine.rs:186. Need a release implementation or test covering the full behavior around `MODES`. |  |
| 8c9e82a4c9001b75 | cannot tell | crates/squad-agents/src/agents/mod.rs:707. Need a release implementation or test covering the full behavior around `TUNE`. |  |
| 29274e8ef480dd4c | cannot tell | crates/squad-cli/src/output.rs:750. Need a release implementation or test covering the full behavior around `export.ready`. |  |
| 1487b39328e86dd3 | cannot tell | crates/squad-cli/tests/send_commands.rs:13. Need a release implementation or test covering the full behavior around `/help`. |  |
| 479a965daee59ad9 | cannot tell | Need a release implementation or test covering the full behavior around `squad-protocol/tests/contests.rs`. |  |
| 3b719e69c5dc6bd6 | cannot tell | crates/squad-store/tests/mode_migrations.rs:1. Need a release implementation or test covering the full behavior around `squad-store/tests/mode migrations.rs`. |  |
| 358045f45fc13fef | true on trunk | `crates/squad-core/tests/executor_call.rs:41-67`, `crates/squad-core/tests/executor_call.rs:121` |  |
| 3686dff4241dfd41 | cannot tell | crates/squad-cli/tests/output.rs:284-309 asserts the saved path and exact export.ready record. Need the unchanged MCP discovery evidence. |  |
| c3e2459d0051983c | cannot tell | crates/squad-core/src/export/mod.rs:1144. Need a release implementation or test covering the full behavior around `TuneSetup`. |  |
| 4ee698aeb4c3788d | cannot tell | crates/squad-store/migrations/0019_tune.sql:1. Need a release implementation or test covering the full behavior around `crates/squad-store/migrations/0019_tune.sql`. |  |
| 38964885181e6a6f | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-protocol/tests/tune.rs`. |  |
| c922f182c14ed558 | cannot tell | crates/squad-core/tests/tune_workflows.rs:545. Need a release implementation or test covering the full behavior around `BUILDING CASES`. |  |
| cca4087fa992c37a | cannot tell | crates/squad-core/tests/forge_workflows.rs:416. Need a release implementation or test covering the full behavior around `Lmax`. |  |
| beed4e77f68ee76f | cannot tell | crates/squad-core/tests/forge_workflows.rs:416. Need a release implementation or test covering the full behavior around `Lmax`. |  |
| 8c6b38cd26b9a661 | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-core/src/router/tune.rs`. |  |
| 72f86a4607e94aa3 | cannot tell | crates/squad-core/src/orchestrator/tune.rs:155. Need a release implementation or test covering the full behavior around `TuneDigest`. |  |
| dd6c7fe7d45205ad | cannot tell | crates/squad-core/src/router/bounds.rs:1. Need a release implementation or test covering the full behavior around `router/bounds.rs`. |  |
| 2b20ad8ac180cada | cannot tell | crates/squad-core/src/prompts/embedded.rs:12. Need a release implementation or test covering the full behavior around `tune.cases.md`. |  |
| 5129391a6e6c2586 | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-core/src/export/tune.rs`. |  |
| 6b785298e7667c93 | cannot tell | crates/squad-agents/src/agents/mod.rs:707. Need a release implementation or test covering the full behavior around `TUNE`. |  |
| 6f621427a0e0ca2d | cannot tell | crates/squad-core/tests/tune_workflows.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/tune_workflows.rs`. |  |
| e3f213a71b097f98 | cannot tell | crates/squad-core/tests/tune_tallies.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/tune_tallies.rs`. |  |
| 224dbcdeb001b937 | cannot tell | Need a release implementation or test covering the full behavior around `docs/modes/tune.md`. |  |
| 05a85cab6a5b7115 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 2d60af77af0d642d | cannot tell | docs/modes/tune.md:50; docs/modes/tune.md:67. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 5999883113c9c016 | cannot tell | crates/squad-cli/tests/stage_admission.rs:849. Need a release implementation or test covering the full behavior around `BassAckwardsPrdSetup`. |  |
| f4b94714e8c4d584 | cannot tell | crates/squad-store/migrations/0020_bass_ackwards_prd.sql:1. Need a release implementation or test covering the full behavior around `crates/squad-store/migrations/0020_bass_ackwards_prd.sql`. |  |
| c718a4644371036f | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-protocol/tests/bass_ackwards_prd.rs`. |  |
| 16228add5d19d697 | cannot tell | crates/squad-tui/tests/chain_d.rs:101. Need a release implementation or test covering the full behavior around `DEFINING DONE`. |  |
| 67ecd8a0c62e9ef8 | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-core/src/orchestrator/bass_ackwards_prd.rs`. |  |
| aa1e4dce6a5af806 | cannot tell | crates/squad-cli/src/mcp/backend/modes.rs:21. Need a release implementation or test covering the full behavior around `REVISING`. |  |
| 627f40936d4abbf2 | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-core/src/export/bass_ackwards_prd.rs`. |  |
| f5ec252890be2ebe | cannot tell | crates/squad-cli/tests/accessibility_scripting.rs:645. Need a release implementation or test covering the full behavior around `AWAITING HUMAN`. |  |
| 80e8d1be7a196ce0 | cannot tell | crates/squad-core/src/export/mod.rs:1375. Need a release implementation or test covering the full behavior around `export dir`. |  |
| c3860692f61d6e7d | cannot tell | crates/squad-core/src/router/bounds.rs:1. Need a release implementation or test covering the full behavior around `router/bounds.rs`. |  |
| 1dd272591aacd710 | cannot tell | crates/squad-core/src/prompts/embedded.rs:18. Need a release implementation or test covering the full behavior around `bass ackwards prd.done.md`. |  |
| 39c2c869310e2c4f | cannot tell | Need a release implementation or test covering the full behavior around `crates/squad-core/src/export/bass_ackwards_prd.rs`. |  |
| db3cebd002c7bcbd | cannot tell | crates/squad-core/src/banner/mod.rs:63. Need a release implementation or test covering the full behavior around `BASS ACKWARDS`. |  |
| c2e33a9bbf332cd2 | cannot tell | crates/squad-core/tests/bass_ackwards_prd_workflows.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/bass_ackwards_prd_workflows.rs`. |  |
| 58f564da67399df6 | cannot tell | crates/squad-core/tests/bass_ackwards_prd_tallies.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/bass_ackwards_prd_tallies.rs`. |  |
| 6657075e94b87c33 | cannot tell | Need a release implementation or test covering the full behavior around `docs/modes/bass_ackwards_prd.md`. |  |
| 99a8db9c483dfa00 | cannot tell | docs/modes/bass_ackwards_prd.md:47; docs/modes/bass_ackwards_prd.md:55. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 077c74c1300de4a8 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 1104293cdb9164eb | cannot tell | crates/squad-agents/src/agents/negative_nancy.rs:119. Need a release implementation or test covering the full behavior around `/stop`. |  |
| 19d1f5b968bd0c3c | cannot tell | crates/squad-core/tests/isolation.rs:298. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/isolation.rs`. |  |
| 3ca033b642f54475 | cannot tell | crates/squad-core/tests/mode_recovery.rs:945. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/mode_recovery.rs`. |  |
| 555409a9ed312b0c | cannot tell | crates/squad-core/tests/new_mode_counts.rs:1. Need a release implementation or test covering the full behavior around `crates/squad-core/tests/new_mode_counts.rs`. |  |
| 31525964db2732e4 | cannot tell | crates/squad-cli/src/output.rs:750. Need a release implementation or test covering the full behavior around `export.ready`. |  |
| 67f154c0cbf02b49 | cannot tell | crates/squad-cli/src/args.rs:878. Need a release implementation or test covering the full behavior around `docs/modes/tune.md`. |  |
| d71fa82866beda8a | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| c991ad28ab704e71 | cannot tell | crates/squad-core/tests/new_mode_counts.rs:1. Need a release implementation or test covering the full behavior around `new mode counts.rs`. |  |
| d31e1fef51670161 | cannot tell | docs/costs.md:211. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 5819264126273bfc | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:26; docs/costs.md:215. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| fa16953ae1bd58f8 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:27; docs/modes/bass_ackwards_prd.md:126. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| a8fd85d1770a99e3 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| b73683a471b90cf4 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 196eb1e1ab47e794 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| ed1805c540828d70 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 902fb3c975bc0d33 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 5ba8842af8f0f08e | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 726f9ccc735d7236 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| fbc3470983a1a207 | cannot tell | docs/costs.md:199; docs/modes/decide.md:39. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 951409d602fe9e44 | cannot tell | docs/costs.md:199; docs/live-smoke-2026-11-26-v0.2.0.md:48. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 718dbc72c3f6b388 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| c61e2c70dec659dc | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| c636c47b516e815f | cannot tell | docs/costs.md:198; docs/live-smoke-2026-11-26-v0.2.0.md:49. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 4f71af889e927abf | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 04b4eddac8d67599 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 990f6ea3f4e72095 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:20; docs/modes/rank.md:53. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| af45f947dcb1ccf2 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:81. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 0a76a27cf0ead346 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 8fc8af3b5f3b9281 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:25; docs/live-smoke-2026-11-26-v0.2.0.md:62. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| de9cd066628c7005 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| e561536c2df18122 | cannot tell | docs/performance.md:135; docs/performance.md:136. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| ea216c516d0b1476 | cannot tell | docs/performance.md:93; docs/performance.md:94. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 5dd9e12d1329477e | true on trunk | `docs/performance.md:94` |  |
| 2b607e1e0714d514 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 06525d4ebc0a7180 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:28; docs/prd/milestones/M8-new-modes.md:236. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| a069fc7cadd272c3 | cannot tell | docs/costs.md:225; docs/live-smoke-2026-11-26-v0.2.0.md:99. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 8e49a726e3a99217 | cannot tell | docs/costs.md:164; docs/live-smoke-2026-11-26-v0.2.0.md:28. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 573015922becddf5 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:82. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 680f18516050239f | cannot tell | docs/costs.md:200; docs/modes/debug.md:79. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| f58ee6452d3325a9 | cannot tell | docs/costs.md:200; docs/modes/debug.md:79. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| c65dca24dc188beb | cannot tell | docs/costs.md:200; docs/live-smoke-2026-11-27-debug.md:7. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 318947a0609080d1 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| be469e570612c35c | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 051f87c80f6aa914 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| bb9ca3e8429e9dbb | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| cac987361099d335 | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:29; docs/live-smoke-2026-11-27-debug.md:44. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 10e12aa8445a7bec | cannot tell | docs/live-smoke-2026-11-26-v0.2.0.md:82. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| ab7b29de45970df1 | true on trunk | docs/costs.md:136-141 |  |
| 08307009c4d3e4fd | true on trunk | docs/costs.md:136-141 |  |
| a0c43a95223dec50 | true on trunk | docs/costs.md:136-143 |  |
| 3ea16714857df7c3 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:157` |  |
| 9f5b8d3add377761 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:159` |  |
| 6d6add9489202204 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:160` |  |
| 8dcec8cf985c4161 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:161` |  |
| 1466b6027aac3096 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:158` |  |
| 5640b9079ae3d9ff | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:162` |  |
| f7b02e74b6fec2a2 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:163` |  |
| e070dd2de0759bde | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:156` |  |
| f70b10b35189bc35 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:164` |  |
| 9c001f9880fdbe20 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:165` |  |
| 00f960a25b3ee7a6 | true on trunk | `docs/costs.md:136-143`, `docs/costs.md:166` |  |
| 22bfb8ef0a64e952 | cannot tell | docs/costs.md:136-165 supports both settled charges. Need offline export receipts for every room. |  |
| b6d7d58a3bf68e25 | true on trunk | `docs/costs.md:175-182`, `docs/live-smoke-2026-11-27-v0.2.0.md:46-48` |  |
| 77d744f5ddec3755 | true on trunk | docs/costs.md:175-177; docs/live-smoke-2026-11-27-v0.2.0.md:46-49 |  |
| 5f32a2b36d98b6cf | true on trunk | `docs/costs.md:175-182` |  |
| d9db059a542f54c0 | true on trunk | `docs/costs.md:175-182` |  |
| a8a74f3419bd8462 | true on trunk | `docs/costs.md:175-177`, `docs/costs.md:184-188` |  |
| d9202c9f2f18db01 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 444571fa7a37d784 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 379f50fc71cafc12 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| ff233b05a8143101 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 6ad002fac3dd8ad3 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 9dc7662fd3914f9f | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 6f7f8899802197fa | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 895604d1a3990918 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| e61b6b2a53eb246d | cannot tell | crates/squad-tui/src/app.rs:1. Need declarations or assertions covering the full claim about `app.rs`. |  |
| 09aa69fc6ea704bc | cannot tell | Need declarations or assertions covering the full claim about `mod.rs`. |  |
| ce172d60c12a0794 | cannot tell | docs/e2e/tui-slice-c-results.json:12-24 records duration, exit code and candidate hashes. Need evidence covering all listed assertions and fixture conditions. |  |
| a773e4d2ff371722 | cannot tell | docs/e2e/tui-slice-c-results.json:1. Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 9922f8540123f254 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 68a3f1f8a22fd33b | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| b5528340c8d39232 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 8ca52f7232bc7cec | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 7ab7cc7e9da352a8 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 9ec8e104e6ef7c63 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 798e5155a5b3e381 | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 299e98cd8a540cef | cannot tell | Need a run receipt tying the full setup and reported result to the tested revision. |  |
| 5e92471b8e910dd1 | true on trunk | `scripts/review-kit/pin.json:3-4` |  |
| fa8ce88025776db1 | true on trunk | `scripts/review-kit/drive.py:51-56`, `scripts/review-kit/drive.py:284-287` |  |
| 2ee2caaa608ecbf7 | true on trunk | scripts/review-kit/drive.py:279-283; scripts/review-kit/drive.py:316-322 |  |
| ffc222a6a296ef1d | true on trunk | scripts/review-kit/drive.sh:12; scripts/review-kit/drive.py:40-59 |  |
| 3f0e2b66540ecd33 | cannot tell | crates/squad-cli/tests/accessibility_scripting.rs:898. Need a release implementation or test covering the full behavior around `--env-file /dev/null`. |  |
| 9c30d4f194ee83af | true on trunk | `scripts/review-kit/drive.py:300` |  |
| 427d268d22b7d31f | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 101fa80adc57424a | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 6bbbbd1693da0d2e | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 1df483df37de4f2b | true on trunk | `scripts/review-kit/drive.py:316-322` |  |
| 7347417bd9a30253 | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 86881c01132cf436 | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 9d58b5e0780e4642 | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| 8fde7d6165517486 | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| a2df9913424f73c7 | true on trunk | `scripts/review-kit/drive.py:283`, `scripts/review-kit/drive.py:323` |  |
| 1278776260052b65 | cannot tell | Need declarations or assertions covering the full claim about `walkthrough.md`. |  |
| 42981b6f2047ad64 | cannot tell | Table header with no independently testable behavior. |  |
| 91d2cee5c31eba8c | cannot tell | crates/squad-tui/tests/help_coverage.rs:3308. Need a release implementation or test covering the full behavior around `app.rs`. |  |
| c3ca0f608447a140 | cannot tell | Need implementation or recorded results establishing the complete claimed behavior. |  |
| d0bc99a53b9ce8e0 | cannot tell | crates/squad-agents/tests/agents_context.rs:98. Need a release implementation or test covering the full behavior around `.tlf`. |  |
| 129e6a6207bdda02 | cannot tell | crates/squad-tui/src/fx/caps.rs:139. Need a release implementation or test covering the full behavior around `TMUX`. |  |
| b2cae59dcc918289 | cannot tell | Need declarations or assertions covering the full claim about `README.md`. |  |
