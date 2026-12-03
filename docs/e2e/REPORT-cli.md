# CLI release evidence after merging the 1.0 trunk

## Original deadline failures: all pass in isolation

The four original completion-deadline tests are unchanged and now pass alone on
the merged trunk. They are load flakes owned by `test/v1.0.0-flake-hunt`.
The provider-limit test initially failed alone while the box was loaded; its
quiet recheck at load **7.68** passed in **17.41 seconds**, reaching the actual
45,015-token round-one and 73,847-token round-two context-limit assertions.
Its earlier failure output is retained, rather than hidden or weakened.

| Target | Test | Latest isolation exit |
| --- | --- | --- |
| `squad-cli --test mcp` | `conformance_http_every_direct_tool_schema_validity_and_refusals` | 0 |
| `squad-cli --test mcp` | `modes_grill_preserves_native_ten_round_limit` | 0 |
| `squad-core --test context_fit` | `every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` | 0 |
| `squad-core --test provider_rejections` | `hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection` | 0 |

[Isolation evidence](cli-isolation-evidence.json.gz) preserves exact commands,
exit statuses, timings, host load and complete output. Commands select the single
test and end with `-- --exact --nocapture`. [Validation metadata](cli-validation.json)
includes the quiet recheck and the earlier loaded failure. No test assertion,
deadline or timeout multiplier was changed and no ignore was added.

## Table counts and process proof

The regenerated [master inventory](FEATURES.md) has **770 rows**:
**361 CLI**, **318 TUI**, **91 MCP/data**. The optimized binary passes all
**44 process cases**, proving **359 CLI rows**. **409 rows** delegate to
[the TUI owner](features-tui.md) and
[the MCP/data owner](features-mcp-data.md). There are **zero GAP rows**.
`APPDATA` and `LOCALAPPDATA` are **not applicable: Windows is not a supported
platform**. They select Windows-only paths and are excluded with that reason,
never counted as passing tests.

All **19 modes** run through saved terminal results and private Markdown exports.
The planning chain runs through goal/file/stdin inputs to byte-checked saved PRDs.
JSON records, output channels, exit categories, doctor pass/fail, configuration
precedence, budgets, model proofs, failover, resume and interruption cleanup have
process assertions. Every subprocess has an isolated HOME and data directory and
uses an owned offline loopback provider.

New trunk coverage proves manual-page output, immutable embedded build identity,
and human/JSON session listings followed by resume using the listed JSON ID.
The assertions follow trunk's contracts: human listings direct the user to JSON
for identifiers; doctor labels credentials PASS/FAIL; missing catalog selectors
and invalid proof budgets return usage exit 2.

[Compact results](cli-results.json) include executable SHA-256 and per-feature
status. [Complete optimized process evidence](cli-process-evidence.json.gz)
contains one clean 44-case run against a copied release binary outside Cargo's
target directory. Its embedded commit is `552d38c13aee0c9a42707458df30d721a7656dda`;
the subsequent commit updates evidence and a source fingerprint, with no product
source changes. The runner supports arbitrary installed or release binaries
without building them; see [runner instructions](../../scripts/e2e/README.md).
The final-commit optimized result is also reported in the completion message.

## Merge reconciliation and inventory review

The merge retains the seven CLI repairs: local slash JSON responses, Grill
request lifetime, prompt-pack doctor validation, JSON progress suppression,
theme usage errors, runtime thread-count validation and tournament-token argument
normalization. Five-shell completions and trunk's manual command share the live
Clap parser. Duplicate completion dependencies and token-flag matches were removed.

The first gate exposed stale generated CLI reference assets and three help
snapshots from trunk's three-shell interface. They were regenerated from the
live five-shell parser; all eight CLI surface tests pass normally.

