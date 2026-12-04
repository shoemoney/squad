The public-installer v0.9.0-beta.1 run contains all 483 feature IDs: **375 PASS, 104 FAIL, 2 NEEDS_DEV_BUILD, 2 NOT_APPLICABLE**, zero GAP and zero XFAIL. It exits 1 and completeInventory is true. No row is silently skipped.

The [installer receipt](installed-mcp-data-receipt.json), [full JSON](results-mcp-data-installed.json), [complete console table](results-mcp-data-installed.table.txt) and [companion failure log](installed-mcp-companion.log) retain the evidence. The helper source commit and whole-tracked-tree fingerprint are pinned in the JSON header; the beta source identity is explicitly release-tag evidence because that artifact has no embedded commit.

Command: `SQUAD_BIN=/tmp/squad-round3-installed/bin/squad SQUAD_E2E_V080=... SQUAD_E2E_RESULT=... bash scripts/e2e/run-mcp-data.sh`.

Both source mutation controls pass bootstrap, then fail on a one-byte SQL/prompt change. The final source recheck passes. The public installer verified the beta checksum before the later loopback-only instruction; suite traffic is loopback only.

Failures below distinguish baseline features/fixes, diagnostic presentation differences, observed terminal failures and unproved transport observations. A failed dependency does not assert that every individual field is defective. The observed save-input failures vary between runs. This complete final run is retained without substituting earlier, more favorable results. Every path-refusal and writer-metadata case first requires a successful real rename/delete control, so the beta’s unsupported commands cannot earn a safety PASS.

