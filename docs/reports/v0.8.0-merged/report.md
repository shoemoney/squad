# v0.8.0 complete integration

Branch: `integration/v0.8.0-merged`, on dev2. The starting checkout already
contained `2241fae6`, the restored-result/startup priority fix, on top of
`feaedecc`. No edits or pushes target `integration/v0.8.0`, main or tags.

## Merge order and resolutions

1. `origin/main` at `03bae31b` was already an ancestor, through merge
   `a6d24d1c`; the explicit merge therefore reported “Already up to date.”
2. `672cb9a45abe1770c0e637f1328fff47fa797a8a` merges
   `origin/integration/v0.8.0-features` at `676a336c` and was pushed immediately
   after the focused suites passed.
   Five files had textual conflicts:
   - `CHANGELOG.md`: retain all three newer stored-result/admission entries
     and the feature branch's theme-picker help/exit entry, plus every
     automatically merged theme, MCP and macOS entry.
   - `crates/squad-protocol/src/requests.rs`: keep `FollowupStart` alongside
     `ContestPreview` and `GrillPlanPreview` with their complete fields.
   - `crates/squad-core/src/router/mod.rs`: retain stored-reference resolution,
     canonical parsing and fresh contexts; also preserve MCP's supported-mode
     check, literal-content installation after control-command validation,
     forced cost previews and Grill admission. All three request kinds remain
     generation admissions for storage-capacity checks.
   - `crates/squad-cli/tests/offline_fixture.rs`: the union has 30 scenarios,
     preserving large plans, ping timeout response and MCP free-model fixtures.
   - `crates/squad-cli/tests/support/guided_pty.rs`: wait for the actual persisted
     nonempty saved file as well as the integration branch's visible Saved
     indicator before selecting PRD. Neither timeout nor assertion is relaxed.

README, PTY portability, dead-end/help coverage, palette safety and the capture
harness merged automatically. The canonical PTY keeps newer recovered work
visible and rejects a stale result menu. Palette safety checks all nine choices
in both guided and expert forms. Current documentation counts nineteen modes;
the legacy storage-claim and outcome matrices now include Nancy as the nineteenth.
Historical release statements retain their dated scope.

## Verification

The focused TUI/storage suites passed **149 tests, zero failures**; the CLI
fixture/MCP/real-PTY suites passed **121 tests, zero failures**. All ignored counts
were zero. The first focused invocation caught a duplicate Nancy help example
introduced during the mode-count sweep; the preexisting example was retained
and the duplicate removed. A launcher invocation exited 126 before running Cargo;
only the corrected invocation is counted. The added Nancy happy-path regression
passes. No assertions, business checks or timeouts were relaxed.

The exact full gate, shell checks and serial CI command run sequentially in
`squad-v080-merged-final.service`, capped at 20 GiB without swap. Every stage has
an explicit exit record under `docs/reports/v0.8.0-merged/validation`. Builds use only
`/data/cache/targets/v080-merged`, eight Cargo workers (four for Nextest), and
never overlap. Required color environment variables are cleared for Rust gates.
All provider tests/captures use loopback fixtures and synthetic credentials.

The initial full run finished with 2,781 reported passes, 15 ignored and one
failing PTY case (two failure summaries because its supervised child also
prints a summary). `session_switch_then_models_keeps_destination_and_scan_ledger`
queried the new destination before navigation installed its application schema:
SQLite reported “no such table: attempts.” The existing Input/footer predicate
could match a partial redraw. Commit `5dbf713e` waits for a successful read-only
ledger query as well as the visible room, then retains every original scan,
source/destination accounting and resume assertion. Read-only access cannot
create a database if it runs too early. The complete PTY suite then passed
**32/32**. The corrected full gate passed after the host restart. Earlier temporary logs
were lost in the reboot; those attempts are not claimed as passing gates.

The restarted exact full gate passed **2,782 reported tests, zero failures,
15 ignored**. Formatting and warnings-denied all-target Clippy passed. All three
setup scripts and shellcheck exited zero. Durable logs and exit records live
in `validation/`; serial CI-profile Nextest passed **2,780/2,780 tests, zero failures, 15 skipped**
in **1,582.936 seconds**.

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
bash scripts/test-setup.sh
bash scripts/test-setup-doctor.sh
bash scripts/test-update-homebrew-tap.sh
shellcheck setup.sh scripts/*.sh
RUST_TEST_THREADS=1 NEXTEST_TEST_THREADS=1 CARGO_BUILD_JOBS=4 OPENROUTER_API_KEY="" SQUAD_TEST_TIMEOUT_MULTIPLIER=10 cargo nextest run --workspace --locked --profile ci
python3 scripts/onramp-evidence.py --themes --output docs/reports/v0.8.0-merged/captures
```

A fresh fetch after the merge push confirmed `origin/integration/v0.8.0` remains
at included `2241fae6`; its explicit merge reported “Already up to date.”


## Visual joins

The real-terminal harness captures six screens in each of nineteen built-in
palettes at 80×24. The twelve start, Now what, expert-start and expert-result
images in Dracula, Nord and Catppuccin Latte were individually inspected.
Choices, selection, disabled reasons and exits remain legible; all nine result
actions are visible. Long descriptive tails use the existing right-edge ellipsis.
Reviewed file hashes are in `visual-review.json`; `captures/grid.md` links originals.
Theme help/dead-end tests and MCP discovery help/recovery tests pass in both gates.

All traffic is loopback fixture traffic. No real provider calls, key access,
main push, force push or release tag was performed.


## Queued documentation and CI joins

After pushing both gates and visual evidence at `a493e8b0`, merged round-five
UX reports/evidence (`a03c3a86`), imported the separate first-run summary as
`round-5-onramp.md` and linked it without replacing the main report (`a41cf27d`),
merged the release story (`af8f7c5d`), fresh-runner pinned Nextest installation
(`1c931baa`) and round-six report (`ed447974`). The CI merge's sole changelog
conflict retains both the complete v0.8 section and the new CI Fixed entry.
No Rust source changed in this documentation/CI stage. Formatting, shellcheck
and all three setup scripts passed again (`validation/docs-checks.exit`: 0).

The capture matrix reached **114/114** cases in **109.6 seconds**. A final fetch
and explicit integration merge again reported Already up to date, including
resume fix `2241fae6`. `cargo clean` removed **16,298 files / 144.8 GiB** from
the assigned target. No implementation or verification work remains open.
