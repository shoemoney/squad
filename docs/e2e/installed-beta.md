# Public installed beta process evidence

The public installer installed and checksum-verified published `v0.9.0-beta.1` in an isolated temporary HOME and directory. The suite selected it through `SQUAD_BIN` and executed a private copy. **An installed release binary is identified by hash and version only.** The supplied peeled release commit is informational; it does not attest to clean build sources.

Grill completed in this run, but failed while active in the earlier captured beta run. That failure is preserved under `historicalBetaBeforeSessionIntegration` in the archive; a timing-dependent pass does not establish that the old lifetime defect is fixed.

Candidate SHA-256: `384f2501a297d9658ebd808ffafbc41eccc868b42b844ee3ac41df629a40e6fd`. Supplied release commit: `a8dfd63161d32c83c863bd0e2d572dc7130d5efc`.

Every new run embeds its verdict-input manifest: 675 pinned files, the 825-row registry, all 385 CLI feature mappings, fixture identity and candidate identity. These are fresh observations, not upgraded older results. Older path-only records cannot be collected with the current contract.

**29 CLI cases PASS; 18 FAIL** across all 47 cases. Master totals: **108 PASS, 277 FAIL, 438 NEEDS_DEV_BUILD, 2 NOT_APPLICABLE**. Every failure below remains visible. A failed feature means its assigned journey did not complete the current contract; it is not a claim of 277 separate product defects.

The 345 TUI rows need owner test support and do not attest use of the explicit fixture/manifest. The 93 MCP/data rows have no runner in this checkout. Final acceptance is **FAIL**, exit 1. The paired current artifact passes all **47 CLI cases / 385 CLI rows**; its full aggregate also fails for the same 438 owner prerequisites.

[Complete installer and process evidence](installed-beta-evidence.json.gz) · [Machine-readable results and manifest](installed-beta-results.json)

