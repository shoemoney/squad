MCP/data evidence for merged release trunk `3d8b4ab8b98ab48f4da1af97d73ec608bf083a9a` contains **471 feature rows: 462 PASS, 1 XFAIL, 7 GAP and 1 NOT_APPLICABLE**. The [inventory](features-mcp-data.md) and [JSON evidence](results-mcp-data.json) agree on every ID. There are 132 distinct binary cases: 131 PASS and the retained deletion-contract XFAIL. The release bar is not complete.

The previous 22 expected failures are listed individually with defect IDs and owner areas at the top of the inventory. Nineteen historical migration failures and rename now pass; the immutable released diagnostic is not applicable; the unchanged delete test remains an explicit contract mismatch.

**E2E-DATA-001 is fixed for future upgrades.** All 28 historical layouts (v1–v27 plus the alternate v24) compare every semantic sqlite_master column with a fresh database. Physical root pages are excluded because they depend on allocation order. The fixtures preserve custom indexes, work triggers, views and INSTEAD OF view triggers, as well as sentinel rows and subsequent real offline work. Views and their triggers are detached and restored transactionally in dependency order. Nancy's follow-up alteration is idempotent. The former hard-coded schema-26 store assertion now compares the migrated version to a fresh database and passes, retaining its constraint and custom-object checks.

The checksummed **released v0.8.0 binary directly reproduces the old loss**: it opens a schema-v1 database containing a custom work index, migrates to v26 and drops that index. The JSON records the binary digest and both versions in `releasedUpgrade.releasedCustomWorkIndexLoss`. Users taking that path could already have lost custom DDL. Arbitrary lost definitions cannot be reconstructed on open without a backup or the original CREATE statement; no guessed automatic repair can safely restore them. Every canonical application object matches a fresh database after every historical migration, so no missing application index requiring a forward repair remains identified.

The real v0.8.0 executable also creates real offline sessions in schema 26; the merged build opens, migrates to 27, preserves events/history/attempts and resumes them. This closes the former schema-changing-release GAP. E2E-DATA-002 cannot be fixed in that immutable executable: the tested current requirement is a clear, non-destructive newer-schema refusal, plus a private writer-version marker. Downgrade reads/writes warn and retain the highest writer version; rename and confirmed delete also create an absent marker.

Rename passes the original test unchanged. The original unconfirmed-delete test remains **XFAIL E2E-DATA-004** because the merged CLI requires `--yes`; its body and assertions remain unchanged. A separate confirmed-delete process test passes, verifying removal of conversation/discovery while retaining daily spend and a tombstone. Resolving the original confirmation contract belongs to the CLI/session owner; no lifecycle implementation was duplicated here.

Seven proof gaps remain with exact reasons and owner handoffs in the inventory: four OAuth rows require custom trust-root support absent from the webpki-only discovery client; non-null presence errors are unreachable through the current MCP resolution path; task expiry is scheduled by the SDK without an injectable process clock; and deterministic directory-swap interleaving needs a process synchronization seam. Unit/helper coverage is not credited as process E2E. These are limitations, not positive coverage claims.

The complete suite and exact-export supplement use frozen executable digest `eed058662ffd655360ad533f2ae100edc06047e490f620f0e7f6cfc2b1cceed4`. The JSON preserves both input report hashes and field observations. Human exports now have presentation formatting, so exact transcript identity and file equality use the versioned raw JSON contract; human output is separately required to succeed with substantial content. Identity, permissions, symlink refusal, event replay and no-spending assertions remain. All 20 export/save scopes, the retained MCP matrix, task limits, real five-minute retention, and HTTP idle eviction pass. The [earlier optimized-binary supplement](results-mcp-data-lifecycle.json) is historical evidence from before the final trunk merge; current complete evidence supersedes it.

The original deadline-sensitive tests passed individually without changed assertions/timeouts: `peer_tied_judge_unavailable_uses_roster_and_records_rule` (3.01 seconds), `every_round_replay_with_maximum_entries_stays_within_bounds_and_shares` (5.86 seconds), and `rejected_http_requests_are_not_requeued_unchanged_and_keep_provider_reason` (7.02 seconds). The next full gate exposed six additional deadline occurrences; each exact test was then run alone and passed. The corrected store test passed too:

