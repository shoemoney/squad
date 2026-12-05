| ID | Verdict | Evidence | Note |
| --- | --- | --- | --- |
| `d199187870f85aff` | fixed | `crates/squad-cli/src/sessions.rs:125` | Resuming a session restores its saved member configuration. |
| `70f9258419fe278c` | fixed | `crates/squad-protocol/src/parser/types.rs:436` | The registry contains eight variables, and bare references use staged values. |
| `8c7cd6c84fcd0c75` | fixed | `crates/squad-protocol/src/parser/errors.rs:224` | One candidate triggers the minimum diagnostic. Zero candidates trigger the empty roster error first. |
| `d5970463a13c0577` | fixed | `crates/squad-protocol/src/parser/errors.rs:207` | The direct debate diagnostic explains how to name two members. |
| `fc9d5d6b20cb82a2` | fixed | `crates/squad-protocol/src/parser/parser.rs:374` | The tournament diagnostic includes the entrant count and recovery guidance. |
| `66f3f0a3a846f0cf` | fixed | `crates/squad-protocol/src/parser/parser.rs:772` | The name lookup uses the full registry and zero arguments opens settings. |
| `082b09fdf976a7c3` | fixed | `crates/squad-protocol/src/parser/parser.rs:875` | The parser accepts more scopes and rejects an ID for room. |
| `08884c042eb1cfe3` | fixed | `crates/squad-protocol/src/parser/parser.rs:772` | Zero arguments are valid. Invalid arity produces a message and example. |
| `1a7c46d0ae1d48e8` | fixed | `crates/squad-protocol/src/parser/errors.rs:408` | The mode diagnostic suggests a supported mode and an example. |
| `510bc84e3b4afe48` | fixed | `crates/squad-protocol/src/parser/errors.rs:418` | The variable diagnostic lists valid names and suggests a default. |
| `e3dd49ec7f22d145` | fixed | `crates/squad-protocol/src/parser/errors.rs:207` | The direct debate diagnostic explains how to name two members. |
| `c822482e0243556c` | fixed | `crates/squad-protocol/src/parser/parser.rs:374` | The tournament diagnostic includes the entrant count and recovery guidance. |
| `b6b99ba339651a3a` | fixed | `crates/squad-protocol/src/parser/errors.rs:224` | The candidate minimum diagnostic includes model and judge guidance. |
| `af3956371b6eab1a` | fixed | `crates/squad-protocol/src/parser/errors.rs:247` | The probe diagnostic explains the separate judge, retry, and odd-count rule. |
| `a1b8996560a60065` | fixed | `crates/squad-protocol/src/parser/errors.rs:174` | The no-waiting state covers both census and paused review. |
| `72c4c0f34ca6f34c` | fixed | `crates/squad-protocol/src/parser/errors.rs:430` | Malformed IDs get export guidance. Well-formed IDs are checked against the grid. |
| `bf47c7dd7f63b0c2` | fixed | `crates/squad-protocol/src/config.rs:417` | Perplexity remains after both exclusions. |
| `1c1ad028d2c656d0` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `0603ca4d370ad29d` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `6b41393969c8b321` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `7c785e3345bc2e6f` | fixed | `crates/squad-protocol/src/parser/errors.rs:418` | The diagnostic suggests ROUNDS and lists the eight valid names. |
| `63911ef241cbdded` | fixed | `crates/squad-protocol/src/parser/errors.rs:207` | The direct debate diagnostic explains how to name two members. |
| `eb18f8f6c552e4b6` | fixed | `crates/squad-protocol/src/parser/parser.rs:705` | Missing export scope produces export help and a room example. |
| `39701da819b2efaf` | fixed | `crates/squad-protocol/src/parser/errors.rs:399` | The slash diagnostic suggests /answer for this input. |
| `7cc15fb00d2c11ee` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `b656a38b86bc2ac4` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `4bc5c86090b75fe2` | fixed | `crates/squad-protocol/src/config.rs:417` | The built-in roster has seven members. Judging is automatic. |
| `ecaea1190c185181` | fixed | `crates/squad-protocol/src/config.rs:417` | Excluding muse leaves six of seven default entrants. |
| `80644fa1b8740aee` | fixed | `crates/squad-protocol/src/parser/parser.rs:374` | The tournament diagnostic includes the entrant count and recovery guidance. |
| `3cb321711b0c8020` | fixed | `crates/squad-protocol/src/config.rs:417` | Excluding muse leaves six question-first debate candidates. |
| `0298b92970b680f4` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `b000422781396779` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `ce52cc2600a0321a` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `9a90020f1429c6e1` | fixed | `crates/squad-protocol/src/parser/parser.rs:19` | The range diagnostic is followed by a /set example using the default value. |
| `2f362fcd0fc1ade0` | fixed | `crates/squad-core/src/router/probe.rs:159` | The parser keeps seven selections. The engine removes the last participant for an odd count. |
| `7f9c6ac9fcc5de55` | fixed | `crates/squad-core/src/router/probe.rs:159` | Excluding muse leaves an even count, so everyone participates. |
| `8768fe75888cab38` | fixed | `crates/squad-protocol/src/parser/errors.rs:247` | The probe diagnostic explains the separate judge, retry, and odd-count rule. |
| `12d8ae65b58dcca2` | fixed | `crates/squad-protocol/src/parser/parser.rs:114` | Assignments stage before rendering and any invalid assignment aborts the submission. |
| `87d873f1ec6be368` | fixed | `crates/squad-protocol/src/parser/parser.rs:1302` | Quoted sources count toward the same total and can supply all sources. |
