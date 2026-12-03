Installed v0.9.0-beta.1 was installed by the public installer into a temporary directory. The installer verified its checksum. The [receipt](installed-mcp-data-receipt.json) pins the installer and installed binary; [full result](results-mcp-data-installed.json) pins the frozen binary, fixture and companion by SHA-256, version and source commit.

All 472 rows ran: 398 PASS, 70 FAIL, 2 NEEDS_DEV_BUILD, 2 NOT_APPLICABLE, zero GAP and zero XFAIL. Exit status is 1. No row was silently skipped. The two dev-only rows each report both transports as NEEDS_DEV_BUILD. The beta binary predates the v27 lifecycle schema, migration preservation, explicit OAuth CA roots and writer-version marker. Diagnostic wording and terminal input differences are listed separately from storage defects. Every unpassed row is listed below; full assertion text and dependency IDs remain in JSON.

Command: `SQUAD_BIN=/tmp/squad-round3-installed/bin/squad SQUAD_E2E_V080=... SQUAD_E2E_RESULT=... bash scripts/e2e/run-mcp-data.sh`.

The helper artifacts were built at ac770308e (fingerprint in JSON). The final candidate helpers were rebuilt after the additional malformed-CA validation fix at 82f8a0b8b. The beta run uses its own recorded immutable copies throughout. The beta carries no embedded source commit; the reported source commit is the local release tag, explicitly labeled in its identity record.

| Feature ID | Status | Evidence / classification |
| --- | --- | --- |
| `data-released-v080-version-step` | FAIL | Both released v0.8.0 and this beta use schema 26; this pair cannot prove the new schema-27 upgrade. Historical layouts remain separate proofs. |
| `data-newer-schema-diagnostic` | FAIL | Beta shows a generic storage error instead of the current explicit newer-schema diagnostic (E2E-DATA-002). |
| `data-migration-01` | FAIL | Beta fails migration with the historical custom view/trigger fixture; preservation repair is absent. |
| `data-migration-02` | FAIL | Beta fails migration with the historical custom view/trigger fixture; preservation repair is absent. |
| `data-migration-03` | FAIL | Beta fails migration with the historical custom view/trigger fixture; preservation repair is absent. |
| `data-migration-04` | FAIL | Beta fails migration with the historical custom view/trigger fixture; preservation repair is absent. |
| `data-migration-05` | FAIL | Beta fails migration with the historical custom view/trigger fixture; preservation repair is absent. |
| `data-migration-06` | FAIL | Beta fails migration with the historical custom view/trigger fixture; preservation repair is absent. |
| `data-migration-07` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-08` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-09` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-10` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-11` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-12` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-13` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-14` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-15` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-16` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-17` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-18` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-19` | FAIL | Beta drops the custom work index and trigger; E2E-DATA-001 reproduction. |
| `data-migration-20` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-21` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-22` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-23` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-24` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-25` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-26` | FAIL | Beta ends at schema 26; required 1.0 lifecycle schema is 27. |
| `data-migration-27` | FAIL | Beta cannot open schema 27, which postdates the release. |
| `data-migration-24-nancy-branch` | FAIL | Historical alternate v24 layout differs from a fresh beta work table; repaired canonical migration is absent. |
| `mcp-output-task-error` | NEEDS_DEV_BUILD | Production artifact has no deterministic clock/race hook; both transport needs are explicit. |
| `mcp-material-directory-swap` | NEEDS_DEV_BUILD | Production artifact has no deterministic clock/race hook; both transport needs are explicit. |
| `mcp-http-oauth` | FAIL | Beta lacks explicit custom CA roots; the trusted fixture cannot reach the discovery-issuer assertion. Dependent OAuth rows remain failed. |
| `data-session-delete-confirmed` | FAIL | Lifecycle command and confirmation contract postdate beta; E2E-DATA-003/004. |
| `data-session-rename` | FAIL | Lifecycle command and confirmation contract postdate beta; E2E-DATA-003/004. |
| `data-session-delete` | FAIL | Lifecycle command and confirmation contract postdate beta; E2E-DATA-003/004. |
| `data-credential-storage` | FAIL | Strict diagnostic contract differs: beta prints Credential presence: present rather than the current PASS/hidden label. This assertion does not establish credential loss. |
| `data-model-roster-edit` | FAIL | Strict diagnostic contract differs: beta prints Credential presence: present rather than the current PASS/hidden label. This assertion does not establish credential loss. |
| `data-writer-version-marker` | FAIL | Private writer-version marker postdates beta. |
| `data-export-tune` | FAIL | TUI treated the bracketed-paste prefix as literal composer input; /save did not acknowledge or write the artifact. CLI/TUI owner area. |
| `mcp-existing-binary-suite` | FAIL | 39 companion tests pass; automatic_mcp_resume_preserves_saved_member_and_judge_bindings and modes_http_generates_private_token_once_and_reuses_it fail. See installed-mcp-companion.log. |
| `mcp-input-startargs-entry-tokens` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-startargs-jury` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-startargs-prompt` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-startargs-participants` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-startargs-request-id` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-startargs-confirm` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-askargs-prompt` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-askargs-participants` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-askargs-request-id` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-askargs-confirm` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-confirmargs-run-id` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-confirmargs-confirm` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-runargs-run-id` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-modeargs-subject` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-modeargs-path` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-modeargs-focus` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-modeargs-members` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-modeargs-max-usd` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-input-modeargs-rounds` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `data-budget-debate-confirm-usd` | FAIL | Conservative dependency gate is not satisfied: mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `data-money-per-run-ceiling` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-ceiling, mcp-http-ceiling, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-http-bind-defaults` | FAIL | Conservative dependency gate is not satisfied: mcp-http-bind-policy, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-progress` | FAIL | Conservative dependency gate is not satisfied: mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-tasks` | FAIL | Conservative dependency gate is not satisfied: mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-limits` | FAIL | Conservative dependency gate is not satisfied: mcp-existing-binary-suite, mcp-stdio-running-task-limit, mcp-http-running-task-limit, mcp-stdio-retained-task-limit, mcp-http-retained-task-limit. This does not assert that every individual field/tool is broken. |
| `mcp-option-mcp-allow-self-confirm` | FAIL | Conservative dependency gate is not satisfied: mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `mcp-option-mcp-oauth-issuer` | FAIL | Beta lacks explicit custom CA roots; the trusted fixture cannot reach the discovery-issuer assertion. Dependent OAuth rows remain failed. |
| `mcp-option-mcp-oauth-audience` | FAIL | Beta lacks explicit custom CA roots; the trusted fixture cannot reach the discovery-issuer assertion. Dependent OAuth rows remain failed. |
| `mcp-option-mcp-oauth-subject` | FAIL | Beta lacks explicit custom CA roots; the trusted fixture cannot reach the discovery-issuer assertion. Dependent OAuth rows remain failed. |
| `mcp-input-alias-entrants` | FAIL | Conservative dependency gate is not satisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. This does not assert that every individual field/tool is broken. |
| `data-save-tune` | FAIL | TUI treated the bracketed-paste prefix as literal composer input; /save did not acknowledge or write the artifact. CLI/TUI owner area. |