| Feature ID | Status | Evidence / classification |
| --- | --- | --- |
| `data-export-room-roundtrip` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-released-v080-version-step` | FAIL | The two released artifacts both use schema 26; this pair cannot prove the new schema-27 upgrade. Historical layouts remain separate proofs. |
| `data-newer-schema-diagnostic` | FAIL | Generic storage error instead of the current explicit newer-schema diagnostic (E2E-DATA-002). |
| `data-migration-01` | FAIL | Beta fails migration with the custom view/trigger fixture; preservation repair is absent. |
| `data-migration-02` | FAIL | Beta fails migration with the custom view/trigger fixture; preservation repair is absent. |
| `data-migration-03` | FAIL | Beta fails migration with the custom view/trigger fixture; preservation repair is absent. |
| `data-migration-04` | FAIL | Beta fails migration with the custom view/trigger fixture; preservation repair is absent. |
| `data-migration-05` | FAIL | Beta fails migration with the custom view/trigger fixture; preservation repair is absent. |
| `data-migration-06` | FAIL | Beta fails migration with the custom view/trigger fixture; preservation repair is absent. |
| `data-migration-07` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-08` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-09` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-10` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-11` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-12` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-13` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-14` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-15` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-16` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-17` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-18` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-19` | FAIL | Beta drops the custom work index and trigger: E2E-DATA-001 reproduction. |
| `data-migration-20` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-21` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-22` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-23` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-24` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-25` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-26` | FAIL | Beta ends at schema 26; the required lifecycle schema is 27. |
| `data-migration-27` | FAIL | Schema 27 postdates beta and cannot be opened by it. |
| `data-migration-24-nancy-branch` | FAIL | Alternate v24 work schema differs from fresh beta; repaired canonical migration is absent. |
| `mcp-output-task-error` | NEEDS_DEV_BUILD | Production artifact has no deterministic clock/race hook; both transport needs are explicit. |
| `mcp-material-directory-swap` | NEEDS_DEV_BUILD | Production artifact has no deterministic clock/race hook; both transport needs are explicit. |
| `mcp-http-oauth` | FAIL | Explicit CA-file configuration postdates beta; the missing-CA diagnostic/trusted private issuer fixture cannot be proved. Dependent OAuth rows fail. |
| `data-session-delete-confirmed` | FAIL | Lifecycle command/confirmation contract postdates beta: E2E-DATA-003/004. |
| `data-session-rename` | FAIL | Lifecycle command/confirmation contract postdates beta: E2E-DATA-003/004. |
| `data-session-rename-history` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-confirmation` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-file-policy` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-writer-metadata` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-directory-refusal` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-database-refusal` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-hardlink-refusal` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-receipt-exclusive` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete-confirmation-clean` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-credential-storage` | FAIL | Strict diagnostic label differs: beta says Credential presence: present. Failure does not establish credential loss. |
| `data-model-roster-edit` | FAIL | Strict diagnostic label differs: beta says Credential presence: present. Failure does not establish credential loss. |
| `data-writer-version-marker` | FAIL | Writer-version marker postdates beta. |
| `data-export-tournament` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-grill` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-census` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-crosscheck` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-forge` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-readback` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-trace` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `data-export-tune` | FAIL | Real TUI left the bracketed-paste prefix literal in the composer; /save did not acknowledge or write its destination. CLI/TUI owner area. |
| `mcp-existing-binary-suite` | FAIL | 39 tests pass; automatic_mcp_resume_preserves_saved_member_and_judge_bindings and modes_http_generates_private_token_once_and_reuses_it fail. |
| `mcp-input-startargs-entry-tokens` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-startargs-jury` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-startargs-prompt` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-startargs-participants` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-startargs-request-id` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-startargs-confirm` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-askargs-prompt` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-askargs-participants` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-askargs-request-id` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-askargs-confirm` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-confirmargs-run-id` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-confirmargs-confirm` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-runargs-run-id` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-modeargs-subject` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-modeargs-path` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-modeargs-focus` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-modeargs-members` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-modeargs-max-usd` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `mcp-input-modeargs-rounds` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `data-export-room` | FAIL | Saved-result proof depends on failed data-export-room-roundtrip. |
| `data-budget-debate-confirm-usd` | FAIL | Conservative dependency gate is unsatisfied: mcp-existing-binary-suite. |
| `data-session-resume` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-delete` | FAIL | Lifecycle command/confirmation contract postdates beta: E2E-DATA-003/004. |
| `data-event-replay` | FAIL | Conservative dependency gate is unsatisfied: data-export-room-roundtrip. |
| `data-money-per-run-ceiling` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-ceiling, mcp-http-ceiling, mcp-existing-binary-suite. |
| `mcp-http-bind-defaults` | FAIL | Conservative dependency gate is unsatisfied: mcp-http-bind-policy, mcp-existing-binary-suite. |
| `mcp-progress` | FAIL | Conservative dependency gate is unsatisfied: mcp-existing-binary-suite. |
| `mcp-tasks` | FAIL | Conservative dependency gate is unsatisfied: mcp-existing-binary-suite. |
| `mcp-limits` | FAIL | Conservative dependency gate is unsatisfied: mcp-existing-binary-suite, mcp-stdio-running-task-limit, mcp-http-running-task-limit, mcp-stdio-retained-task-limit, mcp-http-retained-task-limit. |
| `mcp-option-mcp-allow-self-confirm` | FAIL | Conservative dependency gate is unsatisfied: mcp-existing-binary-suite. |
| `mcp-option-mcp-oauth-issuer` | FAIL | Explicit CA-file configuration postdates beta; the missing-CA diagnostic/trusted private issuer fixture cannot be proved. Dependent OAuth rows fail. |
| `mcp-option-mcp-oauth-audience` | FAIL | Explicit CA-file configuration postdates beta; the missing-CA diagnostic/trusted private issuer fixture cannot be proved. Dependent OAuth rows fail. |
| `mcp-option-mcp-oauth-subject` | FAIL | Explicit CA-file configuration postdates beta; the missing-CA diagnostic/trusted private issuer fixture cannot be proved. Dependent OAuth rows fail. |
| `data-option-export-scope` | FAIL | Conservative dependency gate is unsatisfied: data-export-room-roundtrip, data-export-debate, data-export-tournament. |
| `data-option-export-id` | FAIL | Conservative dependency gate is unsatisfied: data-export-debate, data-export-tournament. |
| `data-option-export-output` | FAIL | Conservative dependency gate is unsatisfied: data-export-room-roundtrip. |
| `mcp-input-alias-entrants` | FAIL | Conservative dependency gate is unsatisfied: mcp-stdio-fields, mcp-http-fields, mcp-existing-binary-suite. |
| `data-save-tune` | FAIL | Saved-result proof depends on failed data-export-tune. |
| `data-save-forge` | FAIL | Saved-result proof depends on failed data-export-forge. |
| `data-save-readback` | FAIL | Saved-result proof depends on failed data-export-readback. |
| `data-save-trace` | FAIL | Saved-result proof depends on failed data-export-trace. |
| `data-save-room` | FAIL | Saved-result proof depends on failed data-export-room-roundtrip. |
| `data-save-grill` | FAIL | Saved-result proof depends on failed data-export-grill. |
| `data-save-tournament` | FAIL | Saved-result proof depends on failed data-export-tournament. |
| `data-save-census` | FAIL | Saved-result proof depends on failed data-export-census. |
| `data-save-crosscheck` | FAIL | Saved-result proof depends on failed data-export-crosscheck. |
| `data-export-existing-permissions` | FAIL | Saved-result proof depends on failed data-export-room-roundtrip. |
| `data-session-delete-no-refund` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
| `data-session-deleted-selection` | FAIL | Session lifecycle or deletion safety contract postdates the beta; actual assertions and errors are retained in the full JSON. |
