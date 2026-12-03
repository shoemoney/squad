# End-to-end release feature inventory

Generated from the compiled argument parser and registries plus production source reads.
Regenerate: see [runner instructions](../../scripts/e2e/README.md). GAP is never counted as proof.
The process runner reports actual PASS/FAIL/XFAIL/GAP separately from this coverage assignment.
Shell completions are not implemented in the current parser; that release requirement remains a GAP.

| ID | Feature | Defined at | Owner | End-to-end proof |
| --- | --- | --- | --- | --- |
| `cli.alias.squad.force-ping` | squad --force-ping | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.alias.squad.mcp.mcp-http` | squad mcp --mcp-http | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.alias.squad.mcp.mcp-http) |
| `cli.alias.squad.skip-ping` | squad --skip-ping | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.bus_log` | squad --bus-log | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.bus_log_bodies` | squad --bus-log-bodies | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.help` | squad catalog --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.prove.cheap` | squad catalog prove --cheap | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.prove.free` | squad catalog prove --free | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.prove.help` | squad catalog prove --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.prove.max_usd` | squad catalog prove --max-usd | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.prove.model_ids` | squad catalog prove <model_ids> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.prove.version` | squad catalog prove --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.refresh` | squad catalog --refresh | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.catalog.version` | squad catalog --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.data_dir` | squad --data-dir | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.doctor.env` | squad doctor --env | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.doctor.help` | squad doctor --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.doctor.online` | squad doctor --online | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.doctor.setup_status` | squad doctor --setup-status | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.doctor.version` | squad doctor --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.env_file` | squad --env-file | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.expert` | squad --expert | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.bass_ackwards_prd.help` | squad export bass_ackwards_prd --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.bass_ackwards_prd.id` | squad export bass_ackwards_prd <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.bass_ackwards_prd.version` | squad export bass_ackwards_prd --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.blow_it_up.help` | squad export blow_it_up --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.blow_it_up.id` | squad export blow_it_up <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.blow_it_up.version` | squad export blow_it_up --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.census.help` | squad export census --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.census.id` | squad export census <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.census.version` | squad export census --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.crosscheck.help` | squad export crosscheck --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.crosscheck.id` | squad export crosscheck <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.crosscheck.version` | squad export crosscheck --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.debate.help` | squad export debate --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.debate.id` | squad export debate <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.debate.version` | squad export debate --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.debug.help` | squad export debug --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.debug.id` | squad export debug <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.debug.version` | squad export debug --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.decide.help` | squad export decide --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.decide.id` | squad export decide <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.decide.version` | squad export decide --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.forecast.help` | squad export forecast --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.forecast.id` | squad export forecast <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.forecast.version` | squad export forecast --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.forge.help` | squad export forge --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.forge.id` | squad export forge <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.forge.version` | squad export forge --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.grill.help` | squad export grill --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.grill.id` | squad export grill <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.grill.version` | squad export grill --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.help` | squad export --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.negative_nancy.help` | squad export negative_nancy --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.negative_nancy.id` | squad export negative_nancy <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.negative_nancy.version` | squad export negative_nancy --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.negotiate.help` | squad export negotiate --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.negotiate.id` | squad export negotiate <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.negotiate.version` | squad export negotiate --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.probe.help` | squad export probe --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.probe.id` | squad export probe <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.probe.version` | squad export probe --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.rank.help` | squad export rank --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.rank.id` | squad export rank <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.rank.version` | squad export rank --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.readback.help` | squad export readback --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.readback.id` | squad export readback <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.readback.version` | squad export readback --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.room.help` | squad export room --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.room.version` | squad export room --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.survey.help` | squad export survey --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.survey.id` | squad export survey <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.survey.version` | squad export survey --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.tournament.help` | squad export tournament --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.tournament.id` | squad export tournament <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.tournament.version` | squad export tournament --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.trace.help` | squad export trace --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.trace.id` | squad export trace <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.trace.version` | squad export trace --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.tune.help` | squad export tune --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.tune.id` | squad export tune <id> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.tune.version` | squad export tune --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.export.version` | squad export --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.force_ping` | squad --ping | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.guided` | squad --guided | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.help` | squad --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.json` | squad --json | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.mcp.allow_path` | squad mcp --allow-path | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.allow_path) |
| `cli.arg.squad.mcp.allow_remote` | squad mcp --allow-remote | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.allow_remote) |
| `cli.arg.squad.mcp.allow_self_confirm` | squad mcp --allow-self-confirm | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.allow_self_confirm) |
| `cli.arg.squad.mcp.help` | squad mcp --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.help) |
| `cli.arg.squad.mcp.http` | squad mcp --http | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.http) |
| `cli.arg.squad.mcp.oauth_audience` | squad mcp --oauth-audience | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.oauth_audience) |
| `cli.arg.squad.mcp.oauth_issuer` | squad mcp --oauth-issuer | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.oauth_issuer) |
| `cli.arg.squad.mcp.oauth_subject` | squad mcp --oauth-subject | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.oauth_subject) |
| `cli.arg.squad.mcp.public_url` | squad mcp --public-url | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.public_url) |
| `cli.arg.squad.mcp.token_file` | squad mcp --token-file | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.token_file) |
| `cli.arg.squad.mcp.version` | squad mcp --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.arg.squad.mcp.version) |
| `cli.arg.squad.mcp_http` | squad --mcp-http | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.models.help` | squad models --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.models.version` | squad models --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.modes.help` | squad modes --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.modes.version` | squad modes --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.no_catalog_update` | squad --no-catalog-update | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.plain` | squad --plain | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.quiet` | squad --quiet | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.resume` | squad --resume | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.help` | squad run --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.plan.file` | squad run plan --file | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.plan.goal` | squad run plan <goal> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.plan.help` | squad run plan --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.plan.output` | squad run plan --output | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.plan.version` | squad run plan --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.run.version` | squad run --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.file` | squad send --file | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.help` | squad send --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.message` | squad send <message> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.no_wait` | squad send --no-wait | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.quote` | squad send --quote | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.tournament_entry_tokens` | squad send --tournament-entry-tokens | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.verbose` | squad send --verbose | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.version` | squad send --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.send.yes` | squad send --yes | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.sessions.help` | squad sessions --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.sessions.version` | squad sessions --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.setup.help` | squad setup --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.setup.version` | squad setup --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.skip_ping` | squad --no-ping | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme` | squad --theme | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.help` | squad theme --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.list.help` | squad theme list --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.list.version` | squad theme list --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.new.from` | squad theme new --from | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.new.help` | squad theme new --help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.new.name` | squad theme new <name> | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.new.version` | squad theme new --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.theme.version` | squad theme --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.arg.squad.version` | squad --version | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad` | squad | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.catalog` | squad catalog | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.catalog.help` | squad catalog help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.catalog.help.help` | squad catalog help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.catalog.help.prove` | squad catalog help prove | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.catalog.prove` | squad catalog prove | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.doctor` | squad doctor | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export` | squad export | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.bass_ackwards_prd` | squad export bass_ackwards_prd | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.blow_it_up` | squad export blow_it_up | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.census` | squad export census | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.crosscheck` | squad export crosscheck | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.debate` | squad export debate | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.debug` | squad export debug | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.decide` | squad export decide | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.forecast` | squad export forecast | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.forge` | squad export forge | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.grill` | squad export grill | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help` | squad export help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.bass_ackwards_prd` | squad export help bass_ackwards_prd | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.blow_it_up` | squad export help blow_it_up | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.census` | squad export help census | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.crosscheck` | squad export help crosscheck | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.debate` | squad export help debate | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.debug` | squad export help debug | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.decide` | squad export help decide | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.forecast` | squad export help forecast | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.forge` | squad export help forge | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.grill` | squad export help grill | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.help` | squad export help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.negative_nancy` | squad export help negative_nancy | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.negotiate` | squad export help negotiate | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.probe` | squad export help probe | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.rank` | squad export help rank | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.readback` | squad export help readback | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.room` | squad export help room | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.survey` | squad export help survey | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.tournament` | squad export help tournament | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.trace` | squad export help trace | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.help.tune` | squad export help tune | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.negative_nancy` | squad export negative_nancy | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.negotiate` | squad export negotiate | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.probe` | squad export probe | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.rank` | squad export rank | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.readback` | squad export readback | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.room` | squad export room | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.survey` | squad export survey | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.tournament` | squad export tournament | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.trace` | squad export trace | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.export.tune` | squad export tune | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help` | squad help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.catalog` | squad help catalog | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.catalog.prove` | squad help catalog prove | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.doctor` | squad help doctor | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export` | squad help export | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.bass_ackwards_prd` | squad help export bass_ackwards_prd | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.blow_it_up` | squad help export blow_it_up | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.census` | squad help export census | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.crosscheck` | squad help export crosscheck | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.debate` | squad help export debate | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.debug` | squad help export debug | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.decide` | squad help export decide | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.forecast` | squad help export forecast | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.forge` | squad help export forge | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.grill` | squad help export grill | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.negative_nancy` | squad help export negative_nancy | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.negotiate` | squad help export negotiate | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.probe` | squad help export probe | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.rank` | squad help export rank | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.readback` | squad help export readback | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.room` | squad help export room | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.survey` | squad help export survey | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.tournament` | squad help export tournament | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.trace` | squad help export trace | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.export.tune` | squad help export tune | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.help` | squad help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.mcp` | squad help mcp | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.command.squad.help.mcp) |
| `cli.command.squad.help.models` | squad help models | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.modes` | squad help modes | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.run` | squad help run | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.run.plan` | squad help run plan | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.send` | squad help send | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.sessions` | squad help sessions | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.setup` | squad help setup | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.theme` | squad help theme | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.theme.list` | squad help theme list | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.help.theme.new` | squad help theme new | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.mcp` | squad mcp | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#cli.command.squad.mcp) |
| `cli.command.squad.models` | squad models | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.modes` | squad modes | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.run` | squad run | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.run.help` | squad run help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.run.help.help` | squad run help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.run.help.plan` | squad run help plan | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.run.plan` | squad run plan | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.send` | squad send | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.sessions` | squad sessions | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.setup` | squad setup | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme` | squad theme | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme.help` | squad theme help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme.help.help` | squad theme help help | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme.help.list` | squad theme help list | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme.help.new` | squad theme help new | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme.list` | squad theme list | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.command.squad.theme.new` | squad theme new | [crates/squad-cli/src/args.rs:14](../../crates/squad-cli/src/args.rs#L14) | cli | GAP |
| `cli.completions` | Shell completions: absent from current parser | [crates/squad-cli/src/args.rs:227](../../crates/squad-cli/src/args.rs#L227) | cli | GAP |
| `cli.doctor.configuration` | Doctor: Configuration | [crates/squad-cli/src/doctor.rs:103](../../crates/squad-cli/src/doctor.rs#L103) | cli | GAP |
| `cli.doctor.credential-presence` | Doctor: Credential presence | [crates/squad-cli/src/doctor.rs:152](../../crates/squad-cli/src/doctor.rs#L152) | cli | GAP |
| `cli.doctor.data-directory` | Doctor: Data directory | [crates/squad-cli/src/doctor.rs:172](../../crates/squad-cli/src/doctor.rs#L172) | cli | GAP |
| `cli.doctor.data-directory-is-not-writable` | Doctor: Data directory is not writable | [crates/squad-cli/src/doctor.rs:172](../../crates/squad-cli/src/doctor.rs#L172) | cli | GAP |
| `cli.doctor.data-directory-mode` | Doctor: Data directory mode | [crates/squad-cli/src/doctor.rs:185](../../crates/squad-cli/src/doctor.rs#L185) | cli | GAP |
| `cli.doctor.diagnostics` | Doctor: Diagnostics | [crates/squad-cli/src/doctor.rs:259](../../crates/squad-cli/src/doctor.rs#L259) | cli | GAP |
| `cli.doctor.fix` | Doctor: Fix | [crates/squad-cli/src/doctor.rs:67](../../crates/squad-cli/src/doctor.rs#L67) | cli | GAP |
| `cli.doctor.logging` | Doctor: Logging | [crates/squad-cli/src/doctor.rs:286](../../crates/squad-cli/src/doctor.rs#L286) | cli | GAP |
| `cli.doctor.model-resolution` | Doctor: Model resolution | [crates/squad-cli/src/doctor.rs:272](../../crates/squad-cli/src/doctor.rs#L272) | cli | GAP |
| `cli.doctor.most-important-next-step` | Doctor: Most important next step | [crates/squad-cli/src/doctor.rs:71](../../crates/squad-cli/src/doctor.rs#L71) | cli | GAP |
| `cli.doctor.online-checks` | Doctor: Online checks | [crates/squad-cli/src/doctor.rs:57](../../crates/squad-cli/src/doctor.rs#L57) | cli | GAP |
| `cli.doctor.overall` | Doctor: Overall | [crates/squad-cli/src/doctor.rs:300](../../crates/squad-cli/src/doctor.rs#L300) | cli | GAP |
| `cli.doctor.terminal-capabilities` | Doctor: Terminal capabilities | [crates/squad-cli/src/doctor.rs:229](../../crates/squad-cli/src/doctor.rs#L229) | cli | GAP |
| `cli.doctor.working-directory-environment-file` | Doctor: Working-directory environment file | [crates/squad-cli/src/doctor.rs:125](../../crates/squad-cli/src/doctor.rs#L125) | cli | GAP |
| `cli.exit.0` | Success | [crates/squad-cli/src/main.rs:46](../../crates/squad-cli/src/main.rs#L46) | cli | GAP |
| `cli.exit.1` | Operation failure or human intervention required | [crates/squad-cli/src/send.rs:473](../../crates/squad-cli/src/send.rs#L473) | cli | GAP |
| `cli.exit.130` | Interrupted | [crates/squad-cli/src/send.rs:537](../../crates/squad-cli/src/send.rs#L537) | cli | GAP |
| `cli.exit.2` | Usage error | [crates/squad-cli/src/args.rs:11](../../crates/squad-cli/src/args.rs#L11) | cli | GAP |
| `cli.exit.3` | Configuration or credentials | [crates/squad-cli/src/explain.rs:11](../../crates/squad-cli/src/explain.rs#L11) | cli | GAP |
| `cli.exit.4` | Storage or session failure | [crates/squad-cli/src/explain.rs:11](../../crates/squad-cli/src/explain.rs#L11) | cli | GAP |
| `cli.exit.5` | Provider unavailable | [crates/squad-cli/src/explain.rs:11](../../crates/squad-cli/src/explain.rs#L11) | cli | GAP |
| `cli.exit.6` | Budget refusal | [crates/squad-cli/src/explain.rs:11](../../crates/squad-cli/src/explain.rs#L11) | cli | GAP |
| `cli.failover` | Judge fallback after provider failure | [crates/squad-core/src/lib.rs:1](../../crates/squad-core/src/lib.rs#L1) | cli | GAP |
| `cli.file.buslog` | Private JSONL bus diagnostics | [crates/squad-cli/src/buslog.rs:1](../../crates/squad-cli/src/buslog.rs#L1) | cli | GAP |
| `cli.file.logs` | logs/squad.jsonl | [crates/squad-cli/src/logging.rs:155](../../crates/squad-cli/src/logging.rs#L155) | cli | GAP |
| `cli.file.theme` | themes/<name>.toml | [crates/squad-tui/src/theme.rs:1](../../crates/squad-tui/src/theme.rs#L1) | cli | GAP |
| `cli.output.jsonl` | Versioned JSON lines | [crates/squad-cli/src/output.rs:61](../../crates/squad-cli/src/output.rs#L61) | cli | GAP |
| `cli.output.markdown` | Markdown export | [crates/squad-cli/src/export.rs:6](../../crates/squad-cli/src/export.rs#L6) | cli | GAP |
| `cli.output.text` | Human text | [crates/squad-cli/src/output.rs:61](../../crates/squad-cli/src/output.rs#L61) | cli | GAP |
| `cli.precedence` | Flag > process > selected config > default | [crates/squad-protocol/src/config.rs:548](../../crates/squad-protocol/src/config.rs#L548) | cli | GAP |
| `cli.resume` | Resume newest, UUID or unique prefix | [crates/squad-cli/src/sessions.rs:238](../../crates/squad-cli/src/sessions.rs#L238) | cli | GAP |
| `env.APPDATA` | APPDATA | [crates/squad-protocol/src/config.rs:383](../../crates/squad-protocol/src/config.rs#L383) | cli | GAP |
| `env.CLICOLOR` | CLICOLOR | [crates/squad-cli/src/doctor.rs:32](../../crates/squad-cli/src/doctor.rs#L32) | cli | GAP |
| `env.CLICOLOR_FORCE` | CLICOLOR_FORCE | [crates/squad-cli/src/doctor.rs:31](../../crates/squad-cli/src/doctor.rs#L31) | cli | GAP |
| `env.COLORFGBG` | COLORFGBG | [crates/squad-tui/src/event_loop.rs:312](../../crates/squad-tui/src/event_loop.rs#L312) | tui | [tui owner evidence](features-tui.md#env.COLORFGBG) |
| `env.COLORTERM` | COLORTERM | [crates/squad-cli/src/doctor.rs:39](../../crates/squad-cli/src/doctor.rs#L39) | cli | GAP |
| `env.FORCE_COLOR` | FORCE_COLOR | [crates/squad-cli/src/doctor.rs:20](../../crates/squad-cli/src/doctor.rs#L20) | cli | GAP |
| `env.HOME` | HOME | [crates/squad-protocol/src/config.rs:377](../../crates/squad-protocol/src/config.rs#L377) | cli | GAP |
| `env.LANG` | LANG | [crates/squad-tui/src/accessibility.rs:21](../../crates/squad-tui/src/accessibility.rs#L21) | tui | [tui owner evidence](features-tui.md#env.LANG) |
| `env.LC_ALL` | LC_ALL | [crates/squad-tui/src/accessibility.rs:18](../../crates/squad-tui/src/accessibility.rs#L18) | tui | [tui owner evidence](features-tui.md#env.LC_ALL) |
| `env.LC_CTYPE` | LC_CTYPE | [crates/squad-tui/src/accessibility.rs:20](../../crates/squad-tui/src/accessibility.rs#L20) | tui | [tui owner evidence](features-tui.md#env.LC_CTYPE) |
| `env.LOCALAPPDATA` | LOCALAPPDATA | [crates/squad-protocol/src/config.rs:387](../../crates/squad-protocol/src/config.rs#L387) | cli | GAP |
| `env.NO_COLOR` | NO_COLOR | [crates/squad-cli/src/doctor.rs:20](../../crates/squad-cli/src/doctor.rs#L20) | cli | GAP |
| `env.OPENROUTER_API_KEY` | OPENROUTER_API_KEY | [crates/squad-cli/src/main.rs:321](../../crates/squad-cli/src/main.rs#L321) | cli | GAP |
| `env.OPENROUTER_BASE_URL` | OPENROUTER_BASE_URL | [crates/squad-core/src/resolution_tests.rs:25](../../crates/squad-core/src/resolution_tests.rs#L25) | cli | GAP |
| `env.PATH` | PATH | [crates/squad-tui/src/clipboard.rs:103](../../crates/squad-tui/src/clipboard.rs#L103) | tui | [tui owner evidence](features-tui.md#env.PATH) |
| `env.SQUAD_ALIAS_CACHE_TTL_SECONDS` | SQUAD_ALIAS_CACHE_TTL_SECONDS | [crates/squad-core/src/resolution_tests.rs:211](../../crates/squad-core/src/resolution_tests.rs#L211) | cli | GAP |
| `env.SQUAD_BANNERS` | SQUAD_BANNERS | [crates/squad-cli/src/doctor.rs:457](../../crates/squad-cli/src/doctor.rs#L457) | cli | GAP |
| `env.SQUAD_CATALOG` | SQUAD_CATALOG | [crates/squad-cli/src/doctor.rs:446](../../crates/squad-cli/src/doctor.rs#L446) | cli | GAP |
| `env.SQUAD_CENSUS_PASSES` | SQUAD_CENSUS_PASSES | [crates/squad-cli/src/doctor.rs:247](../../crates/squad-cli/src/doctor.rs#L247) | cli | GAP |
| `env.SQUAD_DAILY_MAX_USD` | SQUAD_DAILY_MAX_USD | [crates/squad-cli/src/doctor.rs:470](../../crates/squad-cli/src/doctor.rs#L470) | cli | GAP |
| `env.SQUAD_DATA_DIR` | SQUAD_DATA_DIR | [crates/squad-protocol/src/config.rs:552](../../crates/squad-protocol/src/config.rs#L552) | cli | GAP |
| `env.SQUAD_DEBATE_CONFIRM_USD` | SQUAD_DEBATE_CONFIRM_USD | [crates/squad-protocol/src/config.rs:797](../../crates/squad-protocol/src/config.rs#L797) | cli | GAP |
| `env.SQUAD_FINAL_TURN_WORDS` | SQUAD_FINAL_TURN_WORDS | [crates/squad-protocol/src/config.rs:919](../../crates/squad-protocol/src/config.rs#L919) | cli | GAP |
| `env.SQUAD_FX` | SQUAD_FX | [crates/squad-cli/src/doctor.rs:462](../../crates/squad-cli/src/doctor.rs#L462) | cli | GAP |
| `env.SQUAD_FX_DEBUG` | SQUAD_FX_DEBUG | [crates/squad-cli/src/doctor.rs:482](../../crates/squad-cli/src/doctor.rs#L482) | cli | GAP |
| `env.SQUAD_JUDGE_FALLBACKS` | SQUAD_JUDGE_FALLBACKS | [crates/squad-cli/src/onboarding.rs:115](../../crates/squad-cli/src/onboarding.rs#L115) | cli | GAP |
| `env.SQUAD_JUDGE_MODEL` | SQUAD_JUDGE_MODEL | [crates/squad-agents/src/resolver.rs:601](../../crates/squad-agents/src/resolver.rs#L601) | cli | GAP |
| `env.SQUAD_JUDGE_REASONING_EFFORT` | SQUAD_JUDGE_REASONING_EFFORT | [crates/squad-protocol/src/config.rs:878](../../crates/squad-protocol/src/config.rs#L878) | cli | GAP |
| `env.SQUAD_LOG_LEVEL` | SQUAD_LOG_LEVEL | [crates/squad-protocol/src/config.rs:926](../../crates/squad-protocol/src/config.rs#L926) | cli | GAP |
| `env.SQUAD_MODEL_<NICK>` | SQUAD_MODEL_<NICK> | [crates/squad-cli/src/wizard.rs:143](../../crates/squad-cli/src/wizard.rs#L143) | cli | GAP |
| `env.SQUAD_MODEL_A` | SQUAD_MODEL_A | [crates/squad-core/src/resolution_tests.rs:26](../../crates/squad-core/src/resolution_tests.rs#L26) | cli | GAP |
| `env.SQUAD_MODEL_PERPLEXITY` | SQUAD_MODEL_PERPLEXITY | [crates/squad-cli/src/main.rs:506](../../crates/squad-cli/src/main.rs#L506) | cli | GAP |
| `env.SQUAD_PERSONA_<NICK>` | SQUAD_PERSONA_<NICK> | [crates/squad-protocol/src/config.rs:616](../../crates/squad-protocol/src/config.rs#L616) | cli | GAP |
| `env.SQUAD_PING` | SQUAD_PING | [crates/squad-cli/src/doctor.rs:428](../../crates/squad-cli/src/doctor.rs#L428) | cli | GAP |
| `env.SQUAD_PING_CACHE_TTL_SECONDS` | SQUAD_PING_CACHE_TTL_SECONDS | [crates/squad-protocol/src/config.rs:850](../../crates/squad-protocol/src/config.rs#L850) | cli | GAP |
| `env.SQUAD_PING_TIMEOUT_SECONDS` | SQUAD_PING_TIMEOUT_SECONDS | [crates/squad-protocol/src/config.rs:856](../../crates/squad-protocol/src/config.rs#L856) | cli | GAP |
| `env.SQUAD_PLAIN` | SQUAD_PLAIN | [crates/squad-tui/src/accessibility.rs:15](../../crates/squad-tui/src/accessibility.rs#L15) | tui | [tui owner evidence](features-tui.md#env.SQUAD_PLAIN) |
| `env.SQUAD_PLAN_WORDS` | SQUAD_PLAN_WORDS | [crates/squad-cli/src/doctor.rs:476](../../crates/squad-cli/src/doctor.rs#L476) | cli | GAP |
| `env.SQUAD_PROMPTS_DIR` | SQUAD_PROMPTS_DIR | [crates/squad-core/src/prompts/load.rs:10](../../crates/squad-core/src/prompts/load.rs#L10) | cli | GAP |
| `env.SQUAD_REASONING_EFFORT` | SQUAD_REASONING_EFFORT | [crates/squad-protocol/src/config.rs:900](../../crates/squad-protocol/src/config.rs#L900) | cli | GAP |
| `env.SQUAD_REASONING_EFFORT_<NICK>` | SQUAD_REASONING_EFFORT_<NICK> | [crates/squad-protocol/src/config.rs:618](../../crates/squad-protocol/src/config.rs#L618) | cli | GAP |
| `env.SQUAD_REDUCED_MOTION` | SQUAD_REDUCED_MOTION | [crates/squad-tui/src/accessibility.rs:32](../../crates/squad-tui/src/accessibility.rs#L32) | tui | [tui owner evidence](features-tui.md#env.SQUAD_REDUCED_MOTION) |
| `env.SQUAD_REVIEW_FAULT` | SQUAD_REVIEW_FAULT | [crates/squad-tui/src/review_state.rs:110](../../crates/squad-tui/src/review_state.rs#L110) | tui | [tui owner evidence](features-tui.md#env.SQUAD_REVIEW_FAULT) |
| `env.SQUAD_REVIEW_STATE` | SQUAD_REVIEW_STATE | [crates/squad-tui/src/review_state.rs:146](../../crates/squad-tui/src/review_state.rs#L146) | tui | [tui owner evidence](features-tui.md#env.SQUAD_REVIEW_STATE) |
| `env.SQUAD_ROOM_WORDS` | SQUAD_ROOM_WORDS | [crates/squad-protocol/src/config.rs:916](../../crates/squad-protocol/src/config.rs#L916) | cli | GAP |
| `env.SQUAD_TEST_CATALOG_HINTS_URL` | SQUAD_TEST_CATALOG_HINTS_URL | [crates/squad-cli/src/catalog.rs:215](../../crates/squad-cli/src/catalog.rs#L215) | cli | GAP |
| `env.SQUAD_TEST_CATALOG_MODELS_URL` | SQUAD_TEST_CATALOG_MODELS_URL | [crates/squad-cli/src/catalog.rs:214](../../crates/squad-cli/src/catalog.rs#L214) | cli | GAP |
| `env.SQUAD_TEST_ORPHAN_ENDPOINT` | SQUAD_TEST_ORPHAN_ENDPOINT | [crates/squad-core/src/resolution_tests.rs:332](../../crates/squad-core/src/resolution_tests.rs#L332) | cli | GAP |
| `env.SQUAD_TEST_ORPHAN_PATH` | SQUAD_TEST_ORPHAN_PATH | [crates/squad-core/src/resolution_tests.rs:330](../../crates/squad-core/src/resolution_tests.rs#L330) | cli | GAP |
| `env.SQUAD_TEST_TIMEOUT_MULTIPLIER` | SQUAD_TEST_TIMEOUT_MULTIPLIER | [crates/squad-test-support/src/lib.rs:8](../../crates/squad-test-support/src/lib.rs#L8) | cli | GAP |
| `env.SQUAD_THEME` | SQUAD_THEME | [crates/squad-tui/src/fx/caps.rs:86](../../crates/squad-tui/src/fx/caps.rs#L86) | tui | [tui owner evidence](features-tui.md#env.SQUAD_THEME) |
| `env.SQUAD_TIPS` | SQUAD_TIPS | [crates/squad-cli/src/doctor.rs:464](../../crates/squad-cli/src/doctor.rs#L464) | cli | GAP |
| `env.SQUAD_TURN_WORDS` | SQUAD_TURN_WORDS | [crates/squad-protocol/src/config.rs:917](../../crates/squad-protocol/src/config.rs#L917) | cli | GAP |
| `env.SQUAD_USER_NAME` | SQUAD_USER_NAME | [crates/squad-protocol/src/config.rs:678](../../crates/squad-protocol/src/config.rs#L678) | cli | GAP |
| `env.SSH_CONNECTION` | SSH_CONNECTION | [crates/squad-cli/src/wizard.rs:69](../../crates/squad-cli/src/wizard.rs#L69) | cli | GAP |
| `env.SSH_TTY` | SSH_TTY | [crates/squad-tui/src/fx/caps.rs:129](../../crates/squad-tui/src/fx/caps.rs#L129) | tui | [tui owner evidence](features-tui.md#env.SSH_TTY) |
| `env.TERM` | TERM | [crates/squad-cli/src/doctor.rs:35](../../crates/squad-cli/src/doctor.rs#L35) | cli | GAP |
| `env.TMUX` | TMUX | [crates/squad-tui/src/fx/caps.rs:139](../../crates/squad-tui/src/fx/caps.rs#L139) | tui | [tui owner evidence](features-tui.md#env.TMUX) |
| `env.XDG_CONFIG_HOME` | XDG_CONFIG_HOME | [crates/squad-tui/src/theme/data.rs:189](../../crates/squad-tui/src/theme/data.rs#L189) | tui | [tui owner evidence](features-tui.md#env.XDG_CONFIG_HOME) |
| `mcp-data.file.migration` | session-migration, backups and recovery receipts | [crates/squad-cli/src/sessions.rs:312](../../crates/squad-cli/src/sessions.rs#L312) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#mcp-data.file.migration) |
| `mcp-data.file.results` | Saved contest Markdown and JSON results | [crates/squad-cli/src/plan.rs:135](../../crates/squad-cli/src/plan.rs#L135) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#mcp-data.file.results) |
| `mcp-data.file.roster` | session-roster.json and atomic temporary file | [crates/squad-cli/src/sessions.rs:31](../../crates/squad-cli/src/sessions.rs#L31) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#mcp-data.file.roster) |
| `mcp-data.file.sessions` | sessions.db, sessions.lock, sessions/<id>/squad.db and SQLite WAL/SHM | [crates/squad-cli/src/sessions.rs:238](../../crates/squad-cli/src/sessions.rs#L238) | mcp-data | [mcp-data owner evidence](features-mcp-data.md#mcp-data.file.sessions) |
| `mode.bass_ackwards_prd` | $bass_ackwards_prd | [crates/squad-protocol/src/contest.rs:11](../../crates/squad-protocol/src/contest.rs#L11) | cli | GAP |
| `mode.blow_it_up` | $blow_it_up | [crates/squad-protocol/src/contest.rs:22](../../crates/squad-protocol/src/contest.rs#L22) | cli | GAP |
| `mode.census` | $census | [crates/squad-protocol/src/contest.rs:351](../../crates/squad-protocol/src/contest.rs#L351) | cli | GAP |
| `mode.crosscheck` | $crosscheck | [crates/squad-protocol/src/contest.rs:352](../../crates/squad-protocol/src/contest.rs#L352) | cli | GAP |
| `mode.debate` | $debate | [crates/squad-protocol/src/contest.rs:348](../../crates/squad-protocol/src/contest.rs#L348) | cli | GAP |
| `mode.debug` | $debug | [crates/squad-protocol/src/contest.rs:28](../../crates/squad-protocol/src/contest.rs#L28) | cli | GAP |
| `mode.decide` | $decide | [crates/squad-protocol/src/contest.rs:18](../../crates/squad-protocol/src/contest.rs#L18) | cli | GAP |
| `mode.forecast` | $forecast | [crates/squad-protocol/src/contest.rs:16](../../crates/squad-protocol/src/contest.rs#L16) | cli | GAP |
| `mode.forge` | $forge | [crates/squad-protocol/src/contest.rs:14](../../crates/squad-protocol/src/contest.rs#L14) | cli | GAP |
| `mode.grill` | $grill | [crates/squad-protocol/src/contest.rs:350](../../crates/squad-protocol/src/contest.rs#L350) | cli | GAP |
| `mode.negative_nancy` | $negative_nancy | [crates/squad-protocol/src/contest.rs:24](../../crates/squad-protocol/src/contest.rs#L24) | cli | GAP |
| `mode.negotiate` | $negotiate | [crates/squad-protocol/src/contest.rs:20](../../crates/squad-protocol/src/contest.rs#L20) | cli | GAP |
| `mode.probe` | $probe | [crates/squad-protocol/src/contest.rs:354](../../crates/squad-protocol/src/contest.rs#L354) | cli | GAP |
| `mode.rank` | $rank | [crates/squad-protocol/src/contest.rs:32](../../crates/squad-protocol/src/contest.rs#L32) | cli | GAP |
| `mode.readback` | $readback | [crates/squad-protocol/src/contest.rs:26](../../crates/squad-protocol/src/contest.rs#L26) | cli | GAP |
| `mode.survey` | $survey | [crates/squad-protocol/src/contest.rs:353](../../crates/squad-protocol/src/contest.rs#L353) | cli | GAP |
| `mode.tournament` | $tournament | [crates/squad-protocol/src/contest.rs:349](../../crates/squad-protocol/src/contest.rs#L349) | cli | GAP |
| `mode.trace` | $trace | [crates/squad-protocol/src/contest.rs:30](../../crates/squad-protocol/src/contest.rs#L30) | cli | GAP |
| `mode.tune` | $tune | [crates/squad-protocol/src/contest.rs:9](../../crates/squad-protocol/src/contest.rs#L9) | cli | GAP |
| `setting.CENSUS_PASSES` | CENSUS_PASSES | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.DEBUG_ROUNDS` | DEBUG_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.GRILL_ROUNDS` | GRILL_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.NEGOTIATE_ROUNDS` | NEGOTIATE_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.PRD_HUMAN_REVIEW` | PRD_HUMAN_REVIEW | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.READBACK_ROUNDS` | READBACK_ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.ROUNDS` | ROUNDS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `setting.TUNE_GENERATIONS` | TUNE_GENERATIONS | [crates/squad-protocol/src/parser/types.rs:436](../../crates/squad-protocol/src/parser/types.rs#L436) | cli | GAP |
| `tui.key.None.Cancel.n` | None: n — Cancel plan | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Cancel.n) |
| `tui.key.None.ClearLine.Ctrl+U` | None: Ctrl+U — Clear to line start | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.ClearLine.Ctrl+U) |
| `tui.key.None.Complete.Tab` | None: Tab — Complete | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Complete.Tab) |
| `tui.key.None.Confirm.y` | None: y — Confirm plan | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Confirm.y) |
| `tui.key.None.Copy.Ctrl+Y` | None: Ctrl+Y — Copy | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Copy.Ctrl+Y) |
| `tui.key.None.Debug.F12` | None: F12 — Diagnostics | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Debug.F12) |
| `tui.key.None.DeleteWord.Ctrl+W` | None: Ctrl+W — Delete previous word | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.DeleteWord.Ctrl+W) |
| `tui.key.None.Detail.F7` | None: F7 — Details | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Detail.F7) |
| `tui.key.None.Down.Down` | None: Down — Next | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Down.Down) |
| `tui.key.None.End.End` | None: End — Return live | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.End.End) |
| `tui.key.None.Enter.Enter` | None: Enter — Open / submit | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Enter.Enter) |
| `tui.key.None.Escape.Esc` | None: Esc — Back one step; press twice to stop a contest | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Escape.Esc) |
| `tui.key.None.Filter./` | None: / — Filter topics | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Filter./) |
| `tui.key.None.Focus.F6` | None: F6 — Focus | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Focus.F6) |
| `tui.key.None.Grid.F5` | None: F5 — Grid | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Grid.F5) |
| `tui.key.None.Guidance.Ctrl+G` | None: Ctrl+G — Toggle expert / guided menus | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Guidance.Ctrl+G) |
| `tui.key.None.Help.?` | None: ? — Help | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Help.?) |
| `tui.key.None.Help.F1` | None: F1 — Help | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Help.F1) |
| `tui.key.None.HistoryNext.Alt+Down` | None: Alt+Down — Recall next submitted input | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.HistoryNext.Alt+Down) |
| `tui.key.None.HistoryPrevious.Alt+Up` | None: Alt+Up — Recall previous submitted input | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.HistoryPrevious.Alt+Up) |
| `tui.key.None.KillLine.Ctrl+K` | None: Ctrl+K — Delete to end of line | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.KillLine.Ctrl+K) |
| `tui.key.None.LineEnd.Ctrl+E` | None: Ctrl+E — Go to end of line | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.LineEnd.Ctrl+E) |
| `tui.key.None.PageDown.PgDn` | None: PgDn — Page down | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.PageDown.PgDn) |
| `tui.key.None.PageUp.PgUp` | None: PgUp — Page up | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.PageUp.PgUp) |
| `tui.key.None.Palette.Ctrl+P` | None: Ctrl+P — commands | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Palette.Ctrl+P) |
| `tui.key.None.Participants.F8` | None: F8 — Models | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Participants.F8) |
| `tui.key.None.Quit.Ctrl+C` | None: Ctrl+C — Cancel running work; otherwise quit | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Quit.Ctrl+C) |
| `tui.key.None.Redraw.Ctrl+L` | None: Ctrl+L — Clear and repaint the screen | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Redraw.Ctrl+L) |
| `tui.key.None.Regenerate.r` | None: r — Regenerate reply | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Regenerate.r) |
| `tui.key.None.Retry.t` | None: t — Retry reply | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Retry.t) |
| `tui.key.None.Search.Ctrl+F` | None: Ctrl+F — Search | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Search.Ctrl+F) |
| `tui.key.None.SearchPrevious.Shift+Enter` | None: Shift+Enter — Previous search match; newline in the composer (Kitty) | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.SearchPrevious.Shift+Enter) |
| `tui.key.None.Select.Space` | None: Space — Select reply | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Select.Space) |
| `tui.key.None.Stop.x` | None: x — Stop reply | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Stop.x) |
| `tui.key.None.Suspend.Ctrl+Z` | None: Ctrl+Z — Suspend unavailable: notice explains Ctrl+C to quit | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Suspend.Ctrl+Z) |
| `tui.key.None.Trace.F9` | None: F9 — Trace claim | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Trace.F9) |
| `tui.key.None.Up.Up` | None: Up — Previous | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.None.Up.Up) |
| `tui.key.Some(Actions).Escape.q` | Some(Actions): q — Close panel | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Actions).Escape.q) |
| `tui.key.Some(Commands).Editor.Tab` | Some(Commands): Tab — Toggle the topic index in help | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Commands).Editor.Tab) |
| `tui.key.Some(Commands).Globals.g` | Some(Commands): g — Global keys in help | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Commands).Globals.g) |
| `tui.key.Some(Composer).Editor.Alt+Enter` | Some(Composer): Alt+Enter — newline | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Alt+Enter) |
| `tui.key.Some(Composer).Editor.Backspace` | Some(Composer): Backspace — Delete previous character; edit the filter inside help | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Backspace) |
| `tui.key.Some(Composer).Editor.Ctrl+A` | Some(Composer): Ctrl+A — Select all input | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Ctrl+A) |
| `tui.key.Some(Composer).Editor.Ctrl+J` | Some(Composer): Ctrl+J — newline | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Ctrl+J) |
| `tui.key.Some(Composer).Editor.Ctrl+R` | Some(Composer): Ctrl+R — Insert last recipients and focus composer | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Ctrl+R) |
| `tui.key.Some(Composer).Editor.Delete` | Some(Composer): Delete — Delete next character | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Delete) |
| `tui.key.Some(Composer).Editor.Esc` | Some(Composer): Esc — Put your draft back after recalling history | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Esc) |
| `tui.key.Some(Composer).Editor.Home` | Some(Composer): Home — Go to line start | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Home) |
| `tui.key.Some(Composer).Editor.Left` | Some(Composer): Left — Move cursor left | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Left) |
| `tui.key.Some(Composer).Editor.Left click` | Some(Composer): Left click — Focus composer or transcript; select clicked reply (SQUAD_MOUSE=off disables capture for native selection) | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Left click) |
| `tui.key.Some(Composer).Editor.Mouse wheel` | Some(Composer): Mouse wheel — Scroll transcript or roster under pointer | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Mouse wheel) |
| `tui.key.Some(Composer).Editor.Right` | Some(Composer): Right — Move cursor right | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Right) |
| `tui.key.Some(Composer).Editor.Shift+Down` | Some(Composer): Shift+Down — Extend selection down | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+Down) |
| `tui.key.Some(Composer).Editor.Shift+End` | Some(Composer): Shift+End — Select to line end | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+End) |
| `tui.key.Some(Composer).Editor.Shift+Home` | Some(Composer): Shift+Home — Select to line start | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+Home) |
| `tui.key.Some(Composer).Editor.Shift+Left` | Some(Composer): Shift+Left — Extend selection left | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+Left) |
| `tui.key.Some(Composer).Editor.Shift+Right` | Some(Composer): Shift+Right — Extend selection right | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+Right) |
| `tui.key.Some(Composer).Editor.Shift+Tab` | Some(Composer): Shift+Tab — Previous suggestion | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+Tab) |
| `tui.key.Some(Composer).Editor.Shift+Up` | Some(Composer): Shift+Up — Extend selection up | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Shift+Up) |
| `tui.key.Some(Composer).Editor.Up / Down` | Some(Composer): Up / Down — Recall previous / next submitted input on the first / last line | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Composer).Editor.Up / Down) |
| `tui.key.Some(Confirm).Cancel.q` | Some(Confirm): q — Cancel plan | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Confirm).Cancel.q) |
| `tui.key.Some(Debug).Escape.q` | Some(Debug): q — Close panel | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Debug).Escape.q) |
| `tui.key.Some(GuidedMenus).MenuChoice.w` | Some(GuidedMenus): w — Write or revise the PRD in a result menu | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(GuidedMenus).MenuChoice.w) |
| `tui.key.Some(GuidedMenus).Setup.$` | Some(GuidedMenus): $ — Switch to the mode prompt | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(GuidedMenus).Setup.$) |
| `tui.key.Some(GuidedMenus).Setup.0` | Some(GuidedMenus): 0 — Back | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(GuidedMenus).Setup.0) |
| `tui.key.Some(GuidedMenus).Setup.@` | Some(GuidedMenus): @ — Switch to the member prompt | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(GuidedMenus).Setup.@) |
| `tui.key.Some(ModelPicker).Setup.e` | Some(ModelPicker): e — Toggle expert model details | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ModelPicker).Setup.e) |
| `tui.key.Some(ModelPicker).Setup.f` | Some(ModelPicker): f — Select working free models | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ModelPicker).Setup.f) |
| `tui.key.Some(ModelPicker).Setup.j` | Some(ModelPicker): j — Next model | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ModelPicker).Setup.j) |
| `tui.key.Some(ModelPicker).Setup.k` | Some(ModelPicker): k — Previous model | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ModelPicker).Setup.k) |
| `tui.key.Some(ModelPicker).Setup.s` | Some(ModelPicker): s — Include shaky models | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ModelPicker).Setup.s) |
| `tui.key.Some(ModelPicker).Setup.u` | Some(ModelPicker): u — Use ready models | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ModelPicker).Setup.u) |
| `tui.key.Some(Participants).Escape.q` | Some(Participants): q — Close panel | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Participants).Escape.q) |
| `tui.key.Some(ResultReader).End.End` | Some(ResultReader): End — End of document | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ResultReader).End.End) |
| `tui.key.Some(ResultReader).End.G` | Some(ResultReader): G — End of document | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ResultReader).End.G) |
| `tui.key.Some(ResultReader).ResultDetails.d` | Some(ResultReader): d — Toggle technical run details / return to result | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ResultReader).ResultDetails.d) |
| `tui.key.Some(ResultReader).Up.Home` | Some(ResultReader): Home — Start of document | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ResultReader).Up.Home) |
| `tui.key.Some(ResultReader).Up.g` | Some(ResultReader): g — Start of document | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ResultReader).Up.g) |
| `tui.key.Some(ScanConsent).Confirm.a` | Some(ScanConsent): a — Approve paid model checks | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ScanConsent).Confirm.a) |
| `tui.key.Some(ScanConsent).Select.f` | Some(ScanConsent): f — Scan free models | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(ScanConsent).Select.f) |
| `tui.key.Some(Settings).Escape.q` | Some(Settings): q — Close panel | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Settings).Escape.q) |
| `tui.key.Some(Transcript).Quit.q` | Some(Transcript): q — Quit from transcript | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(Transcript).Quit.q) |
| `tui.key.Some(WizardKey).Setup.Alt+o` | Some(WizardKey): Alt+o — Open key page | [crates/squad-tui/src/help/bindings.rs:69](../../crates/squad-tui/src/help/bindings.rs#L69) | tui | [tui owner evidence](features-tui.md#tui.key.Some(WizardKey).Setup.Alt+o) |
| `tui.palette.mode.bass_ackwards_prd` | Palette: $bass_ackwards_prd | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.bass_ackwards_prd) |
| `tui.palette.mode.blow_it_up` | Palette: $blow_it_up | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.blow_it_up) |
| `tui.palette.mode.census` | Palette: $census | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.census) |
| `tui.palette.mode.crosscheck` | Palette: $crosscheck | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.crosscheck) |
| `tui.palette.mode.debate` | Palette: $debate | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.debate) |
| `tui.palette.mode.debug` | Palette: $debug | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.debug) |
| `tui.palette.mode.decide` | Palette: $decide | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.decide) |
| `tui.palette.mode.forecast` | Palette: $forecast | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.forecast) |
| `tui.palette.mode.forge` | Palette: $forge | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.forge) |
| `tui.palette.mode.grill` | Palette: $grill | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.grill) |
| `tui.palette.mode.negative_nancy` | Palette: $negative_nancy | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.negative_nancy) |
| `tui.palette.mode.negotiate` | Palette: $negotiate | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.negotiate) |
| `tui.palette.mode.probe` | Palette: $probe | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.probe) |
| `tui.palette.mode.rank` | Palette: $rank | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.rank) |
| `tui.palette.mode.readback` | Palette: $readback | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.readback) |
| `tui.palette.mode.survey` | Palette: $survey | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.survey) |
| `tui.palette.mode.tournament` | Palette: $tournament | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.tournament) |
| `tui.palette.mode.trace` | Palette: $trace | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.trace) |
| `tui.palette.mode.tune` | Palette: $tune | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.mode.tune) |
| `tui.palette.sessions` | Sessions | [crates/squad-tui/src/palette.rs:279](../../crates/squad-tui/src/palette.rs#L279) | tui | [tui owner evidence](features-tui.md#tui.palette.sessions) |
| `tui.palette.setting.CENSUS_PASSES` | Palette: CENSUS_PASSES | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.CENSUS_PASSES) |
| `tui.palette.setting.DEBUG_ROUNDS` | Palette: DEBUG_ROUNDS | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.DEBUG_ROUNDS) |
| `tui.palette.setting.GRILL_ROUNDS` | Palette: GRILL_ROUNDS | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.GRILL_ROUNDS) |
| `tui.palette.setting.NEGOTIATE_ROUNDS` | Palette: NEGOTIATE_ROUNDS | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.NEGOTIATE_ROUNDS) |
| `tui.palette.setting.PRD_HUMAN_REVIEW` | Palette: PRD_HUMAN_REVIEW | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.PRD_HUMAN_REVIEW) |
| `tui.palette.setting.READBACK_ROUNDS` | Palette: READBACK_ROUNDS | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.READBACK_ROUNDS) |
| `tui.palette.setting.ROUNDS` | Palette: ROUNDS | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.ROUNDS) |
| `tui.palette.setting.TUNE_GENERATIONS` | Palette: TUNE_GENERATIONS | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.setting.TUNE_GENERATIONS) |
| `tui.palette.start-tournament-with-peers` | Start $tournament with @peers … | [crates/squad-tui/src/palette.rs:335](../../crates/squad-tui/src/palette.rs#L335) | tui | [tui owner evidence](features-tui.md#tui.palette.start-tournament-with-peers) |
| `tui.palette.themes` | Themes | [crates/squad-tui/src/palette.rs:272](../../crates/squad-tui/src/palette.rs#L272) | tui | [tui owner evidence](features-tui.md#tui.palette.themes) |
| `tui.palette.tui.key.None.Cancel.n` | Palette: None: n — Cancel plan | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Cancel.n) |
| `tui.palette.tui.key.None.ClearLine.Ctrl+U` | Palette: None: Ctrl+U — Clear to line start | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.ClearLine.Ctrl+U) |
| `tui.palette.tui.key.None.Complete.Tab` | Palette: None: Tab — Complete | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Complete.Tab) |
| `tui.palette.tui.key.None.Confirm.y` | Palette: None: y — Confirm plan | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Confirm.y) |
| `tui.palette.tui.key.None.Copy.Ctrl+Y` | Palette: None: Ctrl+Y — Copy | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Copy.Ctrl+Y) |
| `tui.palette.tui.key.None.Debug.F12` | Palette: None: F12 — Diagnostics | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Debug.F12) |
| `tui.palette.tui.key.None.DeleteWord.Ctrl+W` | Palette: None: Ctrl+W — Delete previous word | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.DeleteWord.Ctrl+W) |
| `tui.palette.tui.key.None.Detail.F7` | Palette: None: F7 — Details | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Detail.F7) |
| `tui.palette.tui.key.None.Down.Down` | Palette: None: Down — Next | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Down.Down) |
| `tui.palette.tui.key.None.End.End` | Palette: None: End — Return live | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.End.End) |
| `tui.palette.tui.key.None.Enter.Enter` | Palette: None: Enter — Open / submit | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Enter.Enter) |
| `tui.palette.tui.key.None.Escape.Esc` | Palette: None: Esc — Back one step; press twice to stop a contest | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Escape.Esc) |
| `tui.palette.tui.key.None.Filter./` | Palette: None: / — Filter topics | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Filter./) |
| `tui.palette.tui.key.None.Focus.F6` | Palette: None: F6 — Focus | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Focus.F6) |
| `tui.palette.tui.key.None.Grid.F5` | Palette: None: F5 — Grid | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Grid.F5) |
| `tui.palette.tui.key.None.Guidance.Ctrl+G` | Palette: None: Ctrl+G — Toggle expert / guided menus | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Guidance.Ctrl+G) |
| `tui.palette.tui.key.None.Help.?` | Palette: None: ? — Help | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Help.?) |
| `tui.palette.tui.key.None.Help.F1` | Palette: None: F1 — Help | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Help.F1) |
| `tui.palette.tui.key.None.HistoryNext.Alt+Down` | Palette: None: Alt+Down — Recall next submitted input | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.HistoryNext.Alt+Down) |
| `tui.palette.tui.key.None.HistoryPrevious.Alt+Up` | Palette: None: Alt+Up — Recall previous submitted input | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.HistoryPrevious.Alt+Up) |
| `tui.palette.tui.key.None.KillLine.Ctrl+K` | Palette: None: Ctrl+K — Delete to end of line | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.KillLine.Ctrl+K) |
| `tui.palette.tui.key.None.LineEnd.Ctrl+E` | Palette: None: Ctrl+E — Go to end of line | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.LineEnd.Ctrl+E) |
| `tui.palette.tui.key.None.PageDown.PgDn` | Palette: None: PgDn — Page down | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.PageDown.PgDn) |
| `tui.palette.tui.key.None.PageUp.PgUp` | Palette: None: PgUp — Page up | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.PageUp.PgUp) |
| `tui.palette.tui.key.None.Palette.Ctrl+P` | Palette: None: Ctrl+P — commands | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Palette.Ctrl+P) |
| `tui.palette.tui.key.None.Participants.F8` | Palette: None: F8 — Models | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Participants.F8) |
| `tui.palette.tui.key.None.Quit.Ctrl+C` | Palette: None: Ctrl+C — Cancel running work; otherwise quit | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Quit.Ctrl+C) |
| `tui.palette.tui.key.None.Redraw.Ctrl+L` | Palette: None: Ctrl+L — Clear and repaint the screen | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Redraw.Ctrl+L) |
| `tui.palette.tui.key.None.Regenerate.r` | Palette: None: r — Regenerate reply | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Regenerate.r) |
| `tui.palette.tui.key.None.Retry.t` | Palette: None: t — Retry reply | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Retry.t) |
| `tui.palette.tui.key.None.Search.Ctrl+F` | Palette: None: Ctrl+F — Search | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Search.Ctrl+F) |
| `tui.palette.tui.key.None.SearchPrevious.Shift+Enter` | Palette: None: Shift+Enter — Previous search match; newline in the composer (Kitty) | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.SearchPrevious.Shift+Enter) |
| `tui.palette.tui.key.None.Select.Space` | Palette: None: Space — Select reply | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Select.Space) |
| `tui.palette.tui.key.None.Stop.x` | Palette: None: x — Stop reply | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Stop.x) |
| `tui.palette.tui.key.None.Suspend.Ctrl+Z` | Palette: None: Ctrl+Z — Suspend unavailable: notice explains Ctrl+C to quit | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Suspend.Ctrl+Z) |
| `tui.palette.tui.key.None.Trace.F9` | Palette: None: F9 — Trace claim | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Trace.F9) |
| `tui.palette.tui.key.None.Up.Up` | Palette: None: Up — Previous | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.None.Up.Up) |
| `tui.palette.tui.key.Some(Actions).Escape.q` | Palette: Some(Actions): q — Close panel | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Actions).Escape.q) |
| `tui.palette.tui.key.Some(Commands).Editor.Tab` | Palette: Some(Commands): Tab — Toggle the topic index in help | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Commands).Editor.Tab) |
| `tui.palette.tui.key.Some(Commands).Globals.g` | Palette: Some(Commands): g — Global keys in help | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Commands).Globals.g) |
| `tui.palette.tui.key.Some(Composer).Editor.Alt+Enter` | Palette: Some(Composer): Alt+Enter — newline | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Alt+Enter) |
| `tui.palette.tui.key.Some(Composer).Editor.Backspace` | Palette: Some(Composer): Backspace — Delete previous character; edit the filter inside help | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Backspace) |
| `tui.palette.tui.key.Some(Composer).Editor.Ctrl+A` | Palette: Some(Composer): Ctrl+A — Select all input | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Ctrl+A) |
| `tui.palette.tui.key.Some(Composer).Editor.Ctrl+J` | Palette: Some(Composer): Ctrl+J — newline | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Ctrl+J) |
| `tui.palette.tui.key.Some(Composer).Editor.Ctrl+R` | Palette: Some(Composer): Ctrl+R — Insert last recipients and focus composer | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Ctrl+R) |
| `tui.palette.tui.key.Some(Composer).Editor.Delete` | Palette: Some(Composer): Delete — Delete next character | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Delete) |
| `tui.palette.tui.key.Some(Composer).Editor.Esc` | Palette: Some(Composer): Esc — Put your draft back after recalling history | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Esc) |
| `tui.palette.tui.key.Some(Composer).Editor.Home` | Palette: Some(Composer): Home — Go to line start | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Home) |
| `tui.palette.tui.key.Some(Composer).Editor.Left` | Palette: Some(Composer): Left — Move cursor left | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Left) |
| `tui.palette.tui.key.Some(Composer).Editor.Left click` | Palette: Some(Composer): Left click — Focus composer or transcript; select clicked reply (SQUAD_MOUSE=off disables capture for native selection) | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Left click) |
| `tui.palette.tui.key.Some(Composer).Editor.Mouse wheel` | Palette: Some(Composer): Mouse wheel — Scroll transcript or roster under pointer | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Mouse wheel) |
| `tui.palette.tui.key.Some(Composer).Editor.Right` | Palette: Some(Composer): Right — Move cursor right | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Right) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Down` | Palette: Some(Composer): Shift+Down — Extend selection down | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+Down) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+End` | Palette: Some(Composer): Shift+End — Select to line end | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+End) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Home` | Palette: Some(Composer): Shift+Home — Select to line start | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+Home) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Left` | Palette: Some(Composer): Shift+Left — Extend selection left | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+Left) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Right` | Palette: Some(Composer): Shift+Right — Extend selection right | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+Right) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Tab` | Palette: Some(Composer): Shift+Tab — Previous suggestion | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+Tab) |
| `tui.palette.tui.key.Some(Composer).Editor.Shift+Up` | Palette: Some(Composer): Shift+Up — Extend selection up | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Shift+Up) |
| `tui.palette.tui.key.Some(Composer).Editor.Up / Down` | Palette: Some(Composer): Up / Down — Recall previous / next submitted input on the first / last line | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Composer).Editor.Up / Down) |
| `tui.palette.tui.key.Some(Confirm).Cancel.q` | Palette: Some(Confirm): q — Cancel plan | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Confirm).Cancel.q) |
| `tui.palette.tui.key.Some(Debug).Escape.q` | Palette: Some(Debug): q — Close panel | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Debug).Escape.q) |
| `tui.palette.tui.key.Some(GuidedMenus).MenuChoice.w` | Palette: Some(GuidedMenus): w — Write or revise the PRD in a result menu | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(GuidedMenus).MenuChoice.w) |
| `tui.palette.tui.key.Some(GuidedMenus).Setup.$` | Palette: Some(GuidedMenus): $ — Switch to the mode prompt | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(GuidedMenus).Setup.$) |
| `tui.palette.tui.key.Some(GuidedMenus).Setup.0` | Palette: Some(GuidedMenus): 0 — Back | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(GuidedMenus).Setup.0) |
| `tui.palette.tui.key.Some(GuidedMenus).Setup.@` | Palette: Some(GuidedMenus): @ — Switch to the member prompt | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(GuidedMenus).Setup.@) |
| `tui.palette.tui.key.Some(ModelPicker).Setup.e` | Palette: Some(ModelPicker): e — Toggle expert model details | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ModelPicker).Setup.e) |
| `tui.palette.tui.key.Some(ModelPicker).Setup.f` | Palette: Some(ModelPicker): f — Select working free models | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ModelPicker).Setup.f) |
| `tui.palette.tui.key.Some(ModelPicker).Setup.j` | Palette: Some(ModelPicker): j — Next model | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ModelPicker).Setup.j) |
| `tui.palette.tui.key.Some(ModelPicker).Setup.k` | Palette: Some(ModelPicker): k — Previous model | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ModelPicker).Setup.k) |
| `tui.palette.tui.key.Some(ModelPicker).Setup.s` | Palette: Some(ModelPicker): s — Include shaky models | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ModelPicker).Setup.s) |
| `tui.palette.tui.key.Some(ModelPicker).Setup.u` | Palette: Some(ModelPicker): u — Use ready models | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ModelPicker).Setup.u) |
| `tui.palette.tui.key.Some(Participants).Escape.q` | Palette: Some(Participants): q — Close panel | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Participants).Escape.q) |
| `tui.palette.tui.key.Some(ResultReader).End.End` | Palette: Some(ResultReader): End — End of document | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ResultReader).End.End) |
| `tui.palette.tui.key.Some(ResultReader).End.G` | Palette: Some(ResultReader): G — End of document | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ResultReader).End.G) |
| `tui.palette.tui.key.Some(ResultReader).ResultDetails.d` | Palette: Some(ResultReader): d — Toggle technical run details / return to result | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ResultReader).ResultDetails.d) |
| `tui.palette.tui.key.Some(ResultReader).Up.Home` | Palette: Some(ResultReader): Home — Start of document | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ResultReader).Up.Home) |
| `tui.palette.tui.key.Some(ResultReader).Up.g` | Palette: Some(ResultReader): g — Start of document | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ResultReader).Up.g) |
| `tui.palette.tui.key.Some(ScanConsent).Confirm.a` | Palette: Some(ScanConsent): a — Approve paid model checks | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ScanConsent).Confirm.a) |
| `tui.palette.tui.key.Some(ScanConsent).Select.f` | Palette: Some(ScanConsent): f — Scan free models | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(ScanConsent).Select.f) |
| `tui.palette.tui.key.Some(Settings).Escape.q` | Palette: Some(Settings): q — Close panel | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Settings).Escape.q) |
| `tui.palette.tui.key.Some(Transcript).Quit.q` | Palette: Some(Transcript): q — Quit from transcript | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(Transcript).Quit.q) |
| `tui.palette.tui.key.Some(WizardKey).Setup.Alt+o` | Palette: Some(WizardKey): Alt+o — Open key page | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.key.Some(WizardKey).Setup.Alt+o) |
| `tui.palette.tui.slash.accept` | Palette: /accept <cellId…> -- <reason> | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.accept) |
| `tui.palette.tui.slash.answer` | Palette: /answer <literal text> | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.answer) |
| `tui.palette.tui.slash.clear` | Palette: /clear  | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.clear) |
| `tui.palette.tui.slash.continue` | Palette: /continue ["<plan>"] | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.continue) |
| `tui.palette.tui.slash.export` | Palette: /export <scope> [contestId] (see scopes below) | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.export) |
| `tui.palette.tui.slash.help` | Palette: /help  | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.help) |
| `tui.palette.tui.slash.judge` | Palette: /judge [debateId] | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.judge) |
| `tui.palette.tui.slash.models` | Palette: /models  | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.models) |
| `tui.palette.tui.slash.ping` | Palette: /ping  | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.ping) |
| `tui.palette.tui.slash.regen` | Palette: /regen [messageId] | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.regen) |
| `tui.palette.tui.slash.save` | Palette: /save [path] | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.save) |
| `tui.palette.tui.slash.set` | Palette: /set [NAME VALUE] (omit to list settings) | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.set) |
| `tui.palette.tui.slash.stop` | Palette: /stop [@nick] | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.stop) |
| `tui.palette.tui.slash.who` | Palette: /who  | [crates/squad-tui/src/palette.rs:45](../../crates/squad-tui/src/palette.rs#L45) | tui | [tui owner evidence](features-tui.md#tui.palette.tui.slash.who) |
| `tui.slash.accept` | /accept <cellId…> -- <reason> | [crates/squad-protocol/src/parser/parser.rs:727](../../crates/squad-protocol/src/parser/parser.rs#L727) | tui | [tui owner evidence](features-tui.md#tui.slash.accept) |
| `tui.slash.answer` | /answer <literal text> | [crates/squad-protocol/src/parser/parser.rs:715](../../crates/squad-protocol/src/parser/parser.rs#L715) | tui | [tui owner evidence](features-tui.md#tui.slash.answer) |
| `tui.slash.clear` | /clear  | [crates/squad-protocol/src/parser/parser.rs:719](../../crates/squad-protocol/src/parser/parser.rs#L719) | tui | [tui owner evidence](features-tui.md#tui.slash.clear) |
| `tui.slash.continue` | /continue ["<plan>"] | [crates/squad-protocol/src/parser/parser.rs:726](../../crates/squad-protocol/src/parser/parser.rs#L726) | tui | [tui owner evidence](features-tui.md#tui.slash.continue) |
| `tui.slash.export` | /export <scope> [contestId] (see scopes below) | [crates/squad-protocol/src/parser/parser.rs:724](../../crates/squad-protocol/src/parser/parser.rs#L724) | tui | [tui owner evidence](features-tui.md#tui.slash.export) |
| `tui.slash.help` | /help  | [crates/squad-protocol/src/parser/parser.rs:723](../../crates/squad-protocol/src/parser/parser.rs#L723) | tui | [tui owner evidence](features-tui.md#tui.slash.help) |
| `tui.slash.judge` | /judge [debateId] | [crates/squad-protocol/src/parser/parser.rs:717](../../crates/squad-protocol/src/parser/parser.rs#L717) | tui | [tui owner evidence](features-tui.md#tui.slash.judge) |
| `tui.slash.models` | /models  | [crates/squad-protocol/src/parser/parser.rs:722](../../crates/squad-protocol/src/parser/parser.rs#L722) | tui | [tui owner evidence](features-tui.md#tui.slash.models) |
| `tui.slash.ping` | /ping  | [crates/squad-protocol/src/parser/parser.rs:721](../../crates/squad-protocol/src/parser/parser.rs#L721) | tui | [tui owner evidence](features-tui.md#tui.slash.ping) |
| `tui.slash.regen` | /regen [messageId] | [crates/squad-protocol/src/parser/parser.rs:718](../../crates/squad-protocol/src/parser/parser.rs#L718) | tui | [tui owner evidence](features-tui.md#tui.slash.regen) |
| `tui.slash.save` | /save [path] | [crates/squad-protocol/src/parser/parser.rs:725](../../crates/squad-protocol/src/parser/parser.rs#L725) | tui | [tui owner evidence](features-tui.md#tui.slash.save) |
| `tui.slash.set` | /set [NAME VALUE] (omit to list settings) | [crates/squad-protocol/src/parser/parser.rs:714](../../crates/squad-protocol/src/parser/parser.rs#L714) | tui | [tui owner evidence](features-tui.md#tui.slash.set) |
| `tui.slash.stop` | /stop [@nick] | [crates/squad-protocol/src/parser/parser.rs:716](../../crates/squad-protocol/src/parser/parser.rs#L716) | tui | [tui owner evidence](features-tui.md#tui.slash.stop) |
| `tui.slash.who` | /who  | [crates/squad-protocol/src/parser/parser.rs:720](../../crates/squad-protocol/src/parser/parser.rs#L720) | tui | [tui owner evidence](features-tui.md#tui.slash.who) |