The next complete gate passed **3,870 tests** and failed only the conservative
TUI source-lock check. Its feature document matched the generator byte for byte;
the only changed fingerprint was CLI-owned `crates/squad-cli/src/main.rs`.
After reviewing that diff, only that entry in the shared source lock was refreshed.
Both TUI inventory tests then passed, including the negative staleness checks.
No TUI feature row, TUI test or PTY test was edited.

## Installed artifacts and platform support

`SQUAD_BIN=/absolute/path/to/installed/squad scripts/e2e/run-all.sh` selects
that artifact for the CLI, TUI and MCP/data owners. It never falls back to a
development candidate. Owner runners receive the same `SQUAD_BIN`, positional
path and compatibility `SQUAD_E2E_BINARY`. Requested owners are attempted;
missing support or dev-only hooks produce **NEEDS_DEV_BUILD**, a reason, a count
and a failing exit status. An explicit `--areas cli` subset keeps other rows
DELEGATED. Three process contract tests cover selection, owner passthrough,
paths with spaces, missing helpers, failures and forbidden GNU utility calls.
They run in the workspace gate via `squad-cli/tests/e2e_inventory.rs`.

The public installer installed and checksum-verified the published
`v0.9.0-beta.1` in a temporary HOME and directory. Its full installed-mode run
attempted all 44 CLI cases and both owners: **27 cases pass, 17 fail** against
current contracts. Master-row results are **101 PASS, 258 FAIL,
409 NEEDS_DEV_BUILD, 2 NOT_APPLICABLE**. The latter 409 need owner test support:
318 TUI rows require the current driver's review-state/adjacent fixture support;
91 MCP/data rows have no owner driver in this checkout. These are explicit
prerequisite results, not passing tests. Every beta failure is listed in
[installed-beta.md](installed-beta.md), with complete output in
[installed-beta-evidence.json.gz](installed-beta-evidence.json.gz).
A failed feature row means its assigned journey did not satisfy the current
contract, rather than a claim that each row is a separate product defect.

The same `SQUAD_BIN` interface passes all 44 CLI cases / 359 rows against the
current optimized artifact. Hashes of the selected binary and both Python
drivers are included in aggregate results. The shell wrapper passes Bash
**3.2.57** parsing and dispatch in an isolated official Bash container. Contract
tests replace `xz`, `gawk`, `gsed`, `timeout` and `sha256sum` with failing stubs;
none is called. Hashing, paths and process timeouts use Python's standard library.
No native macOS execution was available in this Linux worktree; the Bash 3.2
and dependency checks are portability evidence, not a claim of a native Mac run.

## Final commit gate

The full gate runs **after this evidence commit**, so the completion report can
name its exact tested commit without a later documentation-only commit. Its raw
output is retained at `/tmp/squad-e2e-release-trunk-gate.log`; the completion
message reports the actual exit status and test totals. It uses the exact
format/Clippy/workspace-test command in [cli-validation.json](cli-validation.json),
with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=2` on the shared host.
`uptime` is recorded before starting. No timeout multiplier is increased.

One later attempt started quietly but the load rose above 30 before the provider
suite and reproduced its seed-reply timeout. Its output is preserved. The final
attempt uses Cargo's host runner only to queue the three known deadline-sensitive
test executables (`mcp`, `context_fit`, `provider_rejections`) until host load is
below 10 **before exec**. The runner passes every argument and the actual exit
status through unchanged. It performs no retries, changes no test clock, and
logs queue duration and launch load. Its path and hash are in validation metadata.
Other tests start immediately. This keeps the requested gate on the final commit
while running sensitive fixtures on a quiet shared host.

ShellCheck **0.12.0**, both source inventories, installed-runner contracts and
`git diff --check` pass. The dedicated Cargo target and copied/installed binaries
are removed after validation. Shared services and other workers' directories are
untouched. Historical pre-trunk results remain in
[old validation](cli-validation-pre-trunk.json),
[the old complete gate log](cli-workspace-pre-trunk.log.gz),
and [the old partial gate log](cli-workspace-initial.log.gz).
