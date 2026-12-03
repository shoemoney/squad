# CLI release evidence

## Unresolved defects (expected failures)

| Defect | Actual failing test | Observation |
| --- | --- | --- |
| XFAIL `MCP-HTTP-DEADLINE-001` | [crates/squad-cli/tests/mcp.rs](../../crates/squad-cli/tests/mcp.rs)::conformance_http_every_direct_tool_schema_validity_and_refusals | MCP HTTP JSON-RPC body remained pending at the 5-second deadline. |
| XFAIL `MCP-GRILL-DEADLINE-001` | [crates/squad-cli/tests/mcp.rs](../../crates/squad-cli/tests/mcp.rs)::modes_grill_preserves_native_ten_round_limit | tools/call remained pending at the 10-second deadline. |
| XFAIL `CORE-TOURNAMENT-DEADLINE-001` | [crates/squad-core/tests/context_fit.rs](../../crates/squad-core/tests/context_fit.rs)::every_round_replay_with_maximum_entries_stays_within_bounds_and_shares | 15-second deadline; final reply still running, with earlier JUDGE_INVALID_VERDICT records. |
| XFAIL `CORE-PROVIDER-LIMIT-DEADLINE-001` | [crates/squad-core/tests/provider_rejections.rs](../../crates/squad-core/tests/provider_rejections.rs)::hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection | 15-second deadline while waiting for the seed reply to complete; also reproduced standalone. |

All four tests still fail the Cargo gate. These observations do not establish a
root cause; MCP and core changes are outside this command-line repair scope.

The release remains unverified. Two Windows-only CLI branches need native
Windows evidence, and the workspace gate has unresolved failures recorded in
[the validation results](cli-validation.json). Failed tests are expected failures
for this report, named by defect ID there; they still fail the actual Cargo gate.
No assertion or deadline was weakened, and this work added no ignores or removals.

`env.APPDATA` and `env.LOCALAPPDATA` stay GAP because this Linux host has no
Windows execution environment. Both the runner and evidence collector return
failure for those gaps. The sibling owners retain all TUI and MCP/data evidence:
[features-tui.md](features-tui.md) and
[features-mcp-data.md](features-mcp-data.md). Delegated rows are never counted as
passing CLI coverage.

## Inventory and process evidence

The [master inventory](FEATURES.md) has **762 code-derived rows**: **354 CLI**,
**317 TUI**, and **91 MCP/data**. **352 CLI rows** have process-test evidence;
**2 CLI gaps** and **408 delegated rows** remain. The compact
[results](cli-results.json) contain per-feature status and executable SHA-256.
The [compressed process evidence](cli-process-evidence.json.gz) preserves every
command, stdout, stderr and exit status rather than only a success summary.

The portable suite has **41 cases**, including all **19 modes**, each reaching
its saved terminal result and a private Markdown export. Human pauses are
continued through subsequent CLI processes. Debug, Readback, Census and
Tournament use actual answer/selection paths. The planning chain runs from a
goal argument, a file and stdin, checking saved PRD bytes. Isolated HOME, working
and data directories plus an owned loopback provider keep each journey offline.
JSON output is parsed; exit codes are deliberately produced; doctor pass/fail,
config/environment precedence, roster/catalog proofs, budgets, failover, resume,
interrupt cleanup and all five completion shells have process assertions.

[Runner usage](../../scripts/e2e/README.md) describes testing any supplied
executable without building it. The final evidence uses a copied optimized
release artifact outside Cargo's target directory. The wrapper prints a feature
table and writes JSON, returning nonzero for failures or gaps.

Two stale-inventory tests run in the workspace gate. One compares the live Clap
parser and shared mode, slash, setting and key registries to the committed
snapshot; the other rescans production configuration/environment, palette and
MCP sources and compares the generated inventory. New surface entries require
rows and deliberate evidence assignments. A mutation check in a throwaway copy
confirmed that a new production `SQUAD_E2E_MUTATION_PROBE` read breaks inventory
equality. No production source was changed for that check.

## Command-line defects repaired

| Defect | Repair | Process regression in `scripts/e2e/suite.py` |
| --- | --- | --- |
| `/set … --json` persisted a change, then returned `INVALID_ENVELOPE` | Encode local slash responses as versioned command results | `settings` |
| Headless Grill could return during an active round | Track Grill state through request completion | `mode_grill` |
| Doctor passed an invalid prompt directory | Validate the selected prompt pack independently | `environment` |
| JSON commands emitted human progress | Suppress human progress for JSON plan, catalog proof, catalog and theme | `plan`, `catalog_proof`, `models_catalog`, `themes` |
| Invalid theme arguments returned the generic failure category | Return the usage exit category | `themes` |
| `TOKIO_WORKER_THREADS=0` panicked with exit 101 | Validate positive thread counts before constructing a runtime; return configuration exit 3 | `runtime_environment` |
| `--tournament-entry-tokens VALUE --resume MESSAGE` consumed the wrong positional argument | Include the token flag in argument normalization | `mode_tournament` |

Shell completions were absent from the parser. `squad completions SHELL` now
walks the same live Clap tree for Bash, Zsh, Fish, PowerShell and Elvish, before
configuration or credentials are needed. Parser help and examples are covered
by the existing onboarding test as well as the process suite.

## Validation

See [cli-validation.json](cli-validation.json) for exact gate command, integration
revision, expected failures and results. The final gate uses
`CARGO_BUILD_JOBS=6`, the dedicated `squad-targets/e2e-cli` directory and
`RUST_TEST_THREADS=6` to bound independent native harness cases on the shared
host. Test deadlines remain unchanged (`SQUAD_TEST_TIMEOUT_MULTIPLIER=1`).
The gate returned **101**: formatting and Clippy passed; four tests failed across
three targets. Formatting, Clippy, tests and their actual failures are preserved in
[the final gate log](cli-workspace-final.log.gz).

The earlier gate was stopped after it had already failed and its pending native
workflow tests exceeded 45 minutes. Its CLI completions documentation failure
was repaired and the onboarding regression passed. A standalone existing core
provider-limit test also reproduced its 15-second timeout. The complete final
gate supersedes that partial run; [the initial log](cli-workspace-initial.log.gz)
is retained for traceability. Only this task's owned test processes were stopped.

ShellCheck **0.12.0** passes `scripts/e2e/run-all.sh`, including SC2337. The final
source inventory check and `git diff --check` pass. No sibling evidence file was
edited. The dedicated Cargo target and copied artifact are removed after the
recorded validation; shared services and other workers' directories are untouched.
