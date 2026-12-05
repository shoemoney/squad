# End-to-end release feature inventory

Generated from the compiled argument parser and registries plus production source reads.
Regenerate: see [runner instructions](../../scripts/e2e/README.md). GAP is never counted as proof.
The process runner reports actual PASS/FAIL/XFAIL/GAP separately from this coverage assignment.
TUI and MCP/data evidence is owned by the linked sibling inventories.

| ID | Feature | Defined at | Owner | End-to-end proof |
| --- | --- | --- | --- | --- |
| `cli.alias.squad.force-ping` | squad --force-ping | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::network_policy` |
| `cli.alias.squad.mcp.mcp-http` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.alias.squad.skip-ping` | squad --skip-ping | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::network_policy` |
| `cli.arg.squad.bus_log` | squad --bus-log | [crates/squad-cli/src/args.rs:60](../../crates/squad-cli/src/args.rs#L60) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.bus_log_bodies` | squad --bus-log-bodies | [crates/squad-cli/src/args.rs:63](../../crates/squad-cli/src/args.rs#L63) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.catalog.help` | squad catalog --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.catalog.prove.cheap` | squad catalog prove --cheap | [crates/squad-cli/src/args.rs:1078](../../crates/squad-cli/src/args.rs#L1078) | cli | `scripts/e2e/suite.py::catalog_proof` |
| `cli.arg.squad.catalog.prove.free` | squad catalog prove --free | [crates/squad-cli/src/args.rs:1075](../../crates/squad-cli/src/args.rs#L1075) | cli | `scripts/e2e/suite.py::catalog_free` |
| `cli.arg.squad.catalog.prove.help` | squad catalog prove --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.catalog.prove.max_usd` | squad catalog prove --max-usd | [crates/squad-cli/src/args.rs:381](../../crates/squad-cli/src/args.rs#L381) | cli | `scripts/e2e/suite.py::catalog_proof` |
| `cli.arg.squad.catalog.prove.model_ids` | squad catalog prove &lt;model_ids&gt; | [crates/squad-cli/src/args.rs:1081](../../crates/squad-cli/src/args.rs#L1081) | cli | `scripts/e2e/suite.py::catalog_proof` |
| `cli.arg.squad.catalog.prove.version` | squad catalog prove --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.catalog.refresh` | squad catalog --refresh | [crates/squad-cli/src/args.rs:309](../../crates/squad-cli/src/args.rs#L309) | cli | `scripts/e2e/suite.py::network_policy` |
| `cli.arg.squad.catalog.version` | squad catalog --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.completions.help` | squad completions --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.completions.shell` | squad completions &lt;shell&gt; | [crates/squad-cli/src/args.rs:252](../../crates/squad-cli/src/args.rs#L252) | cli | `scripts/e2e/suite.py::completions` |
| `cli.arg.squad.completions.version` | squad completions --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.data_dir` | squad --data-dir | [crates/squad-cli/src/args.rs:57](../../crates/squad-cli/src/args.rs#L57) | cli | `scripts/e2e/suite.py::configuration` |
| `cli.arg.squad.doctor.env` | squad doctor --env | [crates/squad-cli/src/args.rs:85](../../crates/squad-cli/src/args.rs#L85) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.arg.squad.doctor.help` | squad doctor --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.doctor.online` | squad doctor --online | [crates/squad-cli/src/args.rs:339](../../crates/squad-cli/src/args.rs#L339) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.arg.squad.doctor.setup_status` | squad doctor --setup-status | [crates/squad-cli/src/args.rs:342](../../crates/squad-cli/src/args.rs#L342) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.arg.squad.doctor.version` | squad doctor --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.env_file` | squad --env-file | [crates/squad-cli/src/args.rs:54](../../crates/squad-cli/src/args.rs#L54) | cli | `scripts/e2e/suite.py::configuration` |
| `cli.arg.squad.expert` | — | — | tui | [tui owner evidence](features-tui.md) |
| `cli.arg.squad.export.bass_ackwards_prd.help` | squad export bass_ackwards_prd --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.bass_ackwards_prd.id` | squad export bass_ackwards_prd &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_bass_ackwards_prd` |
| `cli.arg.squad.export.bass_ackwards_prd.version` | squad export bass_ackwards_prd --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.blow_it_up.help` | squad export blow_it_up --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.blow_it_up.id` | squad export blow_it_up &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_blow_it_up` |
| `cli.arg.squad.export.blow_it_up.version` | squad export blow_it_up --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.census.help` | squad export census --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.census.id` | squad export census &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_census` |
| `cli.arg.squad.export.census.version` | squad export census --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.crosscheck.help` | squad export crosscheck --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.crosscheck.id` | squad export crosscheck &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_crosscheck` |
| `cli.arg.squad.export.crosscheck.version` | squad export crosscheck --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.debate.help` | squad export debate --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.debate.id` | squad export debate &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_debate` |
| `cli.arg.squad.export.debate.version` | squad export debate --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.debug.help` | squad export debug --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.debug.id` | squad export debug &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_debug` |
| `cli.arg.squad.export.debug.version` | squad export debug --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.decide.help` | squad export decide --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.decide.id` | squad export decide &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_decide` |
| `cli.arg.squad.export.decide.version` | squad export decide --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.forecast.help` | squad export forecast --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.forecast.id` | squad export forecast &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_forecast` |
| `cli.arg.squad.export.forecast.version` | squad export forecast --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.forge.help` | squad export forge --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.forge.id` | squad export forge &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_forge` |
| `cli.arg.squad.export.forge.version` | squad export forge --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.grill.help` | squad export grill --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.grill.id` | squad export grill &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_grill` |
| `cli.arg.squad.export.grill.version` | squad export grill --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.help` | squad export --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.negative_nancy.help` | squad export negative_nancy --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.negative_nancy.id` | squad export negative_nancy &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_negative_nancy` |
| `cli.arg.squad.export.negative_nancy.version` | squad export negative_nancy --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.negotiate.help` | squad export negotiate --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.negotiate.id` | squad export negotiate &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_negotiate` |
| `cli.arg.squad.export.negotiate.version` | squad export negotiate --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.output` | squad export --output / -o | [crates/squad-cli/src/args.rs:470](../../crates/squad-cli/src/args.rs#L470) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.export.probe.help` | squad export probe --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.probe.id` | squad export probe &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_probe` |
| `cli.arg.squad.export.probe.version` | squad export probe --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.rank.help` | squad export rank --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.rank.id` | squad export rank &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_rank` |
| `cli.arg.squad.export.rank.version` | squad export rank --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.readback.help` | squad export readback --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.readback.id` | squad export readback &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_readback` |
| `cli.arg.squad.export.readback.version` | squad export readback --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.room.help` | squad export room --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.room.version` | squad export room --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.survey.help` | squad export survey --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.survey.id` | squad export survey &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_survey` |
| `cli.arg.squad.export.survey.version` | squad export survey --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.tournament.help` | squad export tournament --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.tournament.id` | squad export tournament &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_tournament` |
| `cli.arg.squad.export.tournament.version` | squad export tournament --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.trace.help` | squad export trace --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.trace.id` | squad export trace &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_trace` |
| `cli.arg.squad.export.trace.version` | squad export trace --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.tune.help` | squad export tune --help / -h | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.tune.id` | squad export tune &lt;id&gt; | [crates/squad-cli/src/args.rs:498](../../crates/squad-cli/src/args.rs#L498) | cli | `scripts/e2e/suite.py::mode_tune` |
| `cli.arg.squad.export.tune.version` | squad export tune --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.export.version` | squad export --version / -V | [crates/squad-cli/src/args.rs:468](../../crates/squad-cli/src/args.rs#L468) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.force_ping` | squad --ping | [crates/squad-cli/src/args.rs:48](../../crates/squad-cli/src/args.rs#L48) | cli | `scripts/e2e/suite.py::network_policy` |
| `cli.arg.squad.guided` | — | — | tui | [tui owner evidence](features-tui.md) |
| `cli.arg.squad.help` | squad --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.json` | squad --json | [crates/squad-cli/src/args.rs:17](../../crates/squad-cli/src/args.rs#L17) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.man.help` | squad man --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.man.version` | squad man --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.mcp.allow_path` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.allow_remote` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.allow_self_confirm` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.help` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.http` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.oauth_audience` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.oauth_issuer` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.oauth_subject` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.public_url` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.token_file` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp.version` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.mcp_http` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.arg.squad.models.help` | squad models --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.models.version` | squad models --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.modes.help` | squad modes --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.modes.version` | squad modes --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.no_catalog_update` | squad --no-catalog-update | [crates/squad-cli/src/args.rs:66](../../crates/squad-cli/src/args.rs#L66) | cli | `scripts/e2e/suite.py::network_policy` |
| `cli.arg.squad.ping.help` | squad ping --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.ping.version` | squad ping --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.ping.yes` | squad ping --yes | [crates/squad-cli/src/args.rs:290](../../crates/squad-cli/src/args.rs#L290) | cli | `scripts/e2e/suite.py::ping_review` |
| `cli.arg.squad.plain` | squad --plain | [crates/squad-cli/src/args.rs:20](../../crates/squad-cli/src/args.rs#L20) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.quiet` | squad --quiet | [crates/squad-cli/src/args.rs:23](../../crates/squad-cli/src/args.rs#L23) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.resume` | squad --resume / -r | [crates/squad-cli/src/args.rs:51](../../crates/squad-cli/src/args.rs#L51) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.run.help` | squad run --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.run.plan.file` | squad run plan --file | [crates/squad-cli/src/args.rs:54](../../crates/squad-cli/src/args.rs#L54) | cli | `scripts/e2e/suite.py::plan` |
| `cli.arg.squad.run.plan.goal` | squad run plan &lt;goal&gt; | [crates/squad-cli/src/args.rs:1120](../../crates/squad-cli/src/args.rs#L1120) | cli | `scripts/e2e/suite.py::plan` |
| `cli.arg.squad.run.plan.help` | squad run plan --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.run.plan.max_usd` | squad run plan --max-usd | [crates/squad-cli/src/args.rs:381](../../crates/squad-cli/src/args.rs#L381) | cli | `scripts/e2e/suite.py::cost_admission` |
| `cli.arg.squad.run.plan.output` | squad run plan --output / -o | [crates/squad-cli/src/args.rs:426](../../crates/squad-cli/src/args.rs#L426) | cli | `scripts/e2e/suite.py::plan` |
| `cli.arg.squad.run.plan.start_over` | squad run plan --start-over | [crates/squad-cli/src/args.rs:1117](../../crates/squad-cli/src/args.rs#L1117) | cli | `scripts/e2e/suite.py::plan` |
| `cli.arg.squad.run.plan.version` | squad run plan --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.run.plan.yes` | squad run plan --yes | [crates/squad-cli/src/args.rs:290](../../crates/squad-cli/src/args.rs#L290) | cli | `scripts/e2e/suite.py::plan_question_scope` |
| `cli.arg.squad.run.plan.yes_paid` | squad run plan --yes-paid | [crates/squad-cli/src/args.rs:384](../../crates/squad-cli/src/args.rs#L384) | cli | `scripts/e2e/suite.py::plan` |
| `cli.arg.squad.run.version` | squad run --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.send.cancel_question` | squad send --cancel-question | [crates/squad-cli/src/args.rs:401](../../crates/squad-cli/src/args.rs#L401) | cli | `scripts/e2e/suite.py::question_review` |
| `cli.arg.squad.send.confirm_question` | squad send --confirm-question | [crates/squad-cli/src/args.rs:398](../../crates/squad-cli/src/args.rs#L398) | cli | `scripts/e2e/suite.py::question_review` |
| `cli.arg.squad.send.file` | squad send --file | [crates/squad-cli/src/args.rs:54](../../crates/squad-cli/src/args.rs#L54) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.send.help` | squad send --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.send.max_usd` | squad send --max-usd | [crates/squad-cli/src/args.rs:381](../../crates/squad-cli/src/args.rs#L381) | cli | `scripts/e2e/suite.py::cost_admission` |
| `cli.arg.squad.send.message` | squad send &lt;message&gt; | [crates/squad-cli/src/args.rs:395](../../crates/squad-cli/src/args.rs#L395) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.send.no_wait` | squad send --no-wait | [crates/squad-cli/src/args.rs:419](../../crates/squad-cli/src/args.rs#L419) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.send.quote` | squad send --quote | [crates/squad-cli/src/args.rs:407](../../crates/squad-cli/src/args.rs#L407) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.send.tournament_entry_tokens` | squad send --tournament-entry-tokens | [crates/squad-cli/src/args.rs:387](../../crates/squad-cli/src/args.rs#L387) | cli | `scripts/e2e/suite.py::mode_tournament` |
| `cli.arg.squad.send.verbose` | squad send --verbose | [crates/squad-cli/src/args.rs:416](../../crates/squad-cli/src/args.rs#L416) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.arg.squad.send.version` | squad send --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.send.yes` | squad send --yes | [crates/squad-cli/src/args.rs:290](../../crates/squad-cli/src/args.rs#L290) | cli | `scripts/e2e/suite.py::budgets` |
| `cli.arg.squad.send.yes_paid` | squad send --yes-paid | [crates/squad-cli/src/args.rs:384](../../crates/squad-cli/src/args.rs#L384) | cli | `scripts/e2e/suite.py::cost_admission` |
| `cli.arg.squad.sessions.delete.help` | squad sessions delete --help / -h | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.delete.id` | squad sessions delete &lt;id&gt; | [crates/squad-cli/src/args.rs:1203](../../crates/squad-cli/src/args.rs#L1203) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.arg.squad.sessions.delete.version` | squad sessions delete --version / -V | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.delete.with_files` | squad sessions delete --with-files | [crates/squad-cli/src/args.rs:1209](../../crates/squad-cli/src/args.rs#L1209) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.arg.squad.sessions.delete.yes` | squad sessions delete --yes | [crates/squad-cli/src/args.rs:1206](../../crates/squad-cli/src/args.rs#L1206) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.arg.squad.sessions.help` | squad sessions --help / -h | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.list.help` | squad sessions list --help / -h | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.list.version` | squad sessions list --version / -V | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.recover.action` | squad sessions recover --action | [crates/squad-cli/src/args.rs:1167](../../crates/squad-cli/src/args.rs#L1167) | cli | `scripts/e2e/suite.py::session_recover` |
| `cli.arg.squad.sessions.recover.help` | squad sessions recover --help / -h | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.recover.id` | squad sessions recover &lt;id&gt; | [crates/squad-cli/src/args.rs:1164](../../crates/squad-cli/src/args.rs#L1164) | cli | `scripts/e2e/suite.py::session_recover` |
| `cli.arg.squad.sessions.recover.version` | squad sessions recover --version / -V | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.recover.with_files` | squad sessions recover --with-files | [crates/squad-cli/src/args.rs:1170](../../crates/squad-cli/src/args.rs#L1170) | cli | `scripts/e2e/suite.py::session_recover` |
| `cli.arg.squad.sessions.rename-member.help` | squad sessions rename-member --help / -h | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.rename-member.id` | squad sessions rename-member &lt;id&gt; | [crates/squad-cli/src/args.rs:1164](../../crates/squad-cli/src/args.rs#L1164) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.arg.squad.sessions.rename-member.new` | squad sessions rename-member &lt;new&gt; | [crates/squad-cli/src/args.rs:1195](../../crates/squad-cli/src/args.rs#L1195) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.arg.squad.sessions.rename-member.old` | squad sessions rename-member &lt;old&gt; | [crates/squad-cli/src/args.rs:1193](../../crates/squad-cli/src/args.rs#L1193) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.arg.squad.sessions.rename-member.version` | squad sessions rename-member --version / -V | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.rename.help` | squad sessions rename --help / -h | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.rename.id` | squad sessions rename &lt;id&gt; | [crates/squad-cli/src/args.rs:1181](../../crates/squad-cli/src/args.rs#L1181) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.arg.squad.sessions.rename.name` | squad sessions rename &lt;name&gt; | [crates/squad-cli/src/args.rs:1183](../../crates/squad-cli/src/args.rs#L1183) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.arg.squad.sessions.rename.version` | squad sessions rename --version / -V | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.sessions.version` | squad sessions --version / -V | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.setup.help` | squad setup --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.setup.version` | squad setup --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.skip_ping` | squad --no-ping | [crates/squad-cli/src/args.rs:40](../../crates/squad-cli/src/args.rs#L40) | cli | `scripts/e2e/suite.py::network_policy` |
| `cli.arg.squad.theme` | — | — | tui | [tui owner evidence](features-tui.md) |
| `cli.arg.squad.theme.help` | squad theme --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.theme.list.help` | squad theme list --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.theme.list.version` | squad theme list --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.theme.new.from` | squad theme new --from | [crates/squad-cli/src/args.rs:1060](../../crates/squad-cli/src/args.rs#L1060) | cli | `scripts/e2e/suite.py::themes` |
| `cli.arg.squad.theme.new.help` | squad theme new --help / -h | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.theme.new.name` | squad theme new &lt;name&gt; | [crates/squad-cli/src/args.rs:1056](../../crates/squad-cli/src/args.rs#L1056) | cli | `scripts/e2e/suite.py::themes` |
| `cli.arg.squad.theme.new.version` | squad theme new --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.theme.version` | squad theme --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.arg.squad.version` | squad --version / -V | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad` | — | — | tui | [tui owner evidence](features-tui.md) |
| `cli.command.squad.catalog` | squad catalog | [crates/squad-cli/src/args.rs:306](../../crates/squad-cli/src/args.rs#L306) | cli | `scripts/e2e/suite.py::models_catalog` |
| `cli.command.squad.catalog.help` | squad catalog help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.catalog.help.help` | squad catalog help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.catalog.help.prove` | squad catalog help prove | [crates/squad-cli/src/args.rs:1072](../../crates/squad-cli/src/args.rs#L1072) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.catalog.prove` | squad catalog prove | [crates/squad-cli/src/args.rs:1072](../../crates/squad-cli/src/args.rs#L1072) | cli | `scripts/e2e/suite.py::catalog_proof` |
| `cli.command.squad.completions` | squad completions | [crates/squad-cli/src/args.rs:249](../../crates/squad-cli/src/args.rs#L249) | cli | `scripts/e2e/suite.py::completions` |
| `cli.command.squad.doctor` | squad doctor | [crates/squad-cli/src/args.rs:333](../../crates/squad-cli/src/args.rs#L333) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.command.squad.export` | squad export | [crates/squad-cli/src/args.rs:301](../../crates/squad-cli/src/args.rs#L301) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.command.squad.export.bass_ackwards_prd` | squad export bass_ackwards_prd | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_bass_ackwards_prd` |
| `cli.command.squad.export.blow_it_up` | squad export blow_it_up | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_blow_it_up` |
| `cli.command.squad.export.census` | squad export census | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_census` |
| `cli.command.squad.export.crosscheck` | squad export crosscheck | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_crosscheck` |
| `cli.command.squad.export.debate` | squad export debate | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_debate` |
| `cli.command.squad.export.debug` | squad export debug | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_debug` |
| `cli.command.squad.export.decide` | squad export decide | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_decide` |
| `cli.command.squad.export.forecast` | squad export forecast | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_forecast` |
| `cli.command.squad.export.forge` | squad export forge | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_forge` |
| `cli.command.squad.export.grill` | squad export grill | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_grill` |
| `cli.command.squad.export.help` | squad export help | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.bass_ackwards_prd` | squad export help bass_ackwards_prd | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.blow_it_up` | squad export help blow_it_up | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.census` | squad export help census | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.crosscheck` | squad export help crosscheck | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.debate` | squad export help debate | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.debug` | squad export help debug | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.decide` | squad export help decide | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.forecast` | squad export help forecast | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.forge` | squad export help forge | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.grill` | squad export help grill | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.help` | squad export help help | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.negative_nancy` | squad export help negative_nancy | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.negotiate` | squad export help negotiate | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.probe` | squad export help probe | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.rank` | squad export help rank | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.readback` | squad export help readback | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.room` | squad export help room | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.survey` | squad export help survey | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.tournament` | squad export help tournament | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.trace` | squad export help trace | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.help.tune` | squad export help tune | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.export.negative_nancy` | squad export negative_nancy | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_negative_nancy` |
| `cli.command.squad.export.negotiate` | squad export negotiate | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_negotiate` |
| `cli.command.squad.export.probe` | squad export probe | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_probe` |
| `cli.command.squad.export.rank` | squad export rank | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_rank` |
| `cli.command.squad.export.readback` | squad export readback | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_readback` |
| `cli.command.squad.export.room` | squad export room | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.command.squad.export.survey` | squad export survey | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_survey` |
| `cli.command.squad.export.tournament` | squad export tournament | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_tournament` |
| `cli.command.squad.export.trace` | squad export trace | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_trace` |
| `cli.command.squad.export.tune` | squad export tune | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::mode_tune` |
| `cli.command.squad.help` | squad help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.catalog` | squad help catalog | [crates/squad-cli/src/args.rs:306](../../crates/squad-cli/src/args.rs#L306) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.catalog.prove` | squad help catalog prove | [crates/squad-cli/src/args.rs:1072](../../crates/squad-cli/src/args.rs#L1072) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.completions` | squad help completions | [crates/squad-cli/src/args.rs:249](../../crates/squad-cli/src/args.rs#L249) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.doctor` | squad help doctor | [crates/squad-cli/src/args.rs:333](../../crates/squad-cli/src/args.rs#L333) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export` | squad help export | [crates/squad-cli/src/args.rs:301](../../crates/squad-cli/src/args.rs#L301) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.bass_ackwards_prd` | squad help export bass_ackwards_prd | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.blow_it_up` | squad help export blow_it_up | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.census` | squad help export census | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.crosscheck` | squad help export crosscheck | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.debate` | squad help export debate | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.debug` | squad help export debug | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.decide` | squad help export decide | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.forecast` | squad help export forecast | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.forge` | squad help export forge | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.grill` | squad help export grill | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.negative_nancy` | squad help export negative_nancy | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.negotiate` | squad help export negotiate | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.probe` | squad help export probe | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.rank` | squad help export rank | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.readback` | squad help export readback | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.room` | squad help export room | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.survey` | squad help export survey | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.tournament` | squad help export tournament | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.trace` | squad help export trace | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.export.tune` | squad help export tune | [crates/squad-cli/src/args.rs:431](../../crates/squad-cli/src/args.rs#L431) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.help` | squad help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.man` | squad help man | [crates/squad-cli/src/args.rs:256](../../crates/squad-cli/src/args.rs#L256) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.mcp` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.command.squad.help.models` | squad help models | [crates/squad-cli/src/args.rs:317](../../crates/squad-cli/src/args.rs#L317) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.modes` | squad help modes | [crates/squad-cli/src/args.rs:260](../../crates/squad-cli/src/args.rs#L260) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.ping` | squad help ping | [crates/squad-cli/src/args.rs:287](../../crates/squad-cli/src/args.rs#L287) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.run` | squad help run | [crates/squad-cli/src/args.rs:263](../../crates/squad-cli/src/args.rs#L263) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.run.plan` | squad help run plan | [crates/squad-cli/src/args.rs:1102](../../crates/squad-cli/src/args.rs#L1102) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.send` | squad help send | [crates/squad-cli/src/args.rs:296](../../crates/squad-cli/src/args.rs#L296) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.sessions` | squad help sessions | [crates/squad-cli/src/args.rs:322](../../crates/squad-cli/src/args.rs#L322) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.sessions.delete` | squad help sessions delete | [crates/squad-cli/src/args.rs:1201](../../crates/squad-cli/src/args.rs#L1201) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.sessions.list` | squad help sessions list | [crates/squad-cli/src/args.rs:1174](../../crates/squad-cli/src/args.rs#L1174) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.sessions.recover` | squad help sessions recover | [crates/squad-cli/src/args.rs:1162](../../crates/squad-cli/src/args.rs#L1162) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.sessions.rename` | squad help sessions rename | [crates/squad-cli/src/args.rs:1179](../../crates/squad-cli/src/args.rs#L1179) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.sessions.rename-member` | squad help sessions rename-member | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.setup` | squad help setup | [crates/squad-cli/src/args.rs:279](../../crates/squad-cli/src/args.rs#L279) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.theme` | squad help theme | [crates/squad-cli/src/args.rs:271](../../crates/squad-cli/src/args.rs#L271) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.theme.list` | squad help theme list | [crates/squad-cli/src/args.rs:11](../../crates/squad-cli/src/args.rs#L11) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.help.theme.new` | squad help theme new | [crates/squad-cli/src/args.rs:1055](../../crates/squad-cli/src/args.rs#L1055) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.man` | squad man | [crates/squad-cli/src/args.rs:256](../../crates/squad-cli/src/args.rs#L256) | cli | `scripts/e2e/suite.py::manual` |
| `cli.command.squad.mcp` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `cli.command.squad.models` | squad models | [crates/squad-cli/src/args.rs:317](../../crates/squad-cli/src/args.rs#L317) | cli | `scripts/e2e/suite.py::models_catalog` |
| `cli.command.squad.modes` | squad modes | [crates/squad-cli/src/args.rs:260](../../crates/squad-cli/src/args.rs#L260) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.ping` | squad ping | [crates/squad-cli/src/args.rs:287](../../crates/squad-cli/src/args.rs#L287) | cli | `scripts/e2e/suite.py::ping_review` |
| `cli.command.squad.run` | squad run | [crates/squad-cli/src/args.rs:263](../../crates/squad-cli/src/args.rs#L263) | cli | `scripts/e2e/suite.py::plan` |
| `cli.command.squad.run.help` | squad run help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.run.help.help` | squad run help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.run.help.plan` | squad run help plan | [crates/squad-cli/src/args.rs:1102](../../crates/squad-cli/src/args.rs#L1102) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.run.plan` | squad run plan | [crates/squad-cli/src/args.rs:1102](../../crates/squad-cli/src/args.rs#L1102) | cli | `scripts/e2e/suite.py::plan` |
| `cli.command.squad.send` | squad send | [crates/squad-cli/src/args.rs:296](../../crates/squad-cli/src/args.rs#L296) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.command.squad.sessions` | squad sessions | [crates/squad-cli/src/args.rs:322](../../crates/squad-cli/src/args.rs#L322) | cli | `scripts/e2e/suite.py::sessions` |
| `cli.command.squad.sessions.delete` | squad sessions delete | [crates/squad-cli/src/args.rs:1201](../../crates/squad-cli/src/args.rs#L1201) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.command.squad.sessions.help` | squad sessions help | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.help.delete` | squad sessions help delete | [crates/squad-cli/src/args.rs:1201](../../crates/squad-cli/src/args.rs#L1201) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.help.help` | squad sessions help help | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.help.list` | squad sessions help list | [crates/squad-cli/src/args.rs:1174](../../crates/squad-cli/src/args.rs#L1174) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.help.recover` | squad sessions help recover | [crates/squad-cli/src/args.rs:1162](../../crates/squad-cli/src/args.rs#L1162) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.help.rename` | squad sessions help rename | [crates/squad-cli/src/args.rs:1179](../../crates/squad-cli/src/args.rs#L1179) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.help.rename-member` | squad sessions help rename-member | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.sessions.list` | squad sessions list | [crates/squad-cli/src/args.rs:1174](../../crates/squad-cli/src/args.rs#L1174) | cli | `scripts/e2e/suite.py::sessions` |
| `cli.command.squad.sessions.recover` | squad sessions recover | [crates/squad-cli/src/args.rs:1162](../../crates/squad-cli/src/args.rs#L1162) | cli | `scripts/e2e/suite.py::session_recover` |
| `cli.command.squad.sessions.rename` | squad sessions rename | [crates/squad-cli/src/args.rs:1179](../../crates/squad-cli/src/args.rs#L1179) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.command.squad.sessions.rename-member` | squad sessions rename-member | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.command.squad.setup` | — | — | tui | [tui owner evidence](features-tui.md) |
| `cli.command.squad.theme` | squad theme | [crates/squad-cli/src/args.rs:271](../../crates/squad-cli/src/args.rs#L271) | cli | `scripts/e2e/suite.py::themes` |
| `cli.command.squad.theme.help` | squad theme help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.theme.help.help` | squad theme help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.theme.help.list` | squad theme help list | [crates/squad-cli/src/args.rs:11](../../crates/squad-cli/src/args.rs#L11) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.theme.help.new` | squad theme help new | [crates/squad-cli/src/args.rs:1055](../../crates/squad-cli/src/args.rs#L1055) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.command.squad.theme.list` | squad theme list | [crates/squad-cli/src/args.rs:11](../../crates/squad-cli/src/args.rs#L11) | cli | `scripts/e2e/suite.py::themes` |
| `cli.command.squad.theme.new` | squad theme new | [crates/squad-cli/src/args.rs:1055](../../crates/squad-cli/src/args.rs#L1055) | cli | `scripts/e2e/suite.py::themes` |
| `cli.completions` | Generate Bash, Zsh, Fish, PowerShell and Elvish completions | [crates/squad-cli/src/args.rs:244](../../crates/squad-cli/src/args.rs#L244) | cli | `scripts/e2e/suite.py::completions` |
| `cli.doctor.census-passes` | Doctor: CENSUS_PASSES | [crates/squad-cli/src/doctor.rs:259](../../crates/squad-cli/src/doctor.rs#L259) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.configuration` | Doctor: Configuration | [crates/squad-cli/src/doctor.rs:104](../../crates/squad-cli/src/doctor.rs#L104) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.credential-presence` | Doctor: Credential presence | [crates/squad-cli/src/doctor.rs:170](../../crates/squad-cli/src/doctor.rs#L170) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.daily-accounting` | Doctor: Daily accounting | [crates/squad-cli/src/doctor.rs:1](../../crates/squad-cli/src/doctor.rs#L1) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.data-directory` | Doctor: Data directory | [crates/squad-cli/src/doctor.rs:186](../../crates/squad-cli/src/doctor.rs#L186) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.data-directory-mode` | Doctor: Data directory mode | [crates/squad-cli/src/doctor.rs:200](../../crates/squad-cli/src/doctor.rs#L200) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.diagnostics` | Doctor: Diagnostics | [crates/squad-cli/src/doctor.rs:271](../../crates/squad-cli/src/doctor.rs#L271) | cli | `scripts/e2e/suite.py::doctor_faults` |
| `cli.doctor.logging` | Doctor: Logging | [crates/squad-cli/src/doctor.rs:298](../../crates/squad-cli/src/doctor.rs#L298) | cli | `scripts/e2e/suite.py::doctor_faults` |
| `cli.doctor.model-identity` | Doctor: Model identity | [crates/squad-cli/src/doctor.rs:1](../../crates/squad-cli/src/doctor.rs#L1) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.model-resolution` | Doctor: Model resolution | [crates/squad-cli/src/doctor.rs:284](../../crates/squad-cli/src/doctor.rs#L284) | cli | `scripts/e2e/suite.py::doctor_faults` |
| `cli.doctor.online-checks` | Doctor: Online checks | [crates/squad-cli/src/main.rs:960](../../crates/squad-cli/src/main.rs#L960) | cli | `scripts/e2e/suite.py::doctor_faults` |
| `cli.doctor.openrouter-key-validity` | Doctor: OpenRouter key validity | [crates/squad-cli/src/doctor.rs:376](../../crates/squad-cli/src/doctor.rs#L376) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.openrouter-reachability` | Doctor: OpenRouter reachability | [crates/squad-cli/src/doctor.rs:375](../../crates/squad-cli/src/doctor.rs#L375) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.overall` | Doctor: Overall | [crates/squad-cli/src/doctor.rs:312](../../crates/squad-cli/src/doctor.rs#L312) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.prompt-pack` | Doctor: Prompt pack | [crates/squad-cli/src/doctor.rs:158](../../crates/squad-cli/src/doctor.rs#L158) | cli | `scripts/e2e/suite.py::environment` |
| `cli.doctor.storage` | Doctor: Storage | [crates/squad-cli/src/doctor.rs:1](../../crates/squad-cli/src/doctor.rs#L1) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.store-integrity` | Doctor: Store integrity | [crates/squad-cli/src/doctor.rs:1](../../crates/squad-cli/src/doctor.rs#L1) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.terminal-capabilities` | Doctor: Terminal capabilities | [crates/squad-cli/src/doctor.rs:240](../../crates/squad-cli/src/doctor.rs#L240) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.doctor.working-directory-environment-file` | Doctor: Working-directory environment file | [crates/squad-cli/src/doctor.rs:129](../../crates/squad-cli/src/doctor.rs#L129) | cli | `scripts/e2e/suite.py::configuration` |
| `cli.exit.0` | Success | [crates/squad-cli/src/main.rs:86](../../crates/squad-cli/src/main.rs#L86) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.exit.1` | Operation failure or human intervention required | [crates/squad-cli/src/send.rs:735](../../crates/squad-cli/src/send.rs#L735) | cli | `scripts/e2e/suite.py::mode_debug` |
| `cli.exit.130` | Interrupted | [crates/squad-cli/src/send.rs:816](../../crates/squad-cli/src/send.rs#L816) | cli | `scripts/e2e/suite.py::interrupt` |
| `cli.exit.2` | Usage error | [crates/squad-cli/src/args.rs:11](../../crates/squad-cli/src/args.rs#L11) | cli | `scripts/e2e/suite.py::invalid_arguments` |
| `cli.exit.3` | Configuration or credentials | [crates/squad-cli/src/explain.rs:12](../../crates/squad-cli/src/explain.rs#L12) | cli | `scripts/e2e/suite.py::configuration` |
| `cli.exit.4` | Storage or session failure | [crates/squad-cli/src/explain.rs:12](../../crates/squad-cli/src/explain.rs#L12) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.exit.5` | Provider unavailable | [crates/squad-cli/src/explain.rs:12](../../crates/squad-cli/src/explain.rs#L12) | cli | `scripts/e2e/suite.py::provider_failure` |
| `cli.exit.6` | Budget refusal | [crates/squad-cli/src/explain.rs:12](../../crates/squad-cli/src/explain.rs#L12) | cli | `scripts/e2e/suite.py::budgets` |
| `cli.exit.7` | Account daily free quota paused; reset and resume information retained | [crates/squad-cli/src/send.rs:319](../../crates/squad-cli/src/send.rs#L319) | cli | `scripts/e2e/suite.py::quota_output` |
| `cli.failover` | Judge fallback after provider failure | [crates/squad-core/src/router/blow_it_up.rs:1](../../crates/squad-core/src/router/blow_it_up.rs#L1) | cli | `scripts/e2e/suite.py::failover` |
| `cli.file.buslog` | Private JSONL bus diagnostics | [crates/squad-cli/src/buslog.rs:1](../../crates/squad-cli/src/buslog.rs#L1) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.file.logs` | logs/squad.jsonl | [crates/squad-cli/src/logging.rs:157](../../crates/squad-cli/src/logging.rs#L157) | cli | `scripts/e2e/suite.py::doctor` |
| `cli.file.theme` | themes/&lt;name&gt;.toml | [crates/squad-tui/src/theme/data.rs:363](../../crates/squad-tui/src/theme/data.rs#L363) | cli | `scripts/e2e/suite.py::themes` |
| `cli.input.flag.author` | Human command option --author | [crates/squad-protocol/src/parser/parser.rs:1143](../../crates/squad-protocol/src/parser/parser.rs#L1143) | cli | `scripts/e2e/suite.py::nancy_options` |
| `cli.input.flag.rounds` | Human command option --rounds | [crates/squad-protocol/src/parser/parser.rs:1143](../../crates/squad-protocol/src/parser/parser.rs#L1143) | cli | `scripts/e2e/suite.py::nancy_options` |
| `cli.non-tty` | Refuse fullscreen startup without a TTY, before configuration or storage | [crates/squad-cli/src/main.rs:238](../../crates/squad-cli/src/main.rs#L238) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.output.jsonl` | Versioned JSON lines | [crates/squad-cli/src/output.rs:62](../../crates/squad-cli/src/output.rs#L62) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.output.markdown` | Markdown export | [crates/squad-cli/src/export.rs:6](../../crates/squad-cli/src/export.rs#L6) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.output.notices` | JSON and quiet suppress writer and upgrade prose while human notices remain visible | [crates/squad-cli/src/main.rs:600](../../crates/squad-cli/src/main.rs#L600) | cli | `scripts/e2e/suite.py::notice_channels` |
| `cli.output.text` | Human text | [crates/squad-cli/src/output.rs:62](../../crates/squad-cli/src/output.rs#L62) | cli | `scripts/e2e/suite.py::discovery` |
| `cli.precedence` | Flag &gt; process &gt; selected config &gt; default | [crates/squad-protocol/src/config.rs:621](../../crates/squad-protocol/src/config.rs#L621) | cli | `scripts/e2e/suite.py::configuration` |
| `cli.quota.pause-resume` | Quota text/JSON/quiet channels and saved-output resume contract | [crates/squad-cli/src/output.rs:180](../../crates/squad-cli/src/output.rs#L180) | cli | `scripts/e2e/suite.py::quota_output` |
| `cli.resume` | Resume newest, UUID or unique prefix | [crates/squad-cli/src/sessions.rs:490](../../crates/squad-cli/src/sessions.rs#L490) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `cli.sessions.delete-confirmation` | Terminal delete confirmation, safe Enter default and explicit --yes for scripts/JSON | [crates/squad-cli/src/main.rs:627](../../crates/squad-cli/src/main.rs#L627) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.sessions.delete-refusals` | Refuse missing/ambiguous selectors and sessions held by another room | [crates/squad-cli/src/sessions.rs:1964](../../crates/squad-cli/src/sessions.rs#L1964) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.sessions.delete-retention` | Retain daily spend and external exports; remove session files only with --with-files | [crates/squad-cli/src/sessions.rs:1964](../../crates/squad-cli/src/sessions.rs#L1964) | cli | `scripts/e2e/suite.py::session_delete` |
| `cli.sessions.rename-validation` | Rename saved sessions without rewriting conversation history; validate names and IDs | [crates/squad-cli/src/sessions.rs:273](../../crates/squad-cli/src/sessions.rs#L273) | cli | `scripts/e2e/suite.py::session_rename` |
| `cli.value.squad.completions.shell.bash` | squad completions &lt;shell&gt; bash | [crates/squad-cli/src/args.rs:252](../../crates/squad-cli/src/args.rs#L252) | cli | `scripts/e2e/suite.py::completions` |
| `cli.value.squad.completions.shell.elvish` | squad completions &lt;shell&gt; elvish | [crates/squad-cli/src/args.rs:252](../../crates/squad-cli/src/args.rs#L252) | cli | `scripts/e2e/suite.py::completions` |
| `cli.value.squad.completions.shell.fish` | squad completions &lt;shell&gt; fish | [crates/squad-cli/src/args.rs:252](../../crates/squad-cli/src/args.rs#L252) | cli | `scripts/e2e/suite.py::completions` |
| `cli.value.squad.completions.shell.powershell` | squad completions &lt;shell&gt; powershell | [crates/squad-cli/src/args.rs:252](../../crates/squad-cli/src/args.rs#L252) | cli | `scripts/e2e/suite.py::completions` |
| `cli.value.squad.completions.shell.zsh` | squad completions &lt;shell&gt; zsh | [crates/squad-cli/src/args.rs:252](../../crates/squad-cli/src/args.rs#L252) | cli | `scripts/e2e/suite.py::completions` |
| `cli.value.squad.sessions.recover.action.finish` | squad sessions recover --action finish | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::session_recover` |
| `cli.value.squad.sessions.recover.action.later` | squad sessions recover --action later | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::session_recover` |
| `cli.value.squad.sessions.recover.action.restore` | squad sessions recover --action restore | [crates/squad-cli/src/args.rs:1157](../../crates/squad-cli/src/args.rs#L1157) | cli | `scripts/e2e/suite.py::session_recover` |
| `env.APPDATA` | APPDATA | [crates/squad-protocol/src/config.rs:456](../../crates/squad-protocol/src/config.rs#L456) | cli | not applicable: Windows is not a supported platform; this variable selects Windows-only paths. |
| `env.CLICOLOR` | CLICOLOR | [crates/squad-cli/src/doctor.rs:34](../../crates/squad-cli/src/doctor.rs#L34) | cli | `scripts/e2e/suite.py::colours` |
| `env.CLICOLOR_FORCE` | CLICOLOR_FORCE | [crates/squad-cli/src/doctor.rs:33](../../crates/squad-cli/src/doctor.rs#L33) | cli | `scripts/e2e/suite.py::colours` |
| `env.COLORFGBG` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.COLORTERM` | COLORTERM | [crates/squad-cli/src/doctor.rs:41](../../crates/squad-cli/src/doctor.rs#L41) | cli | `scripts/e2e/suite.py::colours` |
| `env.DISPLAY` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.FORCE_COLOR` | FORCE_COLOR | [crates/squad-cli/src/doctor.rs:22](../../crates/squad-cli/src/doctor.rs#L22) | cli | `scripts/e2e/suite.py::colours` |
| `env.HOME` | HOME | [crates/squad-protocol/src/config.rs:450](../../crates/squad-protocol/src/config.rs#L450) | cli | `scripts/e2e/suite.py::paths` |
| `env.LANG` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.LC_ALL` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.LC_CTYPE` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.LOCALAPPDATA` | LOCALAPPDATA | [crates/squad-protocol/src/config.rs:460](../../crates/squad-protocol/src/config.rs#L460) | cli | not applicable: Windows is not a supported platform; this variable selects Windows-only paths. |
| `env.NO_COLOR` | NO_COLOR | [crates/squad-protocol/src/config.rs:1019](../../crates/squad-protocol/src/config.rs#L1019) | cli | `scripts/e2e/suite.py::colours` |
| `env.OPENROUTER_API_KEY` | OPENROUTER_API_KEY | [crates/squad-protocol/src/config.rs:618](../../crates/squad-protocol/src/config.rs#L618) | cli | `scripts/e2e/suite.py::configuration` |
| `env.OPENROUTER_BASE_URL` | OPENROUTER_BASE_URL | [crates/squad-protocol/src/config.rs:910](../../crates/squad-protocol/src/config.rs#L910) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `env.PATH` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_ALIAS_CACHE_TTL_SECONDS` | SQUAD_ALIAS_CACHE_TTL_SECONDS | [crates/squad-protocol/src/config.rs:913](../../crates/squad-protocol/src/config.rs#L913) | cli | `scripts/e2e/suite.py::environment_cache` |
| `env.SQUAD_BANNERS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_BUILD_COMMIT` | SQUAD_BUILD_COMMIT | [crates/squad-cli/src/args.rs:9](../../crates/squad-cli/src/args.rs#L9) | cli | `scripts/e2e/suite.py::version_identity` |
| `env.SQUAD_BUILD_DATE` | SQUAD_BUILD_DATE | [crates/squad-cli/src/args.rs:9](../../crates/squad-cli/src/args.rs#L9) | cli | `scripts/e2e/suite.py::version_identity` |
| `env.SQUAD_BUILD_TARGET` | SQUAD_BUILD_TARGET | [crates/squad-cli/src/args.rs:9](../../crates/squad-cli/src/args.rs#L9) | cli | `scripts/e2e/suite.py::version_identity` |
| `env.SQUAD_CATALOG` | SQUAD_CATALOG | [crates/squad-protocol/src/config.rs:609](../../crates/squad-protocol/src/config.rs#L609) | cli | `scripts/e2e/suite.py::network_policy` |
| `env.SQUAD_CENSUS_PASSES` | SQUAD_CENSUS_PASSES | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_CONFIRM_USD` | SQUAD_CONFIRM_USD | [crates/squad-protocol/src/config.rs:869](../../crates/squad-protocol/src/config.rs#L869) | cli | `scripts/e2e/suite.py::ping_review` |
| `env.SQUAD_DAILY_MAX_USD` | SQUAD_DAILY_MAX_USD | [crates/squad-protocol/src/config.rs:861](../../crates/squad-protocol/src/config.rs#L861) | cli | `scripts/e2e/suite.py::budgets` |
| `env.SQUAD_DATA_DIR` | SQUAD_DATA_DIR | [crates/squad-protocol/src/config.rs:625](../../crates/squad-protocol/src/config.rs#L625) | cli | `scripts/e2e/suite.py::configuration` |
| `env.SQUAD_DEBATE_CONFIRM_USD` | SQUAD_DEBATE_CONFIRM_USD | [crates/squad-protocol/src/config.rs:876](../../crates/squad-protocol/src/config.rs#L876) | cli | `scripts/e2e/suite.py::budgets` |
| `env.SQUAD_DEBUG_ROUNDS` | SQUAD_DEBUG_ROUNDS | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_E2E_TASK_PENDING` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `env.SQUAD_FINAL_TURN_WORDS` | SQUAD_FINAL_TURN_WORDS | [crates/squad-protocol/src/config.rs:1000](../../crates/squad-protocol/src/config.rs#L1000) | cli | `scripts/e2e/suite.py::environment_debate` |
| `env.SQUAD_FX` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_FX_DEBUG` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_GRILL_ROUNDS` | SQUAD_GRILL_ROUNDS | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_JUDGE_FALLBACKS` | SQUAD_JUDGE_FALLBACKS | [crates/squad-protocol/src/config.rs:727](../../crates/squad-protocol/src/config.rs#L727) | cli | `scripts/e2e/suite.py::judge_fallback` |
| `env.SQUAD_JUDGE_MODEL` | SQUAD_JUDGE_MODEL | [crates/squad-protocol/src/config.rs:949](../../crates/squad-protocol/src/config.rs#L949) | cli | `scripts/e2e/suite.py::environment_debate` |
| `env.SQUAD_JUDGE_REASONING_EFFORT` | SQUAD_JUDGE_REASONING_EFFORT | [crates/squad-protocol/src/config.rs:958](../../crates/squad-protocol/src/config.rs#L958) | cli | `scripts/e2e/suite.py::environment_debate` |
| `env.SQUAD_LOG_LEVEL` | SQUAD_LOG_LEVEL | [crates/squad-protocol/src/config.rs:1007](../../crates/squad-protocol/src/config.rs#L1007) | cli | `scripts/e2e/suite.py::environment_log` |
| `env.SQUAD_MODEL_<NICK>` | SQUAD_MODEL_&lt;NICK&gt; | [crates/squad-protocol/src/config.rs:567](../../crates/squad-protocol/src/config.rs#L567) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `env.SQUAD_MODEL_PERPLEXITY` | SQUAD_MODEL_PERPLEXITY | [crates/squad-cli/src/main.rs:817](../../crates/squad-cli/src/main.rs#L817) | cli | `scripts/e2e/suite.py::send_resume_export` |
| `env.SQUAD_NEGOTIATE_ROUNDS` | SQUAD_NEGOTIATE_ROUNDS | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_PERSONA_<NICK>` | SQUAD_PERSONA_&lt;NICK&gt; | [crates/squad-protocol/src/config.rs:689](../../crates/squad-protocol/src/config.rs#L689) | cli | `scripts/e2e/suite.py::environment_effects` |
| `env.SQUAD_PING` | SQUAD_PING | [crates/squad-protocol/src/config.rs:919](../../crates/squad-protocol/src/config.rs#L919) | cli | `scripts/e2e/suite.py::network_policy` |
| `env.SQUAD_PING_CACHE_TTL_SECONDS` | SQUAD_PING_CACHE_TTL_SECONDS | [crates/squad-protocol/src/config.rs:929](../../crates/squad-protocol/src/config.rs#L929) | cli | `scripts/e2e/suite.py::network_policy` |
| `env.SQUAD_PING_TIMEOUT_SECONDS` | SQUAD_PING_TIMEOUT_SECONDS | [crates/squad-protocol/src/config.rs:935](../../crates/squad-protocol/src/config.rs#L935) | cli | `scripts/e2e/suite.py::network_policy` |
| `env.SQUAD_PLAIN` | SQUAD_PLAIN | [crates/squad-tui/src/accessibility.rs:15](../../crates/squad-tui/src/accessibility.rs#L15) | cli | `scripts/e2e/suite.py::discovery` |
| `env.SQUAD_PLAN_WORDS` | SQUAD_PLAN_WORDS | [crates/squad-protocol/src/config.rs:1003](../../crates/squad-protocol/src/config.rs#L1003) | cli | `scripts/e2e/suite.py::environment_plan` |
| `env.SQUAD_PRD_HUMAN_REVIEW` | SQUAD_PRD_HUMAN_REVIEW | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_PROMPTS_DIR` | SQUAD_PROMPTS_DIR | [crates/squad-protocol/src/config.rs:901](../../crates/squad-protocol/src/config.rs#L901) | cli | `scripts/e2e/suite.py::environment` |
| `env.SQUAD_READBACK_ROUNDS` | SQUAD_READBACK_ROUNDS | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_REASONING_EFFORT` | SQUAD_REASONING_EFFORT | [crates/squad-protocol/src/config.rs:980](../../crates/squad-protocol/src/config.rs#L980) | cli | `scripts/e2e/suite.py::environment_effects` |
| `env.SQUAD_REASONING_EFFORT_<NICK>` | SQUAD_REASONING_EFFORT_&lt;NICK&gt; | [crates/squad-protocol/src/config.rs:691](../../crates/squad-protocol/src/config.rs#L691) | cli | `scripts/e2e/suite.py::environment_effects` |
| `env.SQUAD_REDUCED_MOTION` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_REVIEW_FAULT` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_REVIEW_FRAMES` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_REVIEW_STATE` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_ROOM_WORDS` | SQUAD_ROOM_WORDS | [crates/squad-protocol/src/config.rs:997](../../crates/squad-protocol/src/config.rs#L997) | cli | `scripts/e2e/suite.py::environment_effects` |
| `env.SQUAD_ROUNDS` | SQUAD_ROUNDS | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_TEST_CATALOG_HINTS_URL` | SQUAD_TEST_CATALOG_HINTS_URL | [crates/squad-cli/src/catalog.rs:237](../../crates/squad-cli/src/catalog.rs#L237) | cli | `scripts/e2e/suite.py::catalog_proof` |
| `env.SQUAD_TEST_CATALOG_MODELS_URL` | SQUAD_TEST_CATALOG_MODELS_URL | [crates/squad-cli/src/catalog.rs:236](../../crates/squad-cli/src/catalog.rs#L236) | cli | `scripts/e2e/suite.py::catalog_proof` |
| `env.SQUAD_THEME` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_TIPS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SQUAD_TUNE_GENERATIONS` | SQUAD_TUNE_GENERATIONS | [crates/squad-protocol/src/config.rs:759](../../crates/squad-protocol/src/config.rs#L759) | cli | `scripts/e2e/suite.py::settings` |
| `env.SQUAD_TURN_WORDS` | SQUAD_TURN_WORDS | [crates/squad-protocol/src/config.rs:998](../../crates/squad-protocol/src/config.rs#L998) | cli | `scripts/e2e/suite.py::environment_debate` |
| `env.SQUAD_USER_NAME` | SQUAD_USER_NAME | [crates/squad-protocol/src/config.rs:751](../../crates/squad-protocol/src/config.rs#L751) | cli | `scripts/e2e/suite.py::environment_effects` |
| `env.SSH_CONNECTION` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SSH_TTY` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.SSL_CERT_FILE` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `env.TERM` | TERM | [crates/squad-cli/src/doctor.rs:37](../../crates/squad-cli/src/doctor.rs#L37) | cli | `scripts/e2e/suite.py::discovery` |
| `env.TMUX` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.TOKIO_WORKER_THREADS` | TOKIO_WORKER_THREADS | [crates/squad-cli/src/async_runtime.rs:45](../../crates/squad-cli/src/async_runtime.rs#L45) | cli | `scripts/e2e/suite.py::runtime_environment` |
| `env.WAYLAND_DISPLAY` | — | — | tui | [tui owner evidence](features-tui.md) |
| `env.XDG_CONFIG_HOME` | XDG_CONFIG_HOME | [crates/squad-protocol/src/config.rs:472](../../crates/squad-protocol/src/config.rs#L472) | cli | `scripts/e2e/suite.py::paths` |
| `env.XDG_DATA_HOME` | XDG_DATA_HOME | [crates/squad-protocol/src/config.rs:473](../../crates/squad-protocol/src/config.rs#L473) | cli | `scripts/e2e/suite.py::paths` |
| `mcp-data.alias.squad_blow_it_up.entrants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.alias.squad_forge.entrants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.alias.squad_grill.entrants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.alias.squad_negative_nancy.entrants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.alias.squad_tournament.entrants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_ask.confirm` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_ask.participants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_ask.prompt` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_ask.request_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_blow_it_up.focus` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_blow_it_up.max_usd` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_blow_it_up.members` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_blow_it_up.path` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_blow_it_up.rounds` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_blow_it_up.subject` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_contest_cancel.run_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_contest_confirm.confirm` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_contest_confirm.receipt_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_contest_confirm.run_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_contest_result.run_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_contest_status.run_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_forge.focus` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_forge.max_usd` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_forge.members` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_forge.path` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_forge.rounds` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_forge.subject` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_grill.focus` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_grill.max_usd` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_grill.members` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_grill.path` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_grill.rounds` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_grill.subject` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_negative_nancy.focus` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_negative_nancy.max_usd` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_negative_nancy.members` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_negative_nancy.path` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_negative_nancy.rounds` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_negative_nancy.subject` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament.focus` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament.max_usd` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament.members` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament.path` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament.rounds` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament.subject` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.confirm` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.entry_tokens` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.jury` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.max_usd` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.participants` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.prompt` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.argument.squad_tournament_start.request_id` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.catalog` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.locks` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.migration` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.probes` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.results` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.retired-ledger` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.roster` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.session-tombstone` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.file.sessions` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.rpc.initialize` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.rpc.tasks.cancel` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.rpc.tasks.get` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.rpc.tasks.update` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.rpc.tools.call` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.rpc.tools.list` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_ask` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_blow_it_up` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_contest_cancel` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_contest_confirm` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_contest_result` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_contest_status` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_contests_list` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_forge` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_grill` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_negative_nancy` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_roster` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_tournament` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mcp-data.tool.squad_tournament_start` | — | — | mcp-data | [mcp-data owner evidence](features-mcp-data.md) |
| `mode.bass_ackwards_prd` | $bass_ackwards_prd | [crates/squad-protocol/src/contest.rs:11](../../crates/squad-protocol/src/contest.rs#L11) | cli | `scripts/e2e/suite.py::mode_bass_ackwards_prd` |
| `mode.blow_it_up` | $blow_it_up | [crates/squad-protocol/src/contest.rs:22](../../crates/squad-protocol/src/contest.rs#L22) | cli | `scripts/e2e/suite.py::mode_blow_it_up` |
| `mode.census` | $census | [crates/squad-protocol/src/contest.rs:402](../../crates/squad-protocol/src/contest.rs#L402) | cli | `scripts/e2e/suite.py::mode_census` |
| `mode.crosscheck` | $crosscheck | [crates/squad-protocol/src/contest.rs:403](../../crates/squad-protocol/src/contest.rs#L403) | cli | `scripts/e2e/suite.py::mode_crosscheck` |
| `mode.debate` | $debate | [crates/squad-protocol/src/contest.rs:399](../../crates/squad-protocol/src/contest.rs#L399) | cli | `scripts/e2e/suite.py::mode_debate` |
| `mode.debug` | $debug | [crates/squad-protocol/src/contest.rs:28](../../crates/squad-protocol/src/contest.rs#L28) | cli | `scripts/e2e/suite.py::mode_debug` |
| `mode.decide` | $decide | [crates/squad-protocol/src/contest.rs:18](../../crates/squad-protocol/src/contest.rs#L18) | cli | `scripts/e2e/suite.py::mode_decide` |
| `mode.forecast` | $forecast | [crates/squad-protocol/src/contest.rs:16](../../crates/squad-protocol/src/contest.rs#L16) | cli | `scripts/e2e/suite.py::mode_forecast` |
| `mode.forge` | $forge | [crates/squad-protocol/src/contest.rs:14](../../crates/squad-protocol/src/contest.rs#L14) | cli | `scripts/e2e/suite.py::mode_forge` |
| `mode.grill` | $grill | [crates/squad-protocol/src/contest.rs:401](../../crates/squad-protocol/src/contest.rs#L401) | cli | `scripts/e2e/suite.py::mode_grill` |
| `mode.negative_nancy` | $negative_nancy | [crates/squad-protocol/src/contest.rs:24](../../crates/squad-protocol/src/contest.rs#L24) | cli | `scripts/e2e/suite.py::mode_negative_nancy` |
| `mode.negotiate` | $negotiate | [crates/squad-protocol/src/contest.rs:20](../../crates/squad-protocol/src/contest.rs#L20) | cli | `scripts/e2e/suite.py::mode_negotiate` |
| `mode.probe` | $probe | [crates/squad-protocol/src/contest.rs:405](../../crates/squad-protocol/src/contest.rs#L405) | cli | `scripts/e2e/suite.py::mode_probe` |
| `mode.rank` | $rank | [crates/squad-protocol/src/contest.rs:32](../../crates/squad-protocol/src/contest.rs#L32) | cli | `scripts/e2e/suite.py::mode_rank` |
| `mode.readback` | $readback | [crates/squad-protocol/src/contest.rs:26](../../crates/squad-protocol/src/contest.rs#L26) | cli | `scripts/e2e/suite.py::mode_readback` |
| `mode.survey` | $survey | [crates/squad-protocol/src/contest.rs:404](../../crates/squad-protocol/src/contest.rs#L404) | cli | `scripts/e2e/suite.py::mode_survey` |
| `mode.tournament` | $tournament | [crates/squad-protocol/src/contest.rs:400](../../crates/squad-protocol/src/contest.rs#L400) | cli | `scripts/e2e/suite.py::mode_tournament` |
| `mode.trace` | $trace | [crates/squad-protocol/src/contest.rs:30](../../crates/squad-protocol/src/contest.rs#L30) | cli | `scripts/e2e/suite.py::mode_trace` |
| `mode.tune` | $tune | [crates/squad-protocol/src/contest.rs:9](../../crates/squad-protocol/src/contest.rs#L9) | cli | `scripts/e2e/suite.py::mode_tune` |
| `setting.CENSUS_PASSES` | CENSUS_PASSES | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.DEBUG_ROUNDS` | DEBUG_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.GRILL_ROUNDS` | GRILL_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.NEGOTIATE_ROUNDS` | NEGOTIATE_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.PRD_HUMAN_REVIEW` | PRD_HUMAN_REVIEW | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.READBACK_ROUNDS` | READBACK_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.ROUNDS` | ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `setting.TUNE_GENERATIONS` | TUNE_GENERATIONS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | `scripts/e2e/suite.py::settings` |
| `tui.file.chains` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.file.preferences` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.file.save` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.file.setup` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Cancel.n` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.ClearLine.Ctrl+U` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Complete.Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Confirm.y` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Copy.Ctrl+Y` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Debug.F12` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.DeleteWord.Ctrl+W` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Detail.F7` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Down.Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.End.End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Enter.Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Escape.Esc` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Filter./` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Focus.F6` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Grid.F5` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Guidance.Ctrl+G` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Help.?` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Help.F1` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.HistoryNext.Alt+Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.HistoryPrevious.Alt+Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.KillLine.Ctrl+K` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.LineEnd.Ctrl+E` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.PageDown.PgDn` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.PageUp.PgUp` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Palette.Ctrl+P` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Participants.F8` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Quit.Ctrl+C` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Redraw.Ctrl+L` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Regenerate.r` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Retry.t` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Search.Ctrl+F` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.SearchPrevious.Shift+Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Select.Space` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Stop.x` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Suspend.Ctrl+Z` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Trace.F9` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.None.Up.Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Actions).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Commands).Editor.Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Commands).Globals.g` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Alt+Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Backspace` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Ctrl+A` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Ctrl+J` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Ctrl+R` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Delete` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Esc` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Left` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Left click` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Mouse wheel` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Right` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+Left` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+Right` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Shift+Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Composer).Editor.Up / Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Confirm).Cancel.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Debug).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(FreeQuota).Cancel.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(FreeQuota).Confirm.c` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(FreeQuota).MenuChoice.p` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(GuidedMenus).MenuChoice.w` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(GuidedMenus).Setup.$` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(GuidedMenus).Setup.0` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(GuidedMenus).Setup.@` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ModelPicker).Setup.e` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ModelPicker).Setup.f` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ModelPicker).Setup.j` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ModelPicker).Setup.k` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ModelPicker).Setup.s` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ModelPicker).Setup.u` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Participants).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ResultReader).End.End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ResultReader).End.G` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ResultReader).ResultDetails.d` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ResultReader).Up.Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ResultReader).Up.g` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ScanConsent).Confirm.a` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(ScanConsent).Select.f` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Settings).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(Transcript).Quit.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.key.Some(WizardKey).Setup.Alt+o` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Actions` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.AdmissionWaiting` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.BassAckwardsPrd` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.BlowItUp` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Case` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.CatalogWait` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Census` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.CensusReport` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Commands` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Composer` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Confirm` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.CreditsLink` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Crosscheck` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.CrosscheckReport` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Debate` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Debug` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Debugging` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Decide` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Detail` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Error` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ExportPath` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.FollowupConfirm` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Forecast` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Forge` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.FreeQuota` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Grid` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Grill` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedBreak` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedBuild` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedMaterial` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedMenus` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedOffer` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedParticipants` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.GuidedStart` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.HumanStep` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.KeyCheck` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.MissingKey` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ModelCheck` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ModelPicker` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ModelScan` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.NegativeNancy` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Negotiate` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Palette` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Participants` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.PatchRunning` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Pick` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Probe` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ProbeReport` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.QuitConfirm` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Rank` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Readback` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ReadinessGate` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Reports` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ResultMenu` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ResultReader` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Retry` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.RoomLocked` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ScanConsent` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Search` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.SessionDelete` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.SessionRename` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Sessions` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Settings` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Startup` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.StatusDetails` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Survey` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.SurveyReport` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.ThemePicker` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.TooSmall` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Tournament` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Trace` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.TraceClaim` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Transcript` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Tune` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Typeahead` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.Verdict` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.help.WizardKey` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.bass_ackwards_prd` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.blow_it_up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.census` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.crosscheck` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.debate` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.debug` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.decide` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.forecast` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.forge` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.grill` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.negative_nancy` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.negotiate` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.probe` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.rank` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.readback` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.survey` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.tournament` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.trace` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.mode.tune` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.sessions` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.CENSUS_PASSES` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.DEBUG_ROUNDS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.GRILL_ROUNDS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.NEGOTIATE_ROUNDS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.PRD_HUMAN_REVIEW` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.READBACK_ROUNDS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.ROUNDS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.setting.TUNE_GENERATIONS` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.start-tournament-with-judge` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.themes` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Cancel.n` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.ClearLine.Ctrl+U` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Complete.Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Confirm.y` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Copy.Ctrl+Y` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Debug.F12` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.DeleteWord.Ctrl+W` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Detail.F7` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Down.Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.End.End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Enter.Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Escape.Esc` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Filter./` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Focus.F6` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Grid.F5` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Guidance.Ctrl+G` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Help.F1` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.HistoryNext.Alt+Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.HistoryPrevious.Alt+Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.KillLine.Ctrl+K` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.LineEnd.Ctrl+E` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.PageDown.PgDn` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.PageUp.PgUp` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Participants.F8` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Quit.Ctrl+C` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Redraw.Ctrl+L` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Regenerate.r` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Retry.t` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Search.Ctrl+F` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.SearchPrevious.Shift+Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Select.Space` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Stop.x` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Suspend.Ctrl+Z` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Trace.F9` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.None.Up.Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Actions).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Commands).Editor.Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Commands).Globals.g` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Alt+Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Backspace` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Ctrl+A` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Ctrl+J` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Ctrl+R` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Delete` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Esc` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Left` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Right` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Left` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Right` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Composer).Editor.Up / Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Confirm).Cancel.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Debug).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(FreeQuota).Cancel.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(FreeQuota).Confirm.c` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(FreeQuota).MenuChoice.p` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(GuidedMenus).MenuChoice.w` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Participants).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ResultReader).End.End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ResultReader).End.G` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ResultReader).ResultDetails.d` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ResultReader).Up.Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ResultReader).Up.g` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ScanConsent).Confirm.a` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(ScanConsent).Select.f` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Settings).Escape.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.key.Some(Transcript).Quit.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.accept` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.answer` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.clear` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.continue` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.export` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.help` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.judge` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.models` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.ping` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.regen` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.save` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.set` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.stop` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.tui.slash.who` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.verb.alias.why_it_fails` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.verb.reserved.reveal` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.verb.reserved.review` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.verb.reserved.summarize` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.palette.verb.reserved.vote` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.delete-choice.delete-conversation-and-session-files` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.delete-choice.delete-conversation-keep-files` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.delete-choice.keep` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Backspace` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Ctrl+c` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Ctrl+u` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Delete` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Down` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.End` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Enter` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Esc` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.F1` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Home` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Left` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.PageDown` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.PageUp` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Paste` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Right` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Tab` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Text` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.Up` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.d` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.m` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.q` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.key.r` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.state.browse` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.state.delete` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.session-picker.state.rename` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.setting.com.apple.universalaccess.reduceMotion` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.accept` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.answer` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.clear` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.continue` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.export` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.help` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.judge` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.models` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.ping` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.regen` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.save` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.set` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.stop` | — | — | tui | [tui owner evidence](features-tui.md) |
| `tui.slash.who` | — | — | tui | [tui owner evidence](features-tui.md) |
| `verb.alias.why_it_fails` | $why_it_fails | [crates/squad-protocol/src/parser/types.rs:651](../../crates/squad-protocol/src/parser/types.rs#L651) | cli | `scripts/e2e/suite.py::verbs` |
| `verb.reserved.reveal` | $reveal | [crates/squad-protocol/src/parser/types.rs:674](../../crates/squad-protocol/src/parser/types.rs#L674) | cli | `scripts/e2e/suite.py::verbs` |
| `verb.reserved.review` | $review | [crates/squad-protocol/src/parser/types.rs:674](../../crates/squad-protocol/src/parser/types.rs#L674) | cli | `scripts/e2e/suite.py::verbs` |
| `verb.reserved.summarize` | $summarize | [crates/squad-protocol/src/parser/types.rs:674](../../crates/squad-protocol/src/parser/types.rs#L674) | cli | `scripts/e2e/suite.py::verbs` |
| `verb.reserved.vote` | $vote | [crates/squad-protocol/src/parser/types.rs:674](../../crates/squad-protocol/src/parser/types.rs#L674) | cli | `scripts/e2e/suite.py::verbs` |
