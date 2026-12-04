# Source-established execution records

These records were checked against product source and tests, not granted on trust. Policy edits are confined to the CLI and MCP/data sections of scripts/release/row-policy.json. No workflow, TUI section, product or owner-suite file was edited. No Cargo, native process or provider was executed during these checks.

## APPDATA / LOCALAPPDATA: runnable, not exempt

Product grep finds two distinct uses in crates/squad-protocol/src/config.rs:

- LoadOptions::from_environment reads their path values only inside cfg!(target_os = "windows"). macOS uses HOME/Library/Application Support, Linux uses XDG/HOME.
- collect_environment recognizes both names unconditionally when a value is non-UTF8; it records ConfigError::NonUtf8Environment, displayed as NAME must contain valid UTF-8. This code also runs on supported Unix targets. crates/squad-cli/tests/commands.rs::non_utf8_environment_never_panics_or_prints_values establishes the shared encoding guard pattern (its examples cover other recognized variables).

Therefore the proposed Windows-only exemption for each entire variable would be false. Neither received not_applicable. scripts/release/cli_platform_rows.py adds a supplied-binary observation for each: isolated HOME, /dev/null config, offline doctor, valid-value control, then non-UTF8 value rejection with a nonzero exit and named diagnostic, without echoing the value. The full verifier invokes it on the installed candidate and checks path/hash attestation. Executed proof replaces the owner's stale N/A *label*, preserving that label in legacy_inventory_projection; existing FAIL/GAP/NOT_RUN/XFAIL or an omitted owner row cannot be rescued. The owner's scripts/e2e/inventory.py still lists these names in NOT_APPLICABLE: a later owner cleanup should remove those two entries and assign an executable encoding-guard coverage case. This follow-up does not edit the owner's 100-row file.

## MCP development approvals: withheld

Fetched origin/fix/v1.0.0-mcp-surface at 8fb0bcad87ffa2653e1b204f7991456a3a0c183f and read scripts/e2e/dev_proofs.py and the corresponding production hooks/tests.

- mcp-material-directory-swap: race_case requires e2e-hooks/SQUAD_E2E_RACE_BARRIER, pauses after path-policy validation and swaps a directory before descriptor traversal. A prospective shallow counterpart is mcp-path-rules: run the existing paths_case on both transports, refuse an existing outside-pointing symlink without leaking its sentinel or generating a completion, and accept an ordinary allowed file. That is a containment observation, not a deterministic race proof. No passing observation from the qualified supplied candidate is available, so execution remains shipping and approval_gap is NOT_APPROVED. No hooks/reason/counterpart are installed as an approved development record.
- mcp-output-task-error: clock_case requires SQUAD_E2E_TASK_PENDING and macOS clock interposition using SQUAD_E2E_CLOCK_FILE. It proves the unchanged 1,800,000ms TTL and SDK error branch. Existing task completion/cancel/status tests do not observe that error field. A required shipping journey is recorded in policy: admit a legitimate multi-round task with ordinary delayed loopback responses, keep individual calls within provider timeouts, prove it remains pending until the real advertised TTL, then assert failed plus a nonempty SDK error on both transports. A single stalled request may hit its network timeout first, and the existing BillingProxy catalog hold lasts only ten seconds; neither is an honest TTL counterpart. No such long-running production workload has been established or run. If production bounds preclude it, the owner must define a reachable error-field contract rather than approve a false counterpart. Execution remains shipping/NOT_APPROVED.

The written journeys are gaps, not PASS evidence. The verifier includes approval_gap records in execution_approval_gaps so the missing approvals are visible in its report. The eventual qualified-candidate run must establish the counterpart before any development approval is recorded.

## Older build / newer schema: real executable contract

Read store origin/fix/v1.0.0-store-robustness at d33a38fc834ceef970992ff817fa9762d46a874f and commit 95241437ed342cebd77dae57fa1e7d9559de8882. The latter preflights session version before selection/metadata writes and adds newer_session_interactive_refusal_preserves_database_and_index_bytes. That native test was read, not rerun.

scripts/release/mcp_contract_rows.py now runs a release-owned replacement for newer_schema_case through the unchanged owner's process harness. It creates a real store with the selected shipping binary, reads its actual schema N and checks it against the candidate source, writes PRAGMA user_version=N+1, closes the SQLite writer, snapshots every file under the store, then asks the same binary to open it. It requires a structured tool error or a nonzero startup refusal before MCP initialization, naming newer data and upgrade, with identical store bytes/file set, including sessions.db. The candidate is the older build relative to its own N+1 fixture; no obsolete v0.8 exception or arbitrary schema 999 is used.

Only a PASS from this journey plus its independently recorded candidatePlusOne byte-preservation evidence can credit data-older-binary-newer-schema. If the owner inventory includes the equivalent -contract alias, it receives the same actual observation; the wrapper does not invent an extra alias row. Historical inventory labels are retained; a pre-existing FAIL remains terminal. Missing actual byte evidence stays NOT_RUN. Existing MCP cases, prerequisite receipts, fixture pins and runner exit checks still run; the wrapper does not bypass them.

## Presence.error_code: no non-platform waiver

The real source type is Option<ErrorCode>, serialized as errorCode and omitted when None (crates/squad-protocol/src/envelopes.rs::Presence). Ordinary idle presence has None (squad-core/src/state.rs). The Some(MODEL_UNAVAILABLE) producer is the unavailable-seat branch in squad-core/src/room.rs. MCP calls disable_startup_pings in mcp/mod.rs; missing explicit models are rejected before an unavailable seat is created. The current MCP startup_no_probes_case on each transport proves ordinary startup does not run hidden probes or emit errorCode.

The release wrapper retains those two shipping observations but leaves mcp-output-presence-error-code as GAP even when both pass: absence does not prove non-null serialization. Failed/missing observations remain FAIL/NOT_RUN. There is no N/A waiver. To satisfy the broad non-null field contract, product work must expose a supported MCP unavailable-seat representation carrying Some(MODEL_UNAVAILABLE) through roster/result without hidden startup probes, with executable stdio/HTTP field assertions; or the contract owner must explicitly revise the inventory to the actual omission/refusal contract. No such product change was made here.

## Validation

Pure-Python command: python3 -m unittest discover -s scripts/release -p 'test*.py' — **40 passed**. New tests cover byte-level invalid environment injection, missing/terminal owner rows, N+1 fixture creation, injected index-byte mutation, missing byte evidence, and keeping presence as GAP rather than a waiver. A real-binary mutation regression caught an extra post-mutation subprocess; the controller now refuses immediately after each suite before running a supplemental adapter. [Red/green logs](../reports/v1.0.0-owner-contract-records/).

These are harness/source checks. No supplied-artifact execution is claimed: the next qualified candidate and its helpers are still awaited. The 27 duplicate MCP IDs remain the owner's separate work. No development approval or platform exemption was fabricated, no row was waived, and no workflow push is needed for this commit.
