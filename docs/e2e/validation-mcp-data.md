MCP/data evidence for integration base `a8dfd63161d32c83c863bd0e2d572dc7130d5efc` contains **468 feature rows: 438 PASS, 22 XFAIL and 8 GAP**. The [inventory](features-mcp-data.md) and [JSON evidence](results-mcp-data.json) agree on every ID. There are 129 distinct binary case IDs: 107 pass and 22 expose named defects. XFAIL and GAP both make the runner exit nonzero.

Money and data failures remain release blockers:

- E2E-DATA-001: migrations starting at v1–v19 drop a custom index on `work`. All 19 preservation assertions remain. Application and sentinel rows survive; versions v20–v26 and the alternate v24 layout pass.
- E2E-DATA-002: the immutable released v0.8.0 executable gives a generic error for a newer database. The current build gives an upgrade instruction and leaves the database unchanged.
- E2E-DATA-003 / E2E-DATA-004: session rename and delete workflows do not exist. Each test first creates a real session and retains its lifecycle success assertion.

The eight gaps cover four OAuth rows needing a trusted HTTPS issuer/JWKS fixture, a non-null presence error code, the SDK 30-minute task-error branch, a deterministic real-process directory-swap race, and a schema-changing upgrade from the actual released v0.8.0 executable. Both released and current executables use schema 26. Actual released sessions are preserved and resumed; 27 historical database layouts exercise schema-changing migrations separately. The directory-swap fix has helper-level proof, which is not credited as end-to-end evidence.

The recorded binary checks include every MCP tool with valid, invalid and hostile input on both transports; progress, concurrent calls and cancellation; cumulative daily admission; 84 seeded mixed ledger operations; full member exhaustion and judge fallback; catalog removal; all 20 Markdown export/save scopes; credential/config storage; and logs. Task retention and HTTP idle eviction use real five-minute waits. The 39-test native binary MCP matrix passes.

Merged security checks cover private permissions on existing exports and logs, structured-property credential redaction, safe fallback when scrubbing invalidates the MCP protocol, and provider-reflected credentials in streamed output and HTTP errors. The reflected credential never reaches durable events/history. Report fields are compared with stored artifact values while checking private-field omission and consistent public source aliases.

Every run freezes its executable. The complete runner and corrective supplements use the same binary digest: `a23da3b2267fad17d6001c0d1d19b42e4a081d4997e88448e4ced6b4984e5f61`. The JSON preserves input-run checksums, field observations, full historical schema definitions and the verified release receipt. One diagnostic run read a partially rendered roster footer and compared a file before save completion; the synchronization now waits for the count/footer and completed-save acknowledgment. All 22 export/storage reruns pass with the original byte/count assertions retained, and overwrite refusal is explicitly acknowledged.

The inventory checker and mutation tests pass for added tools, input fields, projection fields, nested report fields, migrations, export-format options and budget settings without table rows.

The final merged workspace gate exits 101. Formatting and Clippy pass. Tests report **3733 passing test lines and 1 failure**, in `squad-core::tournament_workflows`. `peer_tied_judge_unavailable_uses_roster_and_records_rule` exceeded the existing 15-second completion deadline at `crates/squad-core/tests/support/tournament_fixture.rs:130`. Its assertion and deadline are retained. The full gate command was:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

The gate uses `CARGO_TARGET_DIR="$HOME/squad-targets/e2e-data"` and `CARGO_BUILD_JOBS=6`. The merged Rust/Cargo sources have not changed during this gate. Python coverage extensions and table updates were checked independently. The full local log is `/tmp/squad-mcp-data-merged-gate.log`.

Validation history is retained: before the latest integration merge, one full gate had 16 deadline failures across four targets, and another had 3,720 passing test lines and four tournament deadline failures. No assertion or deadline was relaxed. Those earlier results are not presented as coverage of the newly merged code.

The final integration reference was fetched and checked before cleanup: it remains the tested, merged base a8dfd6316.

The dedicated build target was removed after all owned test processes exited. No existing service was stopped.
