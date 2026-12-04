| id | true on trunk / false / branch-only / cannot tell | evidence file:line | corrected wording if false |
| --- | --- | --- | --- |
| e9e27379a4ed31c7 | true on trunk | crates/squad-protocol/src/requests.rs:341; crates/squad-protocol/src/requests.rs:430; crates/squad-protocol/src/parser/parser.rs:880 |  |
| 1791a3148abc2f11 | true on trunk | crates/squad-protocol/src/parser/types.rs:398; crates/squad-protocol/src/constants.rs:16; crates/squad-protocol/src/constants.rs:25; crates/squad-protocol/src/parser/parser.rs:19; crates/squad-protocol/src/parser/parser.rs:590 |  |
| b88e699440b13de9 | true on trunk | crates/squad-protocol/src/errors.rs:5; crates/squad-protocol/tests/identities.rs:48 |  |
| f9e0f9807bc699a1 | true on trunk | crates/squad-protocol/tests/envelopes.rs:66; crates/squad-protocol/tests/envelopes.rs:42 |  |
| 4761cca0be310e31 | true on trunk | crates/squad-protocol/src/envelopes.rs:342; crates/squad-protocol/src/envelopes.rs:1168; crates/squad-protocol/src/verdict.rs:15; crates/squad-protocol/src/debate.rs:300 |  |
| 5e8145f2c7a63324 | true on trunk | crates/squad-protocol/tests/envelopes.rs:92; crates/squad-protocol/tests/envelopes.rs:6 |  |
| 5d85ca4464dde5a8 | true on trunk | crates/squad-protocol/src/debate.rs:169; crates/squad-protocol/src/debate.rs:191; crates/squad-protocol/src/debate.rs:233; crates/squad-protocol/src/debate.rs:284; crates/squad-protocol/src/debate.rs:300 |  |
| 0df3816daa817c84 | true on trunk | crates/squad-protocol/src/debate.rs:9; crates/squad-protocol/src/debate.rs:18; crates/squad-protocol/src/parser/parser.rs:730 |  |
| c93f702c652be5e7 | true on trunk | crates/squad-protocol/src/debate.rs:300; crates/squad-protocol/src/debate.rs:322; crates/squad-protocol/src/verdict.rs:102 |  |
| 933e759e9b9b8ced | true on trunk | crates/squad-protocol/src/verdict.rs:54; crates/squad-protocol/src/verdict.rs:62; crates/squad-protocol/src/verdict.rs:133; crates/squad-protocol/src/validation.rs:1 |  |
| 00c5fd4ed5191b66 | true on trunk | crates/squad-protocol/src/verdict.rs:15; crates/squad-protocol/src/verdict.rs:29; crates/squad-protocol/src/verdict.rs:40 |  |
| 8d4d59cda803caaf | true on trunk | crates/squad-protocol/src/verdict.rs:62; crates/squad-protocol/src/verdict.rs:133; crates/squad-protocol/tests/verdict.rs:13; crates/squad-protocol/tests/verdict.rs:49 |  |
| f6b720c55b1f7395 | true on trunk | crates/squad-protocol/src/work.rs:177; crates/squad-protocol/src/cursor.rs:4; crates/squad-protocol/src/cursor.rs:16 |  |
| ab33abd858b74c78 | true on trunk | crates/squad-protocol/tests/identities.rs:6; crates/squad-protocol/tests/identities.rs:27 |  |
| 01e5a8956e11d4bd | cannot tell | crates/squad-store/tests/no_panics.rs:65; The named ordering test file is absent. The cited corruption test does not establish all three assertions. |  |
| 9fe0acc5a2de81bf | true on trunk | crates/squad-protocol/tests/work.rs:9; crates/squad-protocol/tests/work.rs:79 |  |
| 359ec388b2fd540b | true on trunk | crates/squad-protocol/src/work.rs:211; crates/squad-protocol/src/work.rs:746; crates/squad-protocol/tests/work.rs:35; crates/squad-protocol/src/constants.rs:64 |  |
| 195922bd9e8a657b | true on trunk | crates/squad-protocol/src/constants.rs:61; crates/squad-protocol/src/constants.rs:67; crates/squad-protocol/src/constants.rs:180; crates/squad-protocol/src/constants.rs:186 |  |
| a4b9ea93a7416dda | true on trunk | crates/squad-protocol/src/capabilities.rs:239; crates/squad-protocol/src/capabilities.rs:251; crates/squad-core/src/runtime/contexts.rs:6; crates/squad-core/src/runtime/contexts.rs:36 |  |
| 8f9dac00ad8aba9d | false | crates/squad-store/src/schema.rs:15; crates/squad-store/migrations/0001_initial.sql:306; crates/squad-store/migrations/0001_initial.sql:324; crates/squad-store/migrations/0026_judge_replacements.sql:4 | The SQL migrations define round scores, judge work, and the debate-round work index. |
| 71b3947476caa120 | cannot tell | crates/squad-store/src/schema.rs:15; crates/squad-store/src/models.rs:4; Roster persistence is present. The stated cache and provenance contracts across the two named files need separate evidence. |  |
| f3d91c3ff4940e70 | true on trunk | crates/squad-agents/tests/isolation.rs:2 |  |
| 66da968ec908bde2 | true on trunk | crates/squad-protocol/src/capabilities.rs:233; crates/squad-store/tests/readers.rs:425 |  |
| 8ed6181071c2a29d | cannot tell | crates/squad-store/tests/schema.rs:77; crates/squad-store/tests/schema.rs:144; crates/squad-store/tests/schema.rs:182; crates/squad-store/tests/schema.rs:197; crates/squad-protocol/tests/work.rs:35; These tests cover schema constraints and token ceilings. Monetary conversion in the named tests is unverified. |  |
| c214b9e137a62386 | true on trunk | crates/squad-protocol/src/errors.rs:5; crates/squad-protocol/src/requests.rs:341; crates/squad-protocol/src/envelopes.rs:429; crates/squad-protocol/src/parser/types.rs:398 |  |
| a48d42bdf7e9f0ff | true on trunk | crates/squad-protocol/src/parser/lexer.rs:23 |  |
| 8e6e24ff5c899479 | true on trunk | crates/squad-protocol/src/parser/lexer_tests.rs:9; crates/squad-protocol/src/parser/lexer_tests.rs:116 |  |
| 4cfc103485b8f51f | true on trunk | crates/squad-protocol/src/parser/lexer_tests.rs:83 |  |
| b59680ea69e1bba3 | true on trunk | crates/squad-protocol/src/parser/types.rs:188; crates/squad-protocol/src/parser/types.rs:388 |  |
| 507c8e5887f76e96 | true on trunk | crates/squad-protocol/src/parser/errors.rs:193; crates/squad-protocol/src/parser/errors.rs:274; crates/squad-protocol/src/parser/errors.rs:386 |  |
| d066e87c98b4cbc0 | true on trunk | crates/squad-protocol/src/parser/parser.rs:40; crates/squad-protocol/src/parser/parser.rs:150; crates/squad-protocol/src/parser/parser.rs:300 |  |
| 3ded8bea35a5130a | true on trunk | crates/squad-protocol/src/parser/parser.rs:529 |  |
| aa08f96cd6db45fa | true on trunk | crates/squad-protocol/src/parser/parser.rs:19; crates/squad-protocol/src/parser/parser.rs:40; crates/squad-protocol/src/parser/parser.rs:590 |  |
| 5a796a2aa0d89daa | true on trunk | crates/squad-protocol/src/parser/parser.rs:500; crates/squad-protocol/src/parser/validate_context_tests.rs:58 |  |
| 409be60e032005c0 | true on trunk | crates/squad-protocol/src/parser/parser.rs:713; crates/squad-protocol/src/parser/parser.rs:730; crates/squad-protocol/src/parser/parser.rs:946; crates/squad-protocol/src/parser/parser.rs:947 |  |
| 0edcf6369ceacbb6 | true on trunk | crates/squad-protocol/src/parser/parser_tests.rs:125; crates/squad-protocol/src/parser/parser_tests.rs:175; crates/squad-protocol/src/parser/parser_tests.rs:275 |  |
| 82979f7dfcd1cf35 | true on trunk | crates/squad-protocol/src/parser/validate_context.rs:17; crates/squad-protocol/src/parser/validate_context.rs:42; crates/squad-protocol/src/parser/validate_context.rs:53; crates/squad-protocol/src/parser/context.rs:141 |  |
| b24960abd8e3f8b5 | true on trunk | crates/squad-protocol/src/parser/validate_context_tests.rs:12 |  |
| 80d30d0f4a9c90e2 | true on trunk | crates/squad-protocol/src/parser/validate_context_tests.rs:58 |  |
| 8eff53e3b56e60ff | cannot tell | crates/squad-protocol/src/parser/validate_context_tests.rs:217; Active-kind fixtures are present. An independent busy-member admission case in this file is unverified. |  |
| b086597f40429c35 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:178; crates/squad-protocol/src/parser/parser_tests.rs:202; crates/squad-protocol/src/parser/parser_tests.rs:210; crates/squad-protocol/src/parser/parser_tests.rs:232; crates/squad-protocol/src/constants.rs:16; Byte limit, variable range and slash cases are present. The default and attachment-limit assertions in this test file need confirmation. |  |
| 4b6fde7400a99fac | true on trunk | crates/squad-protocol/src/parser/parser_tests.rs:447; crates/squad-protocol/src/parser/mod.rs:15; crates/squad-protocol/src/parser/context.rs:141 |  |
| 3425d89729cb02f5 | true on trunk | crates/squad-protocol/src/parser/round_trip_tests.rs:358; crates/squad-protocol/src/parser/round_trip_tests.rs:369 |  |
| df97a2d3378ba3c2 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:125; crates/squad-protocol/src/parser/parser_tests.rs:158; crates/squad-protocol/src/parser/parser_tests.rs:175; The example snapshot covers serialized ASTs. Exhaustive variant and plain Result success/error coverage is unverified. |  |
| d95402d86448116a | cannot tell | crates/squad-protocol/src/parser/lexer_tests.rs:116; Unicode and token removal checks are present. Whole-input metadata-error coverage in this file is unverified. |  |
| 3e4026cb4b85a869 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:178; crates/squad-protocol/src/parser/parser_tests.rs:210; crates/squad-protocol/src/parser/parser_tests.rs:218; Range and final update ordering are asserted. Default, expansion, and atomic-rejection coverage needs separate assertions. |  |
| 5e4ff89d0ddfb696 | true on trunk | crates/squad-protocol/src/parser/parser_tests.rs:363 |  |
| 896f3807d9b1e986 | cannot tell | crates/squad-protocol/src/parser/validate_context_tests.rs:93; crates/squad-protocol/src/parser/validate_context_tests.rs:116; crates/squad-protocol/src/parser/validate_context_tests.rs:123; Source tests cover stale and unsuitable quotes and prior replies. Coverage of restricted griller lists is unverified. |  |
| 6bf762f15a15a2ae | true on trunk | crates/squad-protocol/src/parser/validate_context_tests.rs:163; crates/squad-protocol/src/parser/validate_context_tests.rs:180; crates/squad-protocol/src/parser/validate_context_tests.rs:187; crates/squad-protocol/src/parser/validate_context_tests.rs:192 |  |
| 38c51f05fc0f1f57 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:447; crates/squad-protocol/src/parser/validate_context_tests.rs:197; Ordinary pending-pick routing is asserted. Full protected, quoted, and expanded input coverage in parser_tests.rs is unverified. |  |
| 6583f1acd29373b8 | true on trunk | crates/squad-protocol/src/parser/validate_context_tests.rs:298; crates/squad-protocol/src/parser/errors.rs:481 |  |
| fbca31edb52b4acf | true on trunk | crates/squad-protocol/src/parser/types.rs:188; crates/squad-protocol/src/parser/types.rs:398; crates/squad-protocol/src/parser/parser.rs:880 |  |
| f17634a5f1e6b242 | true on trunk | crates/squad-protocol/src/parser/parser.rs:159; crates/squad-protocol/src/parser/parser.rs:372 |  |
| 9260c8653c4df788 | true on trunk | crates/squad-protocol/src/parser/parser.rs:320; crates/squad-protocol/src/parser/validate_context.rs:53; crates/squad-protocol/src/parser/validate_context.rs:93 |  |
| 4cda4b4bd47e37ae | true on trunk | crates/squad-protocol/src/parser/parser.rs:300; crates/squad-protocol/src/parser/parser.rs:363 |  |
| 7ed7c2d4301202c2 | true on trunk | crates/squad-protocol/src/parser/types.rs:124; crates/squad-protocol/src/parser/validate_context.rs:61; crates/squad-protocol/src/requests.rs:430 |  |
| fa8dfe5c4a6199ab | true on trunk | crates/squad-protocol/src/parser/errors.rs:193; crates/squad-protocol/src/parser/errors.rs:274; crates/squad-protocol/src/parser/errors.rs:386; crates/squad-protocol/src/parser/errors.rs:481 |  |
| 0427faea3f984f07 | true on trunk | crates/squad-protocol/src/parser/parser.rs:713; crates/squad-protocol/src/parser/parser.rs:730; crates/squad-protocol/src/parser/parser.rs:880; crates/squad-protocol/src/parser/parser.rs:949 |  |
| 98d33368c2e43dd9 | true on trunk | crates/squad-protocol/src/parser/round_trip_tests.rs:230; crates/squad-protocol/src/parser/round_trip_tests.rs:358; crates/squad-protocol/src/parser/round_trip_tests.rs:369 |  |
| 5fa8dc3188f94626 | true on trunk | crates/squad-protocol/src/parser/types.rs:106; crates/squad-protocol/src/parser/types.rs:118; crates/squad-protocol/src/parser/types.rs:188; crates/squad-protocol/src/parser/parser.rs:403; crates/squad-protocol/src/parser/parser.rs:480 |  |
| 893077d3d6ca5f01 | true on trunk | crates/squad-protocol/src/parser/types.rs:398; crates/squad-protocol/src/parser/types.rs:410; crates/squad-protocol/src/parser/parser.rs:19; crates/squad-protocol/src/parser/parser.rs:47; crates/squad-protocol/src/parser/parser_tests.rs:210 |  |
| 72e717b8272836d2 | true on trunk | crates/squad-protocol/src/parser/parser.rs:403; crates/squad-protocol/src/parser/validate_context.rs:45; crates/squad-protocol/src/parser/validate_context.rs:53; crates/squad-protocol/src/parser/validate_context.rs:93 |  |
| c1227e33627b3149 | true on trunk | crates/squad-protocol/src/parser/parser.rs:403; crates/squad-protocol/src/parser/parser.rs:440; crates/squad-protocol/src/parser/parser_tests.rs:401 |  |
| 46a568e2cfe4f06c | true on trunk | crates/squad-protocol/src/parser/parser.rs:455; crates/squad-protocol/src/parser/validate_context.rs:24; crates/squad-protocol/src/parser/validate_context.rs:140 |  |
| 6ec45415b02802ef | true on trunk | crates/squad-protocol/src/parser/parser.rs:480 |  |
| a9db79b9664cc68a | cannot tell | crates/squad-protocol/src/parser/errors.rs:193; crates/squad-protocol/src/parser/errors.rs:274; crates/squad-protocol/src/parser/errors.rs:386; Canonical enum mappings and templates are present. Completeness against every new specified literal is unverified. |  |
| bb80e26aec6a9369 | true on trunk | crates/squad-protocol/src/parser/types.rs:398; crates/squad-protocol/src/parser/parser.rs:159; crates/squad-protocol/src/parser/parser.rs:730; crates/squad-protocol/src/parser/parser.rs:880; crates/squad-protocol/src/parser/parser.rs:949 |  |
| 6feb918690664925 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:125; crates/squad-protocol/src/parser/parser_tests.rs:175; crates/squad-protocol/src/parser/validate_context_tests.rs:217; The examples are snapshotted and context cases asserted. Exhaustive coverage of the stated matrix is unverified. |  |
| 49847c6dddc2fc28 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:178; crates/squad-protocol/src/parser/parser_tests.rs:210; crates/squad-protocol/src/parser/parser_tests.rs:218; crates/squad-protocol/src/parser/types.rs:410; Range endpoints, invalid decimals and update order are asserted. Defaults and atomic rejection are not established by those assertions. |  |
| 0948e671e92edd36 | true on trunk | crates/squad-protocol/src/parser/validate_context_tests.rs:93; crates/squad-protocol/src/parser/validate_context_tests.rs:116; crates/squad-protocol/src/parser/validate_context_tests.rs:140 |  |
| 98ac88d819d92164 | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:401; crates/squad-protocol/src/parser/lexer_tests.rs:9; Separator and protected-input tests exist. Coverage of literal syntax inside resolved sources is unverified. |  |
| e89981c27e4b10dd | cannot tell | crates/squad-protocol/src/parser/parser_tests.rs:363; crates/squad-protocol/src/parser/validate_context_tests.rs:217; The two modules cover decision boundaries and active kinds. Coverage of every listed combination is unverified. |  |
| 14b472e9263dfba9 | true on trunk | crates/squad-protocol/src/parser/round_trip_tests.rs:230; crates/squad-protocol/src/parser/round_trip_tests.rs:358; crates/squad-protocol/src/parser/round_trip_tests.rs:369 |  |
| 1d947962eb16b77c | true on trunk | crates/squad-core/src/router/authorization.rs:6; crates/squad-core/src/router/authorization.rs:33 |  |
| 68fb65de24370d26 | true on trunk | crates/squad-core/tests/router_validation.rs:91; crates/squad-core/tests/router_validation.rs:229; crates/squad-core/tests/router_validation.rs:255 |  |
| 0f06d0590e90ee7a | true on trunk | crates/squad-core/src/router/references.rs:4; crates/squad-core/src/router/references.rs:75 |  |
| 7c668cd5d38b197c | false | crates/squad-core/tests/router_store.rs:694 | Router tests freeze explicit @all recipients and exclusions for supported roster sizes in router_store.rs. |
| d54995d45675a4ae | false | crates/squad-core/tests/router_debates.rs:121; crates/squad-core/tests/router_debates.rs:233; crates/squad-core/tests/router_store.rs:648 | The router_debates.rs and router_store.rs tests cover direct debate, standalone judge, and question collection work allocation. |
| e95d0f53b58764f0 | true on trunk | crates/squad-core/src/router/variables.rs:4; crates/squad-core/tests/router_store.rs:104 |  |
| 70fb8b31e7a386a5 | true on trunk | crates/squad-core/src/router/authorization.rs:33 |  |
| bea5c96f4b699835 | false | crates/squad-core/src/router/references.rs:4; crates/squad-core/tests/router_validation.rs:156; crates/squad-core/tests/router_debates.rs:602 | Reference rejection and round-score privacy are covered by router_validation.rs and router_debates.rs. |
| 2f05d33fc637bd9f | cannot tell | crates/squad-core/tests/router_validation.rs:91; This checks contest shape errors. The complete set of conflicts, picks, insufficient answers and daily-max strings in the named file is unverified. |  |
| 1c0b06e31d2cc359 | true on trunk | crates/squad-store/src/commit.rs:38; crates/squad-store/src/commit.rs:84; crates/squad-core/tests/router_store.rs:104; crates/squad-core/tests/router_store.rs:178 |  |
| c5ede715683769ce | false | crates/squad-core/tests/router_store.rs:60 | router_store.rs tests commit groups and retry receipts before mutable resolution. |
| eb2082baafe6224e | false | crates/squad-core/tests/router_store.rs:732 | router_store.rs tests deliberate quote sharing and frozen visibility. |
| e1e38993112a43d6 | true on trunk | crates/squad-store/src/history.rs:101; crates/squad-store/src/history.rs:105; crates/squad-core/tests/router_store.rs:578 |  |
| a4a4926d3d6f6086 | false | crates/squad-core/tests/router_store.rs:648 | router_store.rs tests independent recipient admission. |
| d06e2bd2138d3ba2 | true on trunk | crates/squad-store/src/round_scores.rs:52; crates/squad-core/tests/router_debates.rs:602; crates/squad-core/tests/router_debates.rs:943; crates/squad-core/tests/router_debates.rs:1222 |  |
| 0b43a42190afc6fa | false | crates/squad-core/tests/router_debates.rs:602; crates/squad-core/tests/router_debates.rs:943; crates/squad-core/tests/router_debates.rs:1222 | router_debates.rs covers out-of-order scores, unscored rounds, tally arithmetic and rollback. |
| a506336a9883827d | false | crates/squad-core/tests/router_debates.rs:602 | router_debates.rs tests that round scores stay private until the verdict delivers tallies. |
| f933bb7723b0001a | true on trunk | crates/squad-core/src/bus/in_process.rs:30; crates/squad-core/src/bus/in_process.rs:119; crates/squad-core/src/bus/in_process.rs:137; crates/squad-core/src/bus/in_process.rs:152; crates/squad-protocol/src/constants.rs:180; crates/squad-protocol/src/constants.rs:183; crates/squad-protocol/src/constants.rs:186 |  |
| f177a85af32da837 | true on trunk | crates/squad-core/src/router/ephemeral.rs:4; crates/squad-core/src/router/ephemeral.rs:9 |  |
| 431f3035c96b2424 | false | crates/squad-core/tests/router_debates.rs:1576 | router_debates.rs tests duplicate chunks and obsolete or foreign streaming attempts. |
| dddbc0ef93da8648 | true on trunk | crates/squad-store/src/work.rs:232; crates/squad-store/src/work.rs:317 |  |
| 7d2b75f45f202529 | false | crates/squad-core/tests/router_store.rs:297; crates/squad-core/tests/router_store.rs:774 | router_store.rs tests that commit precedes publication and failed commits produce no receipt or feed event. |
| 6a09b3909c424009 | cannot tell | crates/squad-store/src/work.rs:198; crates/squad-store/src/history.rs:105; crates/squad-core/tests/router_debates.rs:1468; An exactly-once barrier test exists. The claimed split of durable metadata between work.rs and history.rs needs direct assertions. |  |
| 1472d1960dd6c481 | false | crates/squad-store/src/history.rs:101; crates/squad-store/src/history.rs:105; crates/squad-core/tests/router_store.rs:578 | history.rs defers projections and router_store.rs tests retained source order and identity. |
| d70e100542843c14 | false | crates/squad-core/tests/router_debates.rs:1291; crates/squad-core/tests/router_debates.rs:1304 | router_debates.rs tests frozen turn inputs and rejection of future history boundaries. |
| ab4d58989fc7844e | false | crates/squad-core/tests/router_store.rs:297; crates/squad-core/tests/router_store.rs:550 | router_store.rs tests wake-up coalescing and durable work under ingress saturation. |
| e445b912ace5e621 | true on trunk | crates/squad-core/src/router/regen.rs:5; crates/squad-core/tests/router_debates.rs:1521 |  |
| 05d496407610231a | true on trunk | crates/squad-store/src/cases.rs:7; crates/squad-store/src/cases.rs:30; crates/squad-store/src/cases.rs:51 |  |
| f54d83eeca4ad334 | true on trunk | crates/squad-core/src/router/verdict.rs:21; crates/squad-core/tests/router_debates.rs:602 |  |
| cfd608106db39877 | true on trunk | crates/squad-store/src/accounting.rs:23; crates/squad-store/src/accounting.rs:232; crates/squad-store/src/accounting.rs:634; crates/squad-store/src/accounting.rs:731 |  |
| e3fa077cd0177a91 | true on trunk | crates/squad-core/src/router/clear.rs:5; crates/squad-store/tests/clear.rs:7 |  |
| b01270c0ee741aa4 | true on trunk | crates/squad-store/src/export.rs:5; crates/squad-store/src/export.rs:11 |  |
| a5c755be7e2acd5f | false | crates/squad-core/src/router/verdict.rs:4; crates/squad-core/src/router/verdict.rs:34; crates/squad-core/tests/router_debates.rs:602; crates/squad-protocol/tests/verdict.rs:13 | verdict.rs computes and announces tallies. router_debates.rs and protocol verdict.rs tests cover delivery and override validation. |
| 41577ecd535b03b8 | cannot tell | crates/squad-store/src/cases.rs:7; crates/squad-store/src/cases.rs:30; crates/squad-core/tests/router_debates.rs:992; Case association and retained case IDs are established. Deduplication of retained round scores in fresh judge cases needs a direct assertion. |  |
| 433c023dc16cd9dd | false | crates/squad-store/src/judge_repairs.rs:7; crates/squad-store/src/judge_repairs.rs:57; crates/squad-store/tests/readers.rs:425; crates/squad-store/tests/clear.rs:7 | judge_repairs.rs stores attempt diagnostics. readers.rs tests case privacy and clear.rs tests content deletion. |
| 1f8629c3b3c3076b | false | crates/squad-store/src/cases.rs:7; crates/squad-store/src/cases.rs:37; crates/squad-store/src/cases.rs:182; crates/squad-core/tests/router_debates.rs:992; crates/squad-core/tests/router_debates.rs:1070 | cases.rs stores and validates case data. router_debates.rs tests retained case IDs and sealed decisions. |
| cf47cefaa6207cac | true on trunk | crates/squad-core/src/bus/diagnostics.rs:3; crates/squad-core/src/bus/diagnostics.rs:6; crates/squad-core/src/bus/diagnostics.rs:16; crates/squad-cli/src/logging.rs:27 |  |
| d8870b6cd2b9e18f | true on trunk | crates/squad-store/src/contest_picks.rs:7; crates/squad-store/src/contest_picks.rs:15; crates/squad-store/src/contest_picks.rs:19; crates/squad-core/tests/router_debates.rs:419 |  |
| 89c61340c7b80aba | true on trunk | crates/squad-store/src/accounting.rs:23; crates/squad-store/src/accounting.rs:43; crates/squad-store/src/accounting.rs:572; crates/squad-store/src/accounting.rs:634; crates/squad-store/tests/daily_spend.rs:121 |  |
| b41da960de1efd8b | true on trunk | crates/squad-store/src/accounting.rs:634; crates/squad-store/tests/daily_spend.rs:69; crates/squad-core/tests/router_store.rs:178 |  |
| aafb3e627756786f | false | crates/squad-store/src/accounting.rs:634; crates/squad-store/src/accounting.rs:731 | Store accounting persists unknown costs and exposes reserved and unknown amounts in budget state. |
| 52916d69d0585e5f | false | crates/squad-store/src/accounting.rs:133; crates/squad-store/src/accounting.rs:395; crates/squad-store/src/accounting.rs:634; crates/squad-core/src/router/mod.rs:185 | Store accounting enforces daily admission and reconciles late costs. |
| 807ab03267b55bce | true on trunk | crates/squad-store/src/accounting.rs:269; crates/squad-store/tests/daily_spend.rs:121 |  |
| fcefd280db78c6d8 | true on trunk | crates/squad-store/src/contest_steps.rs:45; crates/squad-store/src/contest_steps.rs:100; crates/squad-core/tests/router_debates.rs:1677 |  |
| 9648ebfa072a9102 | true on trunk | crates/squad-store/src/readers.rs:113; crates/squad-store/tests/readers.rs:278; crates/squad-store/tests/readers.rs:308 |  |
| eac20f3b4be86bfa | cannot tell | crates/squad-store/src/contest_steps.rs:84; crates/squad-store/src/contest_steps.rs:100; crates/squad-core/tests/router_debates.rs:1677; Atomic skipped outcomes and barriers are tested. Next-step recovery and accounting in the same transaction need direct evidence. |  |
| 0abb5c12d10b3e04 | true on trunk | crates/squad-store/src/work.rs:232; crates/squad-store/src/work.rs:317; crates/squad-store/tests/attempt_recovery.rs:185 |  |
| ac9d46e6bf1e7775 | true on trunk | crates/squad-core/tests/recovery.rs:91; crates/squad-core/tests/recovery.rs:140; crates/squad-core/tests/recovery.rs:297 |  |
| 8a6de2725d7df7f4 | true on trunk | crates/squad-store/tests/attempt_recovery.rs:25; crates/squad-store/tests/attempt_recovery.rs:159; crates/squad-store/tests/attempt_recovery.rs:185 |  |
| ed5a352da61acb69 | cannot tell | crates/squad-core/tests/router_fencing.rs:208; crates/squad-core/tests/router_fencing.rs:250; crates/squad-core/tests/recovery.rs:352; crates/squad-core/tests/router_debates.rs:1521; Stop, clear and replacement work are covered across files. Stale superseded-result rejection in router_fencing.rs is unverified. |  |
| 08d59d4bd5811e02 | true on trunk | crates/squad-store/src/room_lock.rs:17; crates/squad-store/tests/permissions.rs:37 |  |
| 7d8402bb5a67000c | cannot tell | crates/squad-core/src/router/recovery.rs:25; crates/squad-core/src/router/recovery.rs:124; crates/squad-core/tests/recovery.rs:140; crates/squad-core/tests/router_debates.rs:1468; Recovery and exactly-once barriers have evidence. The full round-score recovery matrix in the named files is unverified. |  |
| 4b92b2f4a4929641 | false | crates/squad-core/tests/router_fencing.rs:208; crates/squad-core/tests/recovery.rs:352; crates/squad-store/tests/attempt_recovery.rs:25; crates/squad-core/tests/router_debates.rs:943 | Fencing and attempt-limit coverage spans router_fencing.rs, recovery.rs, attempt_recovery.rs and router_debates.rs. |
| 25b795f970b2dc8f | true on trunk | crates/squad-store/src/open.rs:14; crates/squad-store/tests/permissions.rs:37; crates/squad-store/tests/permissions.rs:104 |  |
| fe8e2998a488a182 | true on trunk | crates/squad-cli/src/main.rs:921; crates/squad-core/src/router/mod.rs:1443; crates/squad-cli/src/logging.rs:90; crates/squad-core/tests/recovery.rs:618 |  |
| 1b53f2070865a68d | true on trunk | crates/squad-store/src/events.rs:109; crates/squad-store/src/events.rs:170; crates/squad-store/src/events.rs:185 |  |
| fe6c90b71281ac55 | false | crates/squad-core/tests/room_feed.rs:6; crates/squad-core/tests/room_feed.rs:368 | room_feed.rs tests lag recovery from committed events. |
| a189a3bcdc6ffe63 | true on trunk | crates/squad-store/tests/event_pages.rs:75 |  |
| ae656683ced80790 | cannot tell | crates/squad-store/tests/event_pages.rs:142; crates/squad-core/src/export/mod.rs:1; Late score and state replay are tested. Sufficiency to reconstruct banners is not established by the replay test alone. |  |
| ad11d100d8408a19 | true on trunk | crates/squad-store/tests/storage_lifecycle.rs:6 |  |
| 3b84d630b6bf0fbf | true on trunk | crates/squad-store/tests/storage_lifecycle.rs:6 |  |
| 03d3dad545750663 | true on trunk | crates/squad-store/tests/crash_recovery.rs:4 |  |
| 7145686590a8bd93 | false | crates/squad-core/tests/router_store.rs:886 | router_store.rs tests storage admission while preserving cleanup and history access. |
| c6ef0d7c9f2543d5 | false | crates/squad-store/tests/storage_lifecycle.rs:6; crates/squad-store/tests/clear.rs:7 | storage_lifecycle.rs tests retention on reopen, and clear.rs tests deletion. |
| f4d9980769449d2b | true on trunk | crates/squad-store/tests/clear.rs:7; crates/squad-store/tests/clear.rs:207 |  |
| ef4c927ab3592187 | cannot tell | crates/squad-store/tests/storage_lifecycle.rs:6; crates/squad-store/tests/clear.rs:7; Reopen retention and foreign-key-safe clear are covered. A round-score-specific reopen assertion needs confirmation. |  |
| 6212b7fda6a91fc6 | true on trunk | crates/squad-core/tests/contest_storage.rs:170; crates/squad-core/tests/contest_storage.rs:250; crates/squad-core/tests/contest_storage.rs:325 |  |
| 1f9aac40180eaf81 | true on trunk | crates/squad-store/tests/daily_spend.rs:69; crates/squad-store/tests/daily_spend.rs:121; crates/squad-store/tests/daily_spend.rs:271 |  |
| 516192bdc5068a94 | false | crates/squad-core/tests/dispatch_reservations.rs:204; crates/squad-core/tests/router_debates.rs:332; crates/squad-store/tests/daily_spend.rs:121 | Dispatch and contest tests cover cap refusal, and daily_spend.rs covers midnight reservation transfer. |
| 97db34175ab5a7ef | true on trunk | crates/squad-protocol/src/config.rs:938; crates/squad-protocol/src/config.rs:957; crates/squad-protocol/src/config.rs:967; crates/squad-tui/src/fx/caps.rs:144; crates/squad-cli/src/doctor.rs:1 |  |
| 01244fe4227c6325 | true on trunk | crates/squad-tui/src/event_loop.rs:1; crates/squad-tui/src/fx/banner.rs:70; crates/squad-core/src/banner/mod.rs:14; crates/squad-core/src/export/mod.rs:1 |  |
| 93eb2f8cb3ab3f88 | false | Cargo.lock:1196; crates/squad-core/src/banner/mod.rs:14; crates/squad-core/src/banner/mod.rs:17 | Core uses figlet-rs 1.0.0 with embedded Standard and Small FIGlet fonts. |
| e5e5784eaa4fdb53 | false | crates/squad-tui/src/theme/palette.rs:260; crates/squad-tui/src/theme/palette.rs:288; crates/squad-tui/src/widgets/transcript.rs:619 | The dark-theme accent is gold. Dark-theme rules use the terminal default. |
| 5d407b57c1f7414b | cannot tell | crates/squad-tui/src/widgets/transcript.rs:616; crates/squad-tui/src/theme/palette.rs:339; Member colours and rail styling are present. Exactly four use sites and every message body's foreground are unverified. |  |
| 5e43a7378ba12315 | cannot tell | crates/squad-tui/src/widgets/transcript.rs:616; The rail uses explicit colour. Human body foreground needs a direct rendering assertion. |  |
| 18b28bdc5739ba8b | cannot tell | crates/squad-tui/src/fx/banner.rs:186; crates/squad-tui/src/fx/banner.rs:483; The banner code has per-phase timings. The claimed app-wide three-duration contract needs evidence. |  |
| dac0204a50ae8213 | true on trunk | crates/squad-protocol/src/config.rs:957; crates/squad-tui/src/fx/level.rs:23; crates/squad-tui/src/fx/level.rs:32 |  |
| 2170d05a86dfaa86 | true on trunk | crates/squad-tui/src/fx/level.rs:32; crates/squad-tui/src/fx/banner.rs:193; crates/squad-tui/src/fx/banner.rs:326; crates/squad-tui/src/fx/governor.rs:96; crates/squad-tui/src/fx/status.rs:30 |  |
| ff195392a4d30027 | true on trunk | crates/squad-tui/src/fx/level.rs:23; crates/squad-tui/src/fx/governor.rs:96; crates/squad-tui/src/fx/status.rs:30; crates/squad-tui/src/fx/status.rs:48 |  |
| 86299c052e174efd | cannot tell | crates/squad-tui/src/fx/chrome.rs:22; crates/squad-tui/src/fx/chrome.rs:33; Timing, glyphs and sweep are present. Startup font selection and any-key integration need direct evidence. |  |
| c2a80cd95563c7c3 | cannot tell | crates/squad-tui/src/fx/chrome.rs:60; crates/squad-tui/src/fx/chrome.rs:76; The row renderer matches the visible treatment. The startup trigger and absence of a handshake event are unverified. |  |
| b1706009e00a93f0 | true on trunk | crates/squad-tui/src/fx/dispatch.rs:45; crates/squad-tui/src/fx/dispatch.rs:84 |  |
| 28e3dc1bccf64764 | true on trunk | crates/squad-tui/src/fx/dispatch.rs:57; crates/squad-tui/src/fx/dispatch.rs:105 |  |
| 97219a4f0da06ab0 | true on trunk | crates/squad-tui/src/fx/status.rs:48; crates/squad-tui/src/fx/status.rs:140 |  |
| 637f3831e43bab04 | true on trunk | crates/squad-tui/src/fx/bubble.rs:48; crates/squad-tui/src/fx/bubble.rs:73; crates/squad-tui/src/fx/bubble.rs:117 |  |
| 312b9780dcbd3aa2 | true on trunk | crates/squad-tui/src/fx/bubble.rs:180; crates/squad-tui/src/fx/bubble.rs:202 |  |
| e3638eb078a2719d | true on trunk | crates/squad-tui/src/fx/bubble.rs:60; crates/squad-tui/src/fx/bubble.rs:96; crates/squad-tui/src/fx/bubble.rs:157; crates/squad-tui/src/fx/bubble.rs:202 |  |
| 27a8bb5587a9bce9 | true on trunk | crates/squad-tui/src/fx/bubble.rs:61; crates/squad-tui/src/fx/bubble.rs:102; crates/squad-tui/src/fx/bubble.rs:136 |  |
| 82dca54b23f0cac7 | true on trunk | crates/squad-tui/src/fx/status.rs:96 |  |
| 16884c7790aece47 | true on trunk | crates/squad-tui/src/fx/meter.rs:42; crates/squad-tui/src/fx/meter.rs:79; crates/squad-tui/src/fx/meter.rs:108; crates/squad-tui/src/fx/meter.rs:140 |  |
| be59312fdd6a32cd | true on trunk | crates/squad-tui/src/fx/dispatch.rs:64; crates/squad-tui/src/fx/dispatch.rs:164 |  |
| 6614da5bf5e100a9 | cannot tell | crates/squad-tui/src/fx/debate.rs:34; crates/squad-tui/src/fx/debate.rs:53; crates/squad-tui/src/fx/debate.rs:171; The versus card and burst are implemented. Font, exact trigger and persistent transcript placement need separate evidence. |  |
| c67f4b1b73f8442d | true on trunk | crates/squad-tui/src/fx/banner.rs:185; crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:326 |  |
| 6f3d48a5ed0d664b | true on trunk | crates/squad-tui/src/fx/debate.rs:35; crates/squad-tui/src/fx/debate.rs:216; crates/squad-tui/src/fx/debate.rs:228 |  |
| 7ab6df79d52990ab | false | crates/squad-tui/src/fx/debate.rs:36; crates/squad-tui/src/fx/debate.rs:279; crates/squad-tui/src/fx/debate.rs:289 | The tally animates over 400 ms and scales to the supplied widget width. |
| 11029aaccc6e1204 | cannot tell | crates/squad-tui/src/fx/debate.rs:37; crates/squad-tui/src/fx/debate.rs:330; crates/squad-tui/src/fx/debate.rs:393; The lead-change treatment exists. The claimed Smblock font needs direct evidence. |  |
| a97ef96b733e2270 | false | crates/squad-tui/src/fx/banner.rs:185; crates/squad-tui/src/fx/banner.rs:368 | The final-round banner has red and gold halves and uses the shared entrance duration. |
| ef53d7df890de181 | true on trunk | crates/squad-tui/src/fx/banner.rs:185; crates/squad-tui/src/fx/banner.rs:326; crates/squad-core/src/banner/mod.rs:75 |  |
| ec1eca9c29d5401e | true on trunk | crates/squad-tui/src/fx/command.rs:39; crates/squad-tui/src/fx/command.rs:66; crates/squad-tui/src/fx/command.rs:89 |  |
| 2f4089e58ace1341 | false | crates/squad-tui/src/fx/command.rs:39; crates/squad-tui/src/fx/command.rs:114 | The 280 ms clear wipe requires full effects, colour and synchronized output. Otherwise the cleared buffer appears immediately. |
| dfdfb030266e7551 | cannot tell | crates/squad-tui/src/fx/banner.rs:178; crates/squad-tui/src/fx/chrome.rs:181; Banner resize settles its entrance and chrome has a 120 ms flash. The all-effects reset and lite treatment are unverified. |  |
| c0f586d7daee2f1a | cannot tell | crates/squad-tui/src/fx/chrome.rs:146; crates/squad-tui/src/fx/chrome.rs:159; crates/squad-tui/src/event_loop.rs:1; Power-down is implemented. The full shortcut matrix and second Ctrl+C behavior need direct evidence. |  |
| 097ad3986b167ffa | true on trunk | crates/squad-tui/src/fx/tournament.rs:147; crates/squad-tui/src/fx/tournament.rs:182; crates/squad-tui/src/fx/tournament.rs:193 |  |
| 361397c7a28cf95d | true on trunk | crates/squad-tui/src/fx/grill.rs:46; crates/squad-tui/src/fx/grill.rs:67 |  |
| 8f10dd8acf229845 | true on trunk | crates/squad-tui/src/fx/grill.rs:46; crates/squad-tui/src/fx/grill.rs:67 |  |
| 2d40494da59226e5 | cannot tell | crates/squad-tui/src/fx/grill.rs:46; crates/squad-tui/src/fx/grill.rs:67; Completion treatment exists. The exact lite duration, label placement and absence of a record tick are unverified. |  |
| d4669f8564a5882a | true on trunk | crates/squad-tui/src/fx/pick.rs:17; crates/squad-tui/src/fx/pick.rs:55; crates/squad-tui/src/fx/banner.rs:185; crates/squad-tui/src/fx/banner.rs:326; crates/squad-core/src/banner/mod.rs:88 |  |
| 3d09cfbcb8058891 | true on trunk | crates/squad-tui/src/fx/banner.rs:149; crates/squad-tui/src/fx/banner.rs:355; crates/squad-tui/src/fx/banner.rs:474; crates/squad-core/src/banner/mod.rs:88 |  |
| 60c39564ccbc16d1 | true on trunk | crates/squad-tui/src/fx/census.rs:36; crates/squad-tui/src/fx/census.rs:42; crates/squad-tui/src/fx/census.rs:67 |  |
| 893b95ce808b2b7a | true on trunk | crates/squad-tui/src/fx/banner.rs:149; crates/squad-tui/src/fx/banner.rs:355; crates/squad-tui/src/fx/banner.rs:474; crates/squad-core/src/banner/mod.rs:88 |  |
| 787b72d1e2eb7fcb | true on trunk | crates/squad-tui/src/fx/crosscheck.rs:29; crates/squad-tui/src/fx/crosscheck.rs:38; crates/squad-tui/src/fx/crosscheck.rs:48 |  |
| 69cc4df293eae24a | true on trunk | crates/squad-tui/src/fx/banner.rs:149; crates/squad-tui/src/fx/banner.rs:355; crates/squad-tui/src/fx/banner.rs:474; crates/squad-core/src/banner/mod.rs:88 |  |
| 5d1f8314f330ca15 | true on trunk | crates/squad-tui/src/fx/survey.rs:50; crates/squad-tui/src/fx/survey.rs:56; crates/squad-tui/src/fx/survey.rs:66; crates/squad-tui/src/fx/survey.rs:78 |  |
| 844d1de0a44e585e | true on trunk | crates/squad-tui/src/fx/banner.rs:149; crates/squad-tui/src/fx/banner.rs:355; crates/squad-tui/src/fx/banner.rs:474; crates/squad-core/src/banner/mod.rs:88 |  |
| 20bc82f868cce72e | true on trunk | crates/squad-tui/src/fx/probe.rs:21; crates/squad-tui/src/fx/probe.rs:44; crates/squad-tui/src/fx/probe.rs:50 |  |
| 2d7661bb2b35198a | cannot tell | crates/squad-tui/src/fx/meter.rs:26; crates/squad-tui/src/fx/meter.rs:42; crates/squad-tui/src/fx/meter.rs:140; crates/squad-store/src/accounting.rs:133; crates/squad-store/src/accounting.rs:731; Authoritative budget and meter fields exist. The exact example, narrow placement and every rollover or raised-cap treatment need verification. |  |
| ddc6395b354152eb | cannot tell | crates/squad-tui/src/fx/pick.rs:23; crates/squad-tui/src/fx/pick.rs:55; crates/squad-tui/src/fx/pick.rs:67; crates/squad-core/tests/contest_storage.rs:170; Hints and pending-state handling exist. The exact placeholder, status and every lifecycle and restore behavior need direct verification. |  |
| 685c0e519c853fc4 | cannot tell | crates/squad-tui/src/fx/banner.rs:149; crates/squad-tui/src/fx/banner.rs:174; crates/squad-tui/src/fx/banner.rs:355; Shared banner and settlement rules exist. The full presentation contract across all four widgets and export surfaces needs direct evidence. |  |
| 0fa17f7b406a2332 | cannot tell | crates/squad-tui/src/fx/census.rs:36; crates/squad-tui/src/fx/census.rs:42; crates/squad-tui/src/fx/census.rs:67; Estimate tweening is supported. The full ledger layout and exact headline, caveat and stop text require matching source assertions. |  |
| 3f1e4564904b946c | true on trunk | crates/squad-tui/src/fx/banner.rs:185; crates/squad-tui/src/fx/banner.rs:224; crates/squad-tui/src/event_loop.rs:1 |  |
| b49b35d2e6cd96a6 | true on trunk | crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:244 |  |
| 62c81b9e40c7eb5b | true on trunk | crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:285 |  |
| 06e649b3d811088d | true on trunk | crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:259; crates/squad-tui/src/fx/banner.rs:300 |  |
| 153ca12b9f25013b | true on trunk | crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:355 |  |
| f4658dfa373ba65e | cannot tell | crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:355; The 700 ms hold is explicit. The stated four-cells-per-second drift needs verification. |  |
| 4aaac9b346af4d00 | true on trunk | crates/squad-tui/src/fx/banner.rs:185; crates/squad-tui/src/fx/banner.rs:203; crates/squad-tui/src/fx/banner.rs:244; crates/squad-tui/src/fx/banner.rs:355 |  |
| fde1ccbae235869e | true on trunk | crates/squad-tui/src/fx/banner.rs:193; crates/squad-tui/src/fx/banner.rs:326; crates/squad-tui/src/fx/banner.rs:366 |  |
| 5c79efc5dbaab7db | true on trunk | crates/squad-tui/src/fx/verdict.rs:113; crates/squad-tui/src/fx/verdict.rs:327 |  |
| 0e4146dbb414cd3e | true on trunk | crates/squad-tui/src/fx/verdict.rs:317; crates/squad-tui/src/fx/verdict.rs:322; crates/squad-tui/src/fx/verdict.rs:333 |  |
| 2a2805ca186255dc | true on trunk | crates/squad-tui/src/fx/verdict.rs:379 |  |
| aa645485a2899c63 | true on trunk | crates/squad-tui/src/fx/verdict.rs:384; crates/squad-tui/src/fx/verdict.rs:412; crates/squad-tui/src/fx/verdict.rs:580 |  |
| 778870ca34a741bd | true on trunk | crates/squad-tui/src/fx/verdict.rs:117; crates/squad-tui/src/fx/verdict.rs:346; crates/squad-tui/src/fx/verdict.rs:433 |  |
| c3fd18287f8d27dc | true on trunk | crates/squad-tui/src/fx/verdict.rs:118; crates/squad-tui/src/fx/verdict.rs:433 |  |
| 2ff19172086db513 | false | crates/squad-tui/src/fx/verdict.rs:346 | The winning nameplate uses reverse video from 2,980 to 3,100 ms. |
| 28313720e9f751dc | true on trunk | crates/squad-tui/src/fx/verdict.rs:510 |  |
| 70d1a3168554b635 | false | crates/squad-tui/src/fx/verdict.rs:219; crates/squad-tui/src/fx/verdict.rs:290 | The background undims over 400 ms beginning at 5,600 ms. Confetti can render until 5,700 ms. |
| c525fedfd172d229 | cannot tell | crates/squad-tui/src/fx/banner.rs:174; crates/squad-tui/src/fx/banner.rs:224; crates/squad-tui/src/fx/crosscheck.rs:48; crates/squad-tui/src/fx/probe.rs:50; The effect renderers constrain their drawing. Collapse, replay and every interruption path need integration evidence. |  |
| de39664f6b6b2dd4 | cannot tell | docs snapshot 93a71f277:docs/prd/07-tui-effects-and-motion.md:289; Table column labels contain no independent trigger or implementation assertion. |  |
| 6b0dcc4afaace2ed | true on trunk | crates/squad-tui/src/fx/governor.rs:30; crates/squad-tui/src/fx/governor.rs:96; crates/squad-tui/src/fx/governor.rs:135 |  |
| 7add50f572d089b4 | true on trunk | crates/squad-tui/src/fx/governor.rs:47; crates/squad-tui/src/fx/governor.rs:58; crates/squad-tui/src/fx/governor.rs:102 |  |
| c7c076419c7b33cc | true on trunk | crates/squad-tui/src/fx/governor.rs:47; crates/squad-tui/src/fx/governor.rs:56; crates/squad-tui/src/fx/governor.rs:104 |  |
| 50bf2b929c6e1ed6 | true on trunk | crates/squad-tui/src/fx/governor.rs:47; crates/squad-tui/src/fx/governor.rs:54; crates/squad-tui/src/fx/governor.rs:100 |  |
| eba5c06edecc9589 | true on trunk | crates/squad-tui/src/fx/manager.rs:276; crates/squad-tui/src/fx/caps.rs:146 |  |
| 1bc715b6f96fef5e | true on trunk | crates/squad-tui/src/fx/manager.rs:518; crates/squad-tui/tests/fx_invariants.rs:234 |  |
| ace6f3140465d18e | true on trunk | crates/squad-tui/src/fx/manager.rs:524; crates/squad-tui/tests/fx_invariants.rs:242 |  |
| 0f68207e023b0a27 | true on trunk | crates/squad-tui/src/fx/caps.rs:226; crates/squad-tui/src/fx/caps.rs:243 |  |
| 52c0f40cb3001c88 | true on trunk | crates/squad-tui/tests/fx_invariants.rs:597 |  |
| ee6059d2ebd37f3a | true on trunk | crates/squad-tui/benches/fx_frame.rs:28; crates/squad-tui/benches/fx_frame.rs:134; .github/workflows/mac-perf.yml:81 |  |
| 60640a0c0d4b5c50 | cannot tell | docs snapshot 93a71f277:docs/prd/04-agents-and-openrouter.md:3; This is a scope note for the specification. It makes no independent claim about runtime behavior. |  |
| 773264b33b4ab2e5 | true on trunk | crates/squad-protocol/src/config.rs:427; crates/squad-protocol/src/config.rs:490 |  |
| 18e0caaf04a821f1 | true on trunk | crates/squad-agents/Cargo.toml:1; crates/squad-agents/tests/isolation.rs:2; crates/squad-core/src/runtime/contexts.rs:6; crates/squad-protocol/src/capabilities.rs:251 |  |
| 3854f3b6dd9fb94a | cannot tell | crates/squad-protocol/src/constants.rs:61; crates/squad-protocol/src/constants.rs:180; crates/squad-protocol/src/constants.rs:201; The cited protocol constants cover ceilings, channels and reasoning. An exhaustive claim that none of the listed controls has a runtime override needs direct evidence. |  |
| bcc5537d128b61ec | true on trunk | crates/squad-core/tests/room_state.rs:421; crates/squad-protocol/src/parser/parser.rs:19; crates/squad-protocol/src/parser/parser.rs:730; crates/squad-core/src/router/variables.rs:4 |  |
| 2bd5083a7a53bc54 | true on trunk | crates/squad-core/tests/room_state.rs:421; crates/squad-protocol/src/parser/parser.rs:19; crates/squad-protocol/src/parser/parser.rs:730; crates/squad-core/src/router/variables.rs:4 |  |
| 1187495b724a9a6c | cannot tell | crates/squad-cli/src/doctor.rs:262; crates/squad-core/tests/room_state.rs:421; crates/squad-protocol/src/parser/parser.rs:952; Seeding and parsing have code evidence. The example-file omission and executor behavior are unverified for the full compound claim. |  |
| 8b567229c8466c58 | true on trunk | crates/squad-agents/src/registry.rs:9; crates/squad-protocol/src/config.rs:417 |  |
| a4b33dd5e5cae7cd | cannot tell | docs snapshot 93a71f277:docs/prd/04-agents-and-openrouter.md:35; crates/squad-protocol/src/config.rs:417; The row is a table header. The implementation's values are explicit in config.rs. |  |
| e9d044b8dd7d3748 | cannot tell | crates/squad-protocol/src/config.rs:417; crates/squad-protocol/src/config.rs:513; crates/squad-agents/src/registry.rs:201; The default list and registry are present. File ordering and separate state across duplicate model slugs need direct assertions. |  |
| 1fb61396dbf0dbd2 | false | crates/squad-protocol/src/config.rs:866; crates/squad-protocol/src/roster.rs:10 | The default judge is baidu/ernie-5.5-flash-preview:free, with SQUAD_JUDGE_MODEL as an override. |
| 1ad7ac4d4f90cce1 | false | crates/squad-protocol/src/config.rs:875; crates/squad-protocol/src/constants.rs:201; crates/squad-agents/src/registry.rs:210; crates/squad-agents/src/openrouter.rs:184; crates/squad-agents/src/openrouter.rs:209 | Supported reasoning uses a token budget or provider-specific effort. Explicit unsupported reasoning is rejected. |
| d0dc5c195225add5 | true on trunk | crates/squad-protocol/src/constants.rs:205; crates/squad-protocol/src/constants.rs:210; crates/squad-protocol/src/constants.rs:255; crates/squad-agents/src/agents/mod.rs:226; crates/squad-agents/src/openrouter.rs:187 |  |
| 0c10449adfffa431 | true on trunk | crates/squad-agents/src/openrouter.rs:184; crates/squad-agents/src/openrouter.rs:207; crates/squad-agents/src/openrouter.rs:212; crates/squad-agents/src/openrouter.rs:228; crates/squad-agents/src/openrouter.rs:238 |  |
| 3c10f22a16581b7f | true on trunk | crates/squad-protocol/src/config.rs:916; crates/squad-protocol/src/config.rs:927 |  |
| c938b20337499e24 | cannot tell | crates/squad-agents/src/registry.rs:54; crates/squad-agents/src/registry.rs:201; crates/squad-core/src/state.rs:1; Work uses resolved models. Startup-only resolution, mismatch reporting, and every listed log field need direct verification. |  |
| a45076c526ed9584 | true on trunk | crates/squad-protocol/src/capabilities.rs:251; crates/squad-core/src/runtime/contexts.rs:6; crates/squad-store/src/readers.rs:113; crates/squad-agents/tests/isolation.rs:2 |  |
| b487ecd2df8cdf4a | true on trunk | crates/squad-core/tests/recovery.rs:91; crates/squad-core/tests/recovery.rs:221; crates/squad-core/tests/recovery.rs:530; crates/squad-core/src/router/recovery.rs:25 |  |
| 2397404f12830a25 | true on trunk | crates/squad-core/tests/router_store.rs:648; crates/squad-core/tests/router_store.rs:834; crates/squad-store/tests/schema.rs:77 |  |
| 8f243d9dc07cd3e9 | true on trunk | crates/squad-core/tests/router_debates.rs:121 |  |
| 6f839876c40c1fa5 | true on trunk | crates/squad-core/tests/router_debates.rs:233; crates/squad-core/tests/router_debates.rs:419; crates/squad-core/tests/contest_storage.rs:170 |  |
| efadb4dbbff53c0c | cannot tell | crates/squad-protocol/src/config.rs:678; crates/squad-agents/src/context.rs:333; The username default is exact. The full room and blind tournament prompt composition needs direct assertions. |  |
| 639a1bcc9a9efaf1 | cannot tell | crates/squad-protocol/src/config.rs:513; crates/squad-agents/src/context.rs:333; The exact per-member persona plumbing and exclusion from judge prompts need direct assembly evidence. |  |
| ef5d379dac51e682 | true on trunk | crates/squad-core/src/router/references.rs:4; crates/squad-core/src/router/references.rs:75; crates/squad-core/tests/router_store.rs:732 |  |
| 1e6d62272924fa26 | true on trunk | crates/squad-core/tests/router_debates.rs:602; crates/squad-core/src/router/verdict.rs:34 |  |
| b3c24ed715e5efc1 | true on trunk | crates/squad-core/src/runtime/contexts.rs:36; crates/squad-store/src/readers.rs:113; crates/squad-core/src/orchestrator/crosscheck.rs:837; crates/squad-core/tests/router_store.rs:340 |  |
| 1bd495ace58cfe34 | true on trunk | crates/squad-agents/src/context.rs:30; crates/squad-agents/src/openrouter.rs:187 |  |
| 9feaac7cd3b0c767 | true on trunk | crates/squad-agents/src/context.rs:30; crates/squad-agents/src/context.rs:347; crates/squad-agents/src/openrouter.rs:193 |  |
| 84bb1eadb0cdabf4 | cannot tell | crates/squad-agents/src/context.rs:30; crates/squad-protocol/src/constants.rs:64; crates/squad-protocol/src/constants.rs:201; crates/squad-core/tests/context_fit.rs:1; Budget primitives exist. Mandatory score and repair material coverage across all preflights is unverified. |  |
| 24bf6a7ea61df5aa | true on trunk | crates/squad-core/src/prompts/embedded.rs:261; crates/squad-core/prompts/judge.round.md:1; crates/squad-protocol/src/verdict.rs:15; crates/squad-protocol/src/constants.rs:64; crates/squad-protocol/src/constants.rs:201 |  |
| 21680957cf92e445 | cannot tell | crates/squad-core/tests/router_debates.rs:892; crates/squad-core/tests/router_debates.rs:943; The tests show restored terminal state and exhausted round treatment. Both stated unjudged and later-judge paths need direct assertions. |  |
| 15d88a8a7ef49037 | true on trunk | crates/squad-store/src/cases.rs:7; crates/squad-store/src/cases.rs:51; crates/squad-store/tests/storage_lifecycle.rs:6; crates/squad-store/tests/clear.rs:7 |  |
| 912d1023424c8f6c | true on trunk | crates/squad-protocol/src/config.rs:875; crates/squad-protocol/src/constants.rs:61; crates/squad-protocol/src/constants.rs:213; crates/squad-agents/src/judge.rs:125; crates/squad-core/src/router/verdict.rs:4; crates/squad-protocol/src/verdict.rs:62 |  |
| e8503507e496dcb1 | cannot tell | crates/squad-agents/src/agents/mod.rs:226; crates/squad-core/tests/router_debates.rs:892; Judge dispatch and cancellation exist. The exact ownership and one-provider-call-per-attempt contract need a dispatch trace. |  |
| d7bd6adeac3cb30e | false | crates/squad-core/prompts/grill.question.md:3; crates/squad-core/prompts/grill.question.md:9; crates/squad-core/prompts/grill.question.md:20; crates/squad-protocol/src/constants.rs:46 | The prompt supplies the plan, floor, prior questions and angle, and asks for up to three questions in 150 words or exact PASS. The shared constant is 200. |
| 66ad2af364e2741f | true on trunk | crates/squad-core/prompts/grill.answer.md:1; crates/squad-core/prompts/grill.answer.md:21; crates/squad-protocol/src/grill.rs:305 |  |
| cf9c8ce5884c1f8c | true on trunk | crates/squad-core/prompts/grill.rebuild.md:1; crates/squad-protocol/src/constants.rs:67; crates/squad-core/src/prompts/embedded.rs:247 |  |
| bffa155308d35372 | true on trunk | crates/squad-protocol/src/work.rs:8; crates/squad-protocol/src/capabilities.rs:251; crates/squad-agents/src/agents/mod.rs:226; crates/squad-core/src/prompts/embedded.rs:247 |  |
| 6b80ea8f3ebfaf3b | cannot tell | crates/squad-core/src/orchestrator/crosscheck.rs:245; crates/squad-core/src/orchestrator/crosscheck.rs:837; crates/squad-store/src/readers.rs:113; Frozen selection and scoped reads have evidence. Retry reuse and all listed material exclusions and authority boundaries need direct verification. |  |
| 6719c91978f04ea4 | cannot tell | crates/squad-protocol/src/config.rs:545; crates/squad-cli/src/logging.rs:121; crates/squad-agents/src/openrouter.rs:32; Configuration and log redaction have source evidence. Exclusive adapter handling and every claimed sink exclusion need direct evidence. |  |
| 7e40c1b2c32fb6e4 | true on trunk | crates/squad-protocol/src/constants.rs:107; crates/squad-protocol/src/constants.rs:126; crates/squad-agents/src/agents/mod.rs:226 |  |
| 09e9e2b193096a8a | true on trunk | crates/squad-core/src/router/stop.rs:4; crates/squad-core/src/router/stop.rs:182; crates/squad-core/tests/recovery.rs:352 |  |
| af3311fb91c6e716 | true on trunk | crates/squad-core/src/router/stop.rs:4; crates/squad-protocol/src/parser/parser.rs:730 |  |
| 87b7f4ceb2512cac | true on trunk | crates/squad-protocol/src/parser/parser.rs:730; crates/squad-core/src/router/regen.rs:5; crates/squad-core/tests/router_debates.rs:1521 |  |
| 1ef7fdb034759044 | false | crates/squad-store/src/accounting.rs:634; crates/squad-store/src/accounting.rs:694; crates/squad-store/src/accounting.rs:731 | Trunk retains some unresolved holds, but ended failed or cancelled attempts with no provider request ID can settle at zero. |
| ff5878445c80f102 | false | crates/squad-store/src/accounting.rs:133; crates/squad-store/src/accounting.rs:159; crates/squad-store/src/accounting.rs:185 | Paid requests that exceed the budget return DAILY_MAX_REACHED with a step-specific cost and limit message. All-free dispatch can continue at the cap. |
| 5f08a0651f756c06 | cannot tell | docs snapshot 93a71f277:docs/prd/04-agents-and-openrouter.md:335; crates/squad-agents/Cargo.toml:1; crates/squad-core/src/runtime/contexts.rs:6; This describes milestone sequencing and fixture scope. Historical fixture use before M5 needs a contemporaneous test record. |  |
| 986ee3f6006a7d19 | true on trunk | crates/squad-core/src/prompts/mod.rs:1; crates/squad-core/src/prompts/embedded.rs:247; crates/squad-core/src/runtime/contexts.rs:6; crates/squad-agents/tests/agents_judge.rs:1 |  |
| d22fbfe1027329ba | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:10; Historical key-setup observation. The original capture is unavailable. |  |
| cb41f35ea243a120 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:13; Historical 80×24 before screenshot. The original artifact is unavailable. |  |
| c25b8f43cd1db061 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:14; Historical 80×24 after screenshot. The original artifact is unavailable. |  |
| b72324e4c19a493b | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:15; Historical 80×24 exit receipt. The original artifact is unavailable. |  |
| b03a148c8cc44928 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:17; Historical 120×36 before screenshot. The original artifact is unavailable. |  |
| c113fdc4ec07929d | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:18; Historical 120×36 after screenshot. The original artifact is unavailable. |  |
| 2144a8d3f86f6570 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:19; Historical 120×36 exit receipt. The original artifact is unavailable. |  |
| 2fbeb41421764b55 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:23; This is a requested UX change in the historical report. Trunk implementation of the complete key behavior needs a key-handler assertion. |  |
| 7e4a07d8d4f76cc3 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:38; Historical walkthrough result. The underlying journey trace is unavailable. |  |
| 8486b84f62b8454d | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:41; Historical matrix coverage of fourteen state kinds. The referenced matrix is unavailable. |  |
| 5f02401a0c6a35e0 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:48; Historical workstation capture configuration. The native capture receipt is unavailable. |  |
| a69a52672ca6f19c | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:72; Historical workstation capture and fallback behavior. The capture manifest is unavailable. |  |
| 7df952ad51a589e8 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:85; Historical runtime installation path. No independent runtime version receipt is cited. |  |
| ae73d0d34c8d2d0a | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:112; Historical harness diagnosis. The original readiness and exit logs are unavailable. |  |
| a65ce7b54f1a7b0a | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:125; crates/squad-cli/Cargo.toml:25; The feature exists. That historical binary's actual build invocation requires its build receipt. |  |
| 37c8b028a04d0507 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:132; The historical report records exit 0 and 178/178 in 882.24 seconds. The original run receipt is unavailable. |  |
| db9318544f083654 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:159; The historical run index at the quoted path is unavailable. |  |
| 09ab40d4e74be924 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:160; The historical audit JSON at the quoted path is unavailable. |  |
| d9e4068c7df006b0 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:161; The historical manifest at the quoted path is unavailable. |  |
| 541b1bb5f4d2e913 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:162; The historical key matrix at the quoted path is unavailable. |  |
| 0356ffd4aec67e79 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:163; The historical cleanup receipt at the quoted path is unavailable. |  |
| 60d5d48d0e589250 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:166; Historical candidate binary and fixture persistence require a receipt from the original machine. |  |
| e28b72e1cec9d512 | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:169; The report records 44 PTY tests and the review-state lint invocation. The original validation logs are unavailable. |  |
| aa827f79527cf33c | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:178; The historical validation directory at the quoted path is unavailable. |  |
| d4cf95868e903caf | cannot tell | docs snapshot 93a71f277:docs/review-kit/v3/report.md:179; Historical build-directory cleanup requires its removal or filesystem receipt. |  |
| d7785e8e2574bbc3 | true on trunk | crates/squad-core/tests/export.rs:80; crates/squad-core/src/export/mod.rs:1235; crates/squad-core/src/banner/mod.rs:144 |  |
| dafbeff952c73dca | true on trunk | crates/squad-cli/src/doctor.rs:427; crates/squad-cli/src/doctor.rs:472; crates/squad-cli/tests/doctor.rs:127; crates/squad-cli/tests/doctor.rs:180; crates/squad-cli/tests/doctor.rs:218 |  |
| 56f2066be7233ddb | true on trunk | crates/squad-core/src/export/mod.rs:106; crates/squad-core/src/export/mod.rs:154; crates/squad-cli/src/export.rs:14; crates/squad-tui/src/fx/banner.rs:70 |  |
| f0da7e7c8d2f542a | true on trunk | crates/squad-store/src/accounting.rs:731; crates/squad-core/src/state.rs:342; crates/squad-store/tests/clear.rs:7 |  |
| 160e51fd3704b799 | true on trunk | crates/squad-core/src/state.rs:28; crates/squad-core/src/state.rs:342; crates/squad-core/tests/room_state.rs:177; crates/squad-core/tests/room_state.rs:421 |  |
| c7ea422d3b6e38ba | true on trunk | crates/squad-cli/tests/send.rs:572; crates/squad-cli/tests/send.rs:605; crates/squad-cli/tests/send.rs:686; crates/squad-core/tests/room_lifecycle.rs:1 |  |
| a41e60a8cd1d9762 | true on trunk | crates/squad-cli/src/export.rs:6; crates/squad-cli/src/export.rs:14; crates/squad-cli/src/args.rs:726 |  |
| ce2776a43534b3d0 | true on trunk | crates/squad-core/src/export/mod.rs:1235; crates/squad-core/src/banner/mod.rs:14; crates/squad-core/src/banner/mod.rs:144; crates/squad-core/tests/export.rs:80 |  |
| b3f1e5f70c27e6ca | cannot tell | crates/squad-cli/src/doctor.rs:79; crates/squad-cli/src/doctor.rs:427; crates/squad-cli/src/args.rs:323; crates/squad-cli/tests/doctor.rs:218; The doctor entry point and --env output exist. Every check needs comparison against the complete specification. |  |
| a5cabc1f8734b4b8 | false | crates/squad-cli/tests/m3_diagnostics_audit.rs:9; crates/squad-cli/tests/m6_credential_safety.rs:5; crates/squad-cli/src/logging.rs:27; crates/squad-cli/src/logging.rs:121 | Diagnostics and credential safety are tested in m3_diagnostics_audit.rs and m6_credential_safety.rs. |
| 3acaeb2f98c4d4d3 | true on trunk | crates/squad-cli/src/doctor.rs:472; crates/squad-cli/tests/doctor.rs:127; crates/squad-cli/tests/doctor.rs:180; crates/squad-cli/tests/doctor.rs:218 |  |
| 645f9ff58383662d | true on trunk | crates/squad-cli/src/doctor.rs:427; crates/squad-cli/src/doctor.rs:497; crates/squad-cli/tests/doctor.rs:127; crates/squad-cli/tests/doctor.rs:180; crates/squad-cli/tests/doctor.rs:218 |  |
| 39d2500d761f28a1 | true on trunk | crates/squad-cli/src/doctor.rs:262; crates/squad-protocol/src/config.rs:350; crates/squad-cli/tests/doctor.rs:49; crates/squad-cli/tests/doctor.rs:218 |  |
| 8316b9f250967ebf | true on trunk | crates/squad-cli/tests/pty.rs:650; crates/squad-cli/tests/pty.rs:765; crates/squad-cli/tests/pty.rs:780 |  |
| 2110b7e9832e5095 | false | README.md:203; README.md:275; crates/squad-cli/src/args.rs:707; crates/squad-cli/src/args.rs:726; crates/squad-core/tests/recovery.rs:91 | README.md summarizes limits and export. CLI definitions and recovery tests provide the detailed contracts. |
| cecd283fc122e1cb | true on trunk | crates/squad-tui/src/app.rs:827; crates/squad-tui/src/widgets/preflight.rs:598; crates/squad-tui/tests/context_recovery.rs:515; crates/squad-tui/tests/context_recovery.rs:740 |  |
| e5fb4f1e1c68aab5 | cannot tell | docs snapshot 93a71f277:docs/demo/walkthrough.md:32; Table column labels contain no independent implementation assertion. |  |
| d09e5bcb498d3de1 | true on trunk | crates/squad-tui/tests/context_recovery.rs:740; crates/squad-tui/src/help/bindings.rs:233; crates/squad-tui/src/widgets/preflight.rs:598 |  |
| 71b677f32bf5885f | true on trunk | crates/squad-tui/src/app.rs:827; crates/squad-tui/src/widgets/preflight.rs:598; crates/squad-tui/tests/context_recovery.rs:515; crates/squad-tui/src/help/bindings.rs:233 |  |
| d42812c5a0b8e0c4 | true on trunk | crates/squad-store/src/accounting.rs:133; crates/squad-store/src/accounting.rs:634 |  |
| 11b7cff1143740d3 | true on trunk | crates/squad-tui/src/guided.rs:24; crates/squad-tui/src/guided.rs:37; crates/squad-tui/src/guided.rs:170; crates/squad-tui/src/app.rs:827 |  |
| 72fbd52ac30b2e84 | true on trunk | crates/squad-cli/src/args.rs:51; crates/squad-cli/src/args.rs:57; crates/squad-protocol/src/config.rs:927 |  |
| 52581c615ed2102e | true on trunk | scripts/demo/prepare.py:91; scripts/demo/prepare.py:122; scripts/demo/prepare.py:140 |  |
| 4f2d70b96d3122ff | cannot tell | docs snapshot 93a71f277:docs/e2e/tui-installed-beta-report.md:4; The installed beta and its original installation receipt are unavailable. |  |
| 0870f7a372810d3d | cannot tell | docs snapshot 93a71f277:docs/e2e/tui-installed-beta-report.md:14; The historical report records 54.848 seconds and exit 1. The original invocation log is unavailable. |  |
| 4b08f9ab061d2177 | cannot tell | docs snapshot 93a71f277:docs/e2e/tui-installed-beta-report.md:25; Historical beta behavior requires the original free-chain screen trace. |  |
| 99f9d408bd98a9d3 | cannot tell | docs snapshot 93a71f277:docs/e2e/tui-installed-beta-report.md:26; Historical beta behavior requires the original paid-chain screen trace. |  |
| 2efaf47dd8f3d57e | cannot tell | docs snapshot 93a71f277:docs/e2e/tui-installed-beta-report.md:31; crates/squad-tui/tests/guided_menus.rs:1613; Trunk has an idle-exit test. The historical beta timeout requires its original trace. |  |
| cef8f32ebc4e0952 | cannot tell | docs snapshot 93a71f277:docs/e2e/tui-installed-beta-report.md:36; The historical PTY logs at the quoted path are unavailable. |  |
| fe82cd8aa1074834 | true on trunk | crates/squad-core/src/router/crosscheck.rs:295; crates/squad-core/src/orchestrator/crosscheck.rs:503; crates/squad-core/tests/crosscheck_room.rs:201; crates/squad-core/tests/crosscheck_room.rs:313; crates/squad-store/src/readers.rs:113 |  |
| aa5c70b22e7aeb37 | true on trunk | crates/squad-core/src/orchestrator/crosscheck.rs:109; crates/squad-core/src/orchestrator/crosscheck.rs:204; crates/squad-core/src/orchestrator/crosscheck.rs:245; crates/squad-core/src/orchestrator/crosscheck.rs:294; crates/squad-core/src/orchestrator/crosscheck.rs:422; crates/squad-core/tests/crosscheck_policy.rs:89 |  |
| 56803365e4fc2664 | cannot tell | crates/squad-tui/src/widgets/crosscheck.rs:19; crates/squad-tui/src/help/bindings.rs:196; crates/squad-tui/src/session.rs:2095; crates/squad-tui/src/session.rs:2102; crates/squad-tui/src/session.rs:2128; Committed UI updates are present. Crosscheck-specific F5 behavior and suppression of duplicate partial-review effects need direct assertions. |  |
| 175c7ea7a12098d7 | cannot tell | docs snapshot 93a71f277:docs/crosscheck-implementation.md:62; The report records the dated 734-test gate and wiki revision. The original gate and push receipts are unavailable. |  |
| 1cd87f6ccb095745 | true on trunk | docs/demo/captures/chain-120x36/index.md:33; docs/demo/captures/chain-120x36/027-default-next-4.txt:1 |  |
| 4d2340f34b640d6a | true on trunk | docs/demo/captures/chain-120x36/index.md:35; docs/demo/captures/chain-120x36/029-default-leave-reader.txt:1 |  |
| f36df58846ccb7f5 | true on trunk | crates/squad-tui/src/guided.rs:170; crates/squad-tui/src/now_what.rs:277; crates/squad-tui/src/now_what.rs:1822; crates/squad-tui/src/app.rs:827 |  |
| 648e712e12e9efd4 | cannot tell | docs snapshot 93a71f277:docs/plans/after-v1-todo.md:43; crates/squad-store/Cargo.toml:18; The row describes a post-v1 proposal. Trunk establishes SQLite, with no implemented Redis option verified. |  |
