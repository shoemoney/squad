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

## Final commit gate

The full gate runs **after this evidence commit**, so the completion report can
name its exact tested commit without a later documentation-only commit. Its raw
output is retained at `/tmp/squad-e2e-release-trunk-gate.log`; the completion
message reports the actual exit status and test totals. It uses the exact
format/Clippy/workspace-test command in [cli-validation.json](cli-validation.json),
with `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=2` on the shared host.
`uptime` is recorded before starting. No timeout multiplier is increased.

ShellCheck **0.12.0**, the generated CLI inventory check, both TUI inventory checks
and `git diff --check` pass. The dedicated Cargo target and copied binaries are
removed after validation. Shared services and other workers' directories are
untouched. Historical pre-trunk results remain in
[old validation](cli-validation-pre-trunk.json),
[the old complete gate log](cli-workspace-pre-trunk.log.gz),
and [the old partial gate log](cli-workspace-initial.log.gz).