| Feature ID | Case | Beta difference |
| --- | --- | --- |
| `cli.alias.squad.force-ping` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `cli.alias.squad.skip-ping` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `cli.arg.squad.catalog.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.catalog.prove.cheap` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `cli.arg.squad.catalog.prove.free` | `catalog_free` | Beta emits human catalog-proof progress during JSON output. |
| `cli.arg.squad.catalog.prove.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.catalog.prove.max_usd` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `cli.arg.squad.catalog.prove.model_ids` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `cli.arg.squad.catalog.prove.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.catalog.refresh` | `models_catalog` | Beta emits human catalog progress during JSON output. |
| `cli.arg.squad.catalog.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.completions.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.completions.shell` | `completions` | Beta predates the completions subcommand. |
| `cli.arg.squad.completions.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.doctor.env` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.arg.squad.doctor.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.doctor.online` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.arg.squad.doctor.setup_status` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.arg.squad.doctor.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.bass_ackwards_prd.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.bass_ackwards_prd.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.blow_it_up.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.blow_it_up.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.census.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.census.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.crosscheck.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.crosscheck.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.debate.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.debate.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.debug.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.debug.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.decide.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.decide.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.forecast.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.forecast.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.forge.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.forge.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.grill.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.grill.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.negative_nancy.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.negative_nancy.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.negotiate.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.negotiate.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.probe.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.probe.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.rank.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.rank.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.readback.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.readback.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.room.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.room.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.survey.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.survey.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.tournament.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.tournament.id` | `mode_tournament` | Beta predates tournament-entry-token/resume argument normalization repair. |
| `cli.arg.squad.export.tournament.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.trace.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.trace.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.tune.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.tune.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.export.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.force_ping` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `cli.arg.squad.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.json` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.man.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.man.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.models.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.models.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.modes.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.modes.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.no_catalog_update` | `models_catalog` | Beta emits human catalog progress during JSON output. |
| `cli.arg.squad.plain` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.quiet` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.run.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.run.plan.file` | `plan` | Beta emits human planning progress during JSON output. |
| `cli.arg.squad.run.plan.goal` | `plan` | Beta emits human planning progress during JSON output. |
| `cli.arg.squad.run.plan.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.run.plan.output` | `plan` | Beta emits human planning progress during JSON output. |
| `cli.arg.squad.run.plan.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.run.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.send.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.send.tournament_entry_tokens` | `mode_tournament` | Beta predates tournament-entry-token/resume argument normalization repair. |
| `cli.arg.squad.send.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.delete.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.delete.id` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.arg.squad.sessions.delete.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.delete.with_files` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.arg.squad.sessions.delete.yes` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.arg.squad.sessions.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.list.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.list.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.rename.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.rename.id` | `session_rename` | Beta predates sessions list/rename and its name-validation contract. |
| `cli.arg.squad.sessions.rename.name` | `session_rename` | Beta predates sessions list/rename and its name-validation contract. |
| `cli.arg.squad.sessions.rename.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.sessions.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.setup.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.setup.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.skip_ping` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `cli.arg.squad.theme.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.theme.list.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.theme.list.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.theme.new.from` | `themes` | Existing theme names return generic exit 1 rather than usage exit 2. |
| `cli.arg.squad.theme.new.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.theme.new.name` | `themes` | Existing theme names return generic exit 1 rather than usage exit 2. |
| `cli.arg.squad.theme.new.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.theme.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.arg.squad.version` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.catalog` | `models_catalog` | Beta emits human catalog progress during JSON output. |
| `cli.command.squad.catalog.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.catalog.help.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.catalog.help.prove` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.catalog.prove` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `cli.command.squad.completions` | `completions` | Beta predates the completions subcommand. |
| `cli.command.squad.doctor` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.command.squad.export.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.bass_ackwards_prd` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.blow_it_up` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.census` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.crosscheck` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.debate` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.debug` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.decide` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.forecast` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.forge` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.grill` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.negative_nancy` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.negotiate` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.probe` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.rank` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.readback` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.room` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.survey` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.tournament` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.trace` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.help.tune` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.export.tournament` | `mode_tournament` | Beta predates tournament-entry-token/resume argument normalization repair. |
| `cli.command.squad.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.catalog` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.catalog.prove` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.completions` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.doctor` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.bass_ackwards_prd` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.blow_it_up` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.census` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.crosscheck` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.debate` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.debug` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.decide` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.forecast` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.forge` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.grill` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.negative_nancy` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.negotiate` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.probe` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.rank` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.readback` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.room` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.survey` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.tournament` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.trace` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.export.tune` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.man` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.models` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.modes` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.run` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.run.plan` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.send` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.sessions` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.sessions.delete` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.sessions.list` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.sessions.rename` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.setup` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.theme` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.theme.list` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.help.theme.new` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.man` | `manual` | Beta predates the man subcommand. |
| `cli.command.squad.models` | `models_catalog` | Beta emits human catalog progress during JSON output. |
| `cli.command.squad.modes` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.run` | `plan` | Beta emits human planning progress during JSON output. |
| `cli.command.squad.run.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.run.help.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.run.help.plan` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.run.plan` | `plan` | Beta emits human planning progress during JSON output. |
| `cli.command.squad.sessions` | `sessions` | Human listing contract changed; identifiers remain available in JSON. |
| `cli.command.squad.sessions.delete` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.command.squad.sessions.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.sessions.help.delete` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.sessions.help.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.sessions.help.list` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.sessions.help.rename` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.sessions.list` | `sessions` | Human listing contract changed; identifiers remain available in JSON. |
| `cli.command.squad.sessions.rename` | `session_rename` | Beta predates sessions list/rename and its name-validation contract. |
| `cli.command.squad.theme` | `themes` | Existing theme names return generic exit 1 rather than usage exit 2. |
| `cli.command.squad.theme.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.theme.help.help` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.theme.help.list` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.theme.help.new` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.command.squad.theme.list` | `themes` | Existing theme names return generic exit 1 rather than usage exit 2. |
| `cli.command.squad.theme.new` | `themes` | Existing theme names return generic exit 1 rather than usage exit 2. |
| `cli.completions` | `completions` | Beta predates the completions subcommand. |
| `cli.doctor.census-passes` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.configuration` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.credential-presence` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.daily-accounting` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.data-directory` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.data-directory-mode` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.model-identity` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.openrouter-key-validity` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.openrouter-reachability` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.overall` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.prompt-pack` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `cli.doctor.storage` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.store-integrity` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.doctor.terminal-capabilities` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.exit.0` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.exit.2` | `invalid_arguments` | Current completion-shell validation is unavailable in beta. |
| `cli.file.logs` | `doctor` | Current PASS/FAIL credential-label output differs. |
| `cli.file.theme` | `themes` | Existing theme names return generic exit 1 rather than usage exit 2. |
| `cli.non-tty` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.output.text` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `cli.sessions.delete-confirmation` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.sessions.delete-refusals` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.sessions.delete-retention` | `session_delete` | Beta predates sessions delete, confirmation, retirement and file-retention controls. |
| `cli.sessions.rename-validation` | `session_rename` | Beta predates sessions list/rename and its name-validation contract. |
| `cli.value.squad.completions.shell.bash` | `completions` | Beta predates the completions subcommand. |
| `cli.value.squad.completions.shell.elvish` | `completions` | Beta predates the completions subcommand. |
| `cli.value.squad.completions.shell.fish` | `completions` | Beta predates the completions subcommand. |
| `cli.value.squad.completions.shell.powershell` | `completions` | Beta predates the completions subcommand. |
| `cli.value.squad.completions.shell.zsh` | `completions` | Beta predates the completions subcommand. |
| `env.SQUAD_ALIAS_CACHE_TTL_SECONDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_BUILD_COMMIT` | `version_identity` | Beta version output predates embedded commit/date/target identity. |
| `env.SQUAD_BUILD_DATE` | `version_identity` | Beta version output predates embedded commit/date/target identity. |
| `env.SQUAD_BUILD_TARGET` | `version_identity` | Beta version output predates embedded commit/date/target identity. |
| `env.SQUAD_CATALOG` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `env.SQUAD_CENSUS_PASSES` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_DEBUG_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_FINAL_TURN_WORDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_GRILL_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_JUDGE_FALLBACKS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_JUDGE_MODEL` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_JUDGE_REASONING_EFFORT` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_LOG_LEVEL` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_NEGOTIATE_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_PERSONA_<NICK>` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_PING` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_PING_CACHE_TTL_SECONDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_PING_TIMEOUT_SECONDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_PLAIN` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `env.SQUAD_PLAN_WORDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_PRD_HUMAN_REVIEW` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_PROMPTS_DIR` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_READBACK_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_REASONING_EFFORT` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_REASONING_EFFORT_<NICK>` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_ROOM_WORDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_TEST_CATALOG_HINTS_URL` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `env.SQUAD_TEST_CATALOG_MODELS_URL` | `catalog_proof` | Beta treats missing proof selectors as operation failure rather than usage exit 2. |
| `env.SQUAD_TUNE_GENERATIONS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `env.SQUAD_TURN_WORDS` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.SQUAD_USER_NAME` | `environment` | Beta doctor passes an invalid prompt-pack directory. |
| `env.TERM` | `discovery` | Beta has no completions/manual commands, so the current parser help surface differs. |
| `env.TOKIO_WORKER_THREADS` | `runtime_environment` | Beta panics (101) for an invalid Tokio thread count instead of configuration exit 3. |
| `mode.tournament` | `mode_tournament` | Beta predates tournament-entry-token/resume argument normalization repair. |
| `setting.CENSUS_PASSES` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.DEBUG_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.GRILL_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.NEGOTIATE_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.PRD_HUMAN_REVIEW` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.READBACK_ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.ROUNDS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
| `setting.TUNE_GENERATIONS` | `settings` | Beta persists /set, then reports INVALID_ENVELOPE for its local JSON response. |
