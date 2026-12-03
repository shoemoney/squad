Round-two evidence on merged release trunk `2ba7d61870950151927dd6108ac7de76f586b9fc` contains **471 feature rows: 462 PASS, 1 XFAIL, 7 GAP and 1 NOT_APPLICABLE**. The [inventory](features-mcp-data.md) and [JSON evidence](results-mcp-data.json) agree on every ID. There are 132 distinct binary cases: 131 PASS and the retained deletion-contract XFAIL. Every feature is accounted for; the release bar is not complete.

The original 22 expected failures are accounted for individually at the top of [the inventory](features-mcp-data.md). The migration defect is fixed: all 28 historical layouts (v1–v27 plus the alternate v24) compare full semantic sqlite_master definitions with a fresh database and preserve data plus custom indexes, triggers and views. The real checksummed v0.8.0 binary creates schema 26; this build migrates it to 27 and resumes real offline sessions. The released executable itself cannot acquire a better future-schema diagnostic retroactively; current-build refusal and the writer marker are the requirements.

Rename passes the original test unchanged. The original unconfirmed-delete test remains XFAIL E2E-DATA-004 because the merged CLI requires `--yes`; its body and assertions remain unchanged. A separate confirmed-delete process test passes and verifies preserved daily spending in the retired ledger. This contract decision belongs to the CLI/session owner.

Seven proof gaps are retained with precise causes and owner handoffs in the inventory: four OAuth rows requiring custom trust-root support, an unreachable non-null presence error, SDK-owned expiry without clock injection, and directory-swap interleaving without process synchronization. The former schema-changing-release gap is closed by the actual 26-to-27 pair.

The three previously deadline-sensitive tests were rerun individually, without changing assertions or timeouts:

| Target / exact test | Isolation result |
| --- | --- |
| tournament_workflows / peer_tied_judge_unavailable_uses_roster_and_records_rule | PASS, 3.01 seconds |
| context_fit / every_round_replay_with_maximum_entries_stays_within_bounds_and_shares | PASS, 5.86 seconds |
| provider_rejections / rejected_http_requests_are_not_requeued_unchanged_and_keep_provider_reason | PASS, 7.02 seconds |

Logs: `/tmp/squad-round2-isolated-tournament.log`, `/tmp/squad-round2-isolated-context.log`, `/tmp/squad-round2-isolated-provider.log`. No flake-hunt implementation was duplicated.

Initial gate attempts found two mechanical Clippy errors in the merged session code (nested conditional and nested formatting); both were fixed. The final exact gate uses:

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

Builds run one at a time using `CARGO_TARGET_DIR="$HOME/squad-targets/e2e-data"` and `CARGO_BUILD_JOBS=6`. No provider calls leave loopback fixtures, and no existing service is stopped. The migration staleness mutation now chooses the next migration number dynamically so adding schema 27 cannot turn its mutation into an already documented ID.

Latest executable supplement: [migration/lifecycle evidence](results-mcp-data-lifecycle.json) records 33 PASS and the retained unconfirmed-delete XFAIL. It repeats the real released upgrade, every historical layout, session listing, original rename/delete, confirmed deletion and writer marker. Rename and confirmed deletion both recreate an absent marker. This supplement has its own executable digest; it is not silently combined with the earlier executable's field observations.


The complete suite and same-executable supplements use digest `06bb995c067c78d1410b999488f2d28ab5f876a07c13502b00f17b2f858f979d`. Supplements correct the credential assertion to the trunk's exact doctor text and read the deleted session ledger at its retired destination; persistence, redaction, spending and byte assertions are retained. Input report hashes and field observations are preserved in JSON. Actual five-minute task retention and HTTP idle eviction pass, as does the retained binary MCP regression matrix.

The latest executable digest is `7d77b59c8588511aedef0e574832e141cf9160effa1e17c61b1cbfa04d650a8d`. Its separate supplement repeats the changed migration/lifecycle/writer paths after the final integration corrections. The intervening product differences are mechanical Clippy fixes, recording writer versions for lifecycle mutations, and preserving triggers on detached views; coverage from different digests is kept separate.

CLI-owner handoff from the full gate: `cli_surface::every_help_output_is_snapshotted` has stale root/session help snapshots after the lifecycle merge, and `cli_surface::generated_reference_is_current` reports stale `dist/cli/squad.bash`. Regenerate the CLI reference using `scripts/generate-cli-reference.py --binary BINARY` and review help snapshots with `INSTA_UPDATE=always cargo test -p squad-cli --test cli_surface`; review all resulting new session subcommand artifacts. These are the sibling's owned files and were left untouched. Cross-machine delivery is unavailable because the supplied environment is not linked; the report is the durable handoff.

Additional CLI-owner failure: `onboarding::every_command_has_descriptions_and_examples` rejects the new `sessions list` help, which has no required examples. Review all new lifecycle subcommands against that unchanged help contract.

A final migration review found that detaching views also detaches their INSTEAD OF triggers. The preservation set now includes triggers on views and restores views first. Every historical fixture includes such a trigger in addition to the original custom index, work trigger and view; the optimized-binary migration supplement passes all 28 layouts after this correction.

The immutable v0.8.0 executable also reproduces E2E-DATA-001 directly: a schema-v1 database containing `released_custom_work_index` migrates to v26 without the index. The lifecycle supplement records its verified binary digest and both schema versions in `releasedUpgrade.releasedCustomWorkIndexLoss`. Already-dropped arbitrary DDL cannot be recreated by a forward repair without its definition; every canonical application index is present, and the fixed migration prevents further loss of custom objects.

TUI-owner handoff: `dead_end::session_picker_empty_and_listing_failure_keep_a_way_back` fails at `crates/squad-tui/tests/dead_end.rs:311`: the empty picker must show “Esc / q close”, “No saved sessions”, and “Ctrl+C exit”. Review the merged lifecycle picker's footer/empty-state behavior against that retained assertion. TUI test/product files are owned by the sibling and were left untouched apart from the earlier mechanical Clippy integration fix.