| Target | Exact test | Result | Test seconds |
| --- | --- | --- | --- |
| guided_nancy_migration | both_development_v24_databases_keep_work_constraints_and_custom_objects | PASS | 0.42 |
| provider_rejections | hidden_lower_provider_limit_reproduces_round_one_success_then_round_two_rejection | PASS | 19.70 |
| tournament_workflows | peer_tied_judge_unavailable_uses_roster_and_records_rule | PASS | 3.86 |
| tournament_workflows | peer_below_quorum_is_labelled_as_judge_fallback | PASS | 2.57 |
| tournament_workflows | ballots_receive_complete_long_entries_and_end_with_strict_json_instructions | PASS | 2.58 |
| tournament_workflows | peer_jury_keeps_eliminated_voters_and_delivers_private_critiques | PASS | 1.99 |
| tournament_workflows | judge_http_failure_carries_sanitized_provider_status_and_message | PASS | 1.80 |

No flake-hunt implementation or timeout adjustment was duplicated. Isolation logs are `/tmp/squad-round2-isolated-TEST_NAME.log`; the structured list is `/tmp/squad-round2-isolations-final.json`.

CLI-owner handoff: `cli_surface::every_help_output_is_snapshotted` has stale help after adding session subcommands; `cli_surface::generated_reference_is_current` reports stale `dist/cli/squad.bash`; `onboarding::every_command_has_descriptions_and_examples` rejects `sessions list` help without required examples. Regenerate CLI reference with `scripts/generate-cli-reference.py --binary BINARY`, review snapshots with `INSTA_UPDATE=always cargo test -p squad-cli --test cli_surface`, and review examples for all new lifecycle subcommands. These are sibling-owned files and were left untouched, apart from retaining both PTY tests while resolving the trunk merge.

TUI-owner handoff: `dead_end::session_picker_empty_and_listing_failure_keep_a_way_back` fails at `crates/squad-tui/tests/dead_end.rs:311`, which expects “Esc / q close”, “No saved sessions”, and “Ctrl+C exit”. Review the merged lifecycle picker's footer/empty state against that retained assertion. TUI files were left untouched apart from the mechanical Clippy integration fix. The TUI `e2e_inventory::every_interactive_source_change_requires_an_inventory_review` guard also reports “TUI inventory is stale. Review interactive changes and regenerate with --write.” Review the integrated session lifecycle controls and their coverage before regenerating `scripts/e2e/tui_inventory.py --write`; the sibling-owned source lock was not bypassed. T3 handoff delivery was attempted but the supplied environment is unlinked and the thread is unavailable in this runtime; no delivery is claimed.

The final exact workspace gate completed on the settled merged source: **formatting PASS, Clippy PASS, workspace tests FAIL (exit 101)**. Five tests fail across four sibling-owned CLI/TUI targets, listed above. No MCP, store, core or deadline test fails in this final run. The [native gate receipt](validation-mcp-data-native.json) records the exact failures, source digest, log checksum and isolated reruns. The command is:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Builds run one at a time using `CARGO_TARGET_DIR="$HOME/squad-targets/e2e-data"` and `CARGO_BUILD_JOBS=6`. No real provider calls or inherited credentials are used by the E2E harness. The staleness checker and mutation tests pass; the migration mutation dynamically chooses the next version so a newly added migration cannot make its guard test falsely pass. The main executable differs from the native gate's executable only in build metadata from a subsequent harness/docs commit; Rust product sources are identical.

Validation history: the preceding full gate completed with 11 failed tests across six targets, before the schema assertion correction and final release-trunk merge. Initial gate attempts also identified two mechanical Clippy problems in merged lifecycle code; both were fixed. These older runs are not presented as the final merged gate result.

Final gate log: `/tmp/squad-round2-union-gate.log`. All six previously timed-out exact tests pass in this full run as well as in their isolated reruns.

After all owned test processes exited, the dedicated `e2e-data` target and temporary frozen copies were removed. No existing service was stopped. The final fetch confirms release trunk remains the tested merged `3d8b4ab8b98ab48f4da1af97d73ec608bf083a9a`.
