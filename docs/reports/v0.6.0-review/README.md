# v0.6.0 review fixes

Offline only, dev3, `CARGO_BUILD_JOBS=8`, debug information disabled. No provider calls or real environment files. The first fix was independently pushed as `75a0b53` before continuing. The final gate and paired ten-minute soak measurements are reported with the handoff; raw run logs are retained in `/tmp/squad-review-*` on this worker.

| Item | Finding and reproduction | Change |
| --- | --- | --- |
| 1 | Real. `repeated_provider_fields_have_bounded_accounting` failed: 100 chunks produced 112 submissions. The real-room Sources test failed with 74 UsageRecord and 74 BudgetState events for eight replies (166 total). | Allow only citations and search results; merge source metadata in memory until the terminal snapshot; avoid unchanged reconciliation submissions. The real-room test now records 32 + 32 accounting events (82 total), four of each per reply, and still checks Sources. Shared SSE fixtures now attach provider, fingerprint and tier to every ordinary chunk. |
| 1, rejection suspicion | Not reproduced. `accounting_rejection_after_dispatch_never_retries_a_paid_call` passed on the candidate for a failed acknowledgement, with one HTTP call. It also covers an explicit retryable rejection. | Keep accounting failures as reader errors, which cannot enter transport retry logic. No automatic paid retry is introduced. |
| 2 | Partly real. A generic native-search fee has no established request bound; `unbounded_search_charges_cannot_be_admitted_as_one_search` fails when model-aware pricing merely delegates to the old parser. Sonar Pro Search specifically is documented as $18 per thousand requests, including its multi-step search workflow. | All production reservation paths require model-aware bounded pricing. Allow the documented Sonar per-request fee; refuse other nonzero search fees with COST_UNKNOWN. No speculative search multiplier or unsupported request parameter. State the policy in common CLI/TUI preflights, the upgrade notice, README and cost documentation. |
| 3 | Real. `default_roster_upgrade_notice_is_visible_once_and_explicit_rosters_are_untouched` fails without the notice. | Root-scoped one-time private marker; visible notice with price and six-member configuration. Interactive startup holds the notice until Enter before opening the room. Explicit rosters are unaffected. |
| 4 | Real. `removed_session_is_pruned_from_index` and `temporarily_unreadable_store_keeps_its_recency_when_index_rebuilds` both failed before fixing. | Prune missing entries, retain obstructing UUID paths for precise path errors, preserve cached recency on read errors, and refresh only zero-recency rows when a store heals. The additional healed-index test failed before that last fix. |
| 5 | Real scan; the read-only missing-SHM suspicion is not reproduced on bundled SQLite. `wal_without_shared_memory_remains_readable_and_selectable` verifies the original read-only quick_check and selection both retain committed WAL data without SHM. `selecting_large_session_does_not_scan_its_contents` measured 8,429,941 bytes read while selecting an 8 MiB session and failed its 1 MiB I/O budget. | Schema-only selection with SQLite READ_WRITE for WAL sidecar recovery; full quick_check belongs to explicit doctor diagnostics. Access errors name database/WAL access rather than assert that the directory is unwritable. |
| 6 | Real. `export_refuses_symlink_without_touching_target` failed before the fix. The existing mode test asserted the old tightening policy and is changed to assert preservation of 0644, while retaining new-file 0600 and read-only-file checks. | O_NOFOLLOW before truncation on supported Unix systems; creation mode only, no chmod of existing files. |
| 7 | CRLF/unquoted trailing-space suspicion is not real: the literal env parser already trims them. Surrounding whitespace in quoted/process values is real; `credential_surrounding_whitespace_is_trimmed` failed before fixing. | Trim edge spaces, tabs and CR. Keep embedded whitespace, newline and invalid header-character rejection tests intact. Add a separate CRLF/trailing-space file test. |
| 8 | Real test gap. Fixed sleeps provided no completion evidence. New `signal_mid_stream_restart_accounts_each_provider_call_once` exercises SIGKILL after visible output, actual process restart, recovery, generation lookup, one accounting row per call and exactly 90 microdollars for two distinct 45-microdollar calls. | Replace sleeps with a completed same-member barrier reply and exact dispatch counts. Signal recovery checks both the interrupted call and the separately authorized recovery call, rather than incorrectly treating recovery as free. |
| 9 | Real; left for the terminal worker. `reproduce-startup-signal.py` against the baseline rendered startup, sent SIGTERM, and observed exit 143 with one indexed empty session. | No edits to terminal.rs, room_adapter.rs or event_loop.rs. See handoff below. |

## Terminal-worker handoff for item 9

