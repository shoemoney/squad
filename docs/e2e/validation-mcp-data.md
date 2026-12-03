**Current merged head: verification in progress. The results below belong to the previous integration base.**

MCP/data release evidence contains **459 feature rows: 430 PASS, 22 XFAIL and 7 GAP**. There are no unexpected binary-suite failures. The JSON records 125 distinct binary case IDs: 103 pass and 22 expose named defects. XFAIL and GAP both make the release runner exit nonzero.

The [feature inventory](features-mcp-data.md) maps code locations to assertions. The [JSON evidence](results-mcp-data.json) contains field observations, complete historical schema definitions, the release checksum receipt, and execution provenance. One complete runner plus supplements of stronger report, branch and all-request probe assertions used frozen copies of the same executable, SHA-256 `1903609739c7cfd2d5302240b59755c90c857b092b9ca35732ab117080aa1f6f`. Every case uses isolated storage and loopback fixtures. No real provider calls are needed.

Money and data failures remain release blockers:

- E2E-DATA-001: migrations starting at v1–v19 drop a custom index on `work`. Those 19 tests retain the preservation assertion. Application data and sentinel rows survive; versions v20–v26 and the alternate v24 layout pass.
- E2E-DATA-002: the immutable released v0.8.0 executable gives a generic error for a newer database. The current build now gives a clear upgrade instruction and leaves the database unchanged.
- E2E-DATA-003 and E2E-DATA-004: session rename and delete workflows do not exist. Each test first creates a real offline session and retains the assertion that the requested lifecycle operation succeeds.

The seven remaining gaps are four OAuth rows requiring a trusted HTTPS issuer/JWKS fixture, the non-null presence error-code branch, the SDK task-error branch requiring its 30-minute timeout, and a schema-changing upgrade from the released v0.8.0 executable. The latter cannot be demonstrated across these two binaries: both use schema 26. Actual released sessions are preserved and resumed; 27 independent historical database layouts exercise schema-changing migrations separately.

Other recorded checks include every MCP tool with valid, invalid and hostile input on both transports; concurrent calls; progress and cancellation; cumulative daily admission; 84 seeded mixed money operations; full member fail-over exhaustion; judge fallback; removed catalog models; every Markdown export scope and saved result; credential/config storage; and logs. The 39-test native binary MCP matrix passes. Task limits and idle eviction use real elapsed five-minute waits. Report fields are compared with persisted artifact values while verifying private-field omission and consistent public source aliases.

The inventory checker and its mutation tests pass. Added tools, input fields, projection fields, nested report fields, migrations, export-format options and budget settings without a table row are rejected.

The exact final workspace gate completed with exit 101. Formatting and Clippy pass. Tests report **3720 passing test lines and four failures**, all in `squad-core::tournament_workflows` at the existing 15-second completion deadline (`tests/support/tournament_fixture.rs:130`). No deadline or assertion was relaxed. The failing tests are:

- `judge_http_failure_carries_sanitized_provider_status_and_message`
- `peer_below_quorum_is_labelled_as_judge_fallback`
- `six_entrant_tournament_has_k_minus_one_rounds_and_only_one_preceding_result`
- `peer_tied_judge_unavailable_uses_roster_and_records_rule`

The command was:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

It uses `CARGO_TARGET_DIR="$HOME/squad-targets/e2e-data"` and `CARGO_BUILD_JOBS=6`. The integration base was fetched and merged before the gate (`50f98d5eee32f1ca1011845906d881a807b91038`). Rust and Cargo sources have not changed during this gate; Python extensions and the updated inventory were checked independently.

An earlier gate passed formatting and Clippy but reported 16 deadline failures: one MCP test, one context-fit test, seven tournament workflow tests and seven tuning workflow tests. The assertions and deadlines were retained. The independent MCP matrix passed again. These earlier failures are retained as validation history, rather than hidden by changing timeouts.

The complete local gate log is `/tmp/squad-mcp-data-final-gate.log`; its SHA-256 is recorded in the JSON. The workspace failure is separate from the binary evidence table and remains a release blocker.

The dedicated build target was removed after every owned test process exited. No service was stopped. Integration advanced before the final merge. The evidence above applies to base 50f98d5; the merged MCP/export/credential changes are being rebuilt and verified separately.
