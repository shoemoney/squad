# CLI release evidence after merging the 1.0 trunk

## Reproduced core defect

**XFAIL `CORE-PROVIDER-LIMIT-DEADLINE-001`** — the unchanged test
[`hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection`](../../crates/squad-core/tests/provider_rejections.rs#L310)
failed alone after merging `origin/release-1.0.0` at `3d8b4ab8b98ab48f4da1af97d73ec608bf083a9a`.
The loopback fixture hit the 15-second completion deadline in
[tournament_fixture.rs](../../crates/squad-core/tests/support/tournament_fixture.rs#L100)
with three reply work rows completed and one still running, all at attempt 1.
The context-limit outcome assertions were not reached. This is a reproduced
core test/workflow failure; the observation alone does not identify its cause.
The actual test remains failing, with its assertions and deadline unchanged.

Exact reproduction (dedicated target, four build jobs, two test threads):

```bash
cargo test -p squad-core --test provider_rejections \
  hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection \
  -- --exact --nocapture
```

Exit **101**, test execution **30.17 seconds**, one failed and three filtered out.
[Isolation evidence](cli-isolation-evidence.json.gz) contains all four exact
commands, exit statuses, timings, host load and complete output.

## Previous completion-deadline failures

These three unchanged tests passed alone on the merged trunk. Per release
ownership, they are load flakes owned by `test/v1.0.0-flake-hunt`; no test was
edited or ignored here. [Validation metadata](cli-validation.json) records the
commands, each ending with `-- --exact --nocapture`.

| Target | Test | Isolation exit |
| --- | --- | --- |
| `squad-cli --test mcp` | `conformance_http_every_direct_tool_schema_validity_and_refusals` | 0 |
| `squad-cli --test mcp` | `modes_grill_preserves_native_ten_round_limit` | 0 |
| `squad-core --test context_fit` | `every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` | 0 |

## Table counts and process proof

The regenerated [master inventory](FEATURES.md) has **770 rows**:
**361 CLI**, **318 TUI**, **91 MCP/data**. The current process evidence proves
**359 CLI rows** with **44 passing cases**; **409 rows** delegate to
[the TUI owner](features-tui.md) and
[the MCP/data owner](features-mcp-data.md). There are **zero GAP rows**.
`APPDATA` and `LOCALAPPDATA` are **not applicable: Windows is not a supported
platform**. They select Windows-only paths and are excluded with that reason,
never counted as passing tests.

The suite includes all **19 modes** through saved terminal results and private
Markdown exports, and the planning chain through goal/file/stdin inputs to
byte-checked saved PRDs. JSON records, output channels, exit categories,
doctor pass/fail, configuration precedence, budgets, model proofs, failover,
resume and interruption cleanup have process assertions. Every subprocess has
an isolated HOME and data directory and uses an owned offline loopback provider.

New trunk coverage proves manual-page output, immutable embedded build identity,
and human/JSON session listings followed by resume using the listed JSON ID.
The assertions follow trunk's current contracts: human session listings direct
the user to JSON for identifiers; doctor labels credential presence PASS/FAIL;
missing catalog proof selectors and invalid budgets return usage exit 2.
The source-derived stale-inventory tests pass with the regenerated parser snapshot.

[Compact results](cli-results.json) include executable SHA-256 and per-feature
status. [Full process evidence](cli-process-evidence.json.gz) preserves the
initial full sweep and focused reruns, including their earlier assertion failures;
the latest result for each of the 44 cases passes. The supplied executable was
the merged development binary. The runner supports arbitrary installed or release
binaries without building them; see [runner instructions](../../scripts/e2e/README.md).

## Repairs retained from the CLI branch

The merge retains the seven tested CLI repairs: local slash JSON responses,
Grill request lifetime, prompt-pack doctor validation, JSON progress suppression,
theme usage errors, runtime thread-count validation, and tournament-token argument
normalization. Five-shell completions and trunk's manual command share the live
Clap parser. The duplicate token-flag match and duplicate completion dependency
introduced by overlapping changes were removed during merge reconciliation.
The first gate exposed stale generated CLI reference assets and three help
snapshots from trunk's three-shell interface. They were regenerated from the
live five-shell parser; all eight CLI surface tests passed. That superseded gate
was stopped after those failures, and the full gate restarts on the final commit.

## Final commit gate

The full gate runs **after this evidence commit**, so the completion report can
name its exact tested commit without a later documentation-only commit. Its raw
output is retained at `/tmp/squad-e2e-release-trunk-gate.log`; the final completion
message reports the actual exit status and test totals. It uses the exact
format/Clippy/workspace-test command in [cli-validation.json](cli-validation.json),
with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=2` on the shared host.
`uptime` is recorded before starting. No timeout multiplier is increased.

ShellCheck **0.12.0**, the generated inventory check and `git diff --check` pass.
The dedicated Cargo target is removed after validation. Shared services and
other workers' directories are untouched. The pre-trunk gate is historical:
[old validation](cli-validation-pre-trunk.json),
[old complete gate log](cli-workspace-pre-trunk.log.gz),
and [old partial gate log](cli-workspace-initial.log.gz).