`TerminalGuard::stand_by_for_signals` in `crates/squad-tui/src/terminal.rs` calls `process::exit(128 + signal)` before the event loop owns signals. This bypasses `StartupAllocation::drop` in CLI main, leaving the new session and index row. A later newest-session resume can select it. Route startup signals through the startup owner's normal return so terminal cleanup and allocation cleanup both run. Startup Ctrl+C key handling already returns `None`; process signals need the same ownership. Retain conventional signal exit codes. The supplied standalone reproduction verifies the current bug without modifying any terminal-worker files.

## Pricing evidence

Checked 2026-11-30: [OpenRouter Sonar Pro Search](https://openrouter.ai/perplexity/sonar-pro-search) describes tokens plus $18 per thousand requests despite internal multi-step workflows. [OpenRouter web search server tools](https://github.com/OpenRouterTeam/docs/blob/main/guides/features/server-tools/web-search.mdx) offer `max_uses` for that server tool, which Squad does not send and which is not a native Sonar cap. Generic unknown search charges therefore fail closed rather than borrowing that unrelated parameter.

## Measurement limits

The paired soaks use the same offline provider binary with routing metadata on every chunk, eight actual roster members (the fixture's seven numbered models plus Perplexity), 30 prompts over ten minutes, paging, search, resizing and a midpoint quit/resume. They use matching debug-build profiles on a busy shared worker; their memory trajectories do not establish optimized throughput or latency. Baseline: 240 completed replies, 5,760 UsageRecord plus 5,760 BudgetState events, or 48 accounting-event rows per reply. RSS slopes were 7,542.8 and 7,588.3 KiB/min in the two process segments. The corrected run's results are retained alongside the final handoff.

## Paired ten-minute soak results

Both runs completed 30 prompts and 240 replies. The configured seven numbered fixture members are joined by Perplexity, giving eight actual members. Both used the same provider fixture binary, provider/fingerprint/tier on every chunk, matching debug profiles and the same interaction schedule, including a midpoint process restart. The after binary already contained some other review fixes; the streaming-accounting implementation matches the final head. SHA-256 and load records are in each run's environment.txt. The comparison is not an isolated memory-leak proof or an optimized benchmark.

| Measure | Before | After |
| --- | ---: | ---: |
| Completed replies | 240 | 240 |
| UsageRecord events | 5,760 | 960 |
| BudgetState events | 5,760 | 960 |
| Accounting-event rows per reply | 48 | 8 |
| All stored events per reply, including amortized prompts | 50.125 | 10.125 |
| First process RSS slope, KiB/min | 7,542.8 | 4,729.3 |
| Resumed process RSS slope, KiB/min | 7,588.3 | 5,204.4 |
| First process RSS slope, MiB/min | 7.37 | 4.62 |
| Resumed process RSS slope, MiB/min | 7.41 | 5.08 |
| Soak exit code | 0 | 1 |

Memory growth decreased, but remained. The corrected soak failed one resize oracle at prompt 30, 80x24: the snapshot after the harness's fixed 0.4-second wait lacked the expected SQUAD header. Every other resize oracle, all paging/search checks, and all reply completions passed. The after run had one-minute host load reaching about 68; no causal attribution of that missed snapshot is established. The failure is preserved, not waived or retried into a green result.

[Baseline summary](/tmp/squad-review-soak-before/summary.json) · [Corrected summary](/tmp/squad-review-soak-after/summary.json) · [Baseline timeline](/tmp/squad-review-soak-before/timeline.tsv) · [Corrected timeline](/tmp/squad-review-soak-after/timeline.tsv) · [Interactive comparison](/tmp/squad-review-soak-comparison.html)


## Gate preparation corrections

The first uninterrupted workspace run on 7b7c63b exited 101, with 2,287 raw passes, 13 failures and 11 ignored entries. The non-timing failures exposed an obstructing indexed-file path being pruned, the startup-failure fixture needing to acknowledge the one-time notice, and the fee fixture needing a documented bounded model. The existing path-error, failed-startup cleanup and exact 39,999/40,000-microdollar admission assertions remain. The notice fixture observes parsed terminal content before pressing Enter, since raw ANSI bytes do not reliably contain rendered phrases.

Nine Tune workflow deadline failures and a PRD human-review control timeout were also preserved. One Tune case passed in isolation in 11.37 seconds. The PRD control still exceeded its unchanged 90-second deadline on dev3 while the 32-core host ran at load around 80 with unrelated spinning Squad test children. No recovery logic or deadline is changed to address that observation. Final verification runs serial test cases on an isolated, exact Git checkout on dev2, after its existing compilations finish. Its exit code and totals are reported in the handoff. No new agent or top-level thread is required for those SSH commands.
