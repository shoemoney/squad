# v0.8.0 feature integration

Integration branch: `integration/v0.8.0-features`, starting from `d30852e0`.
All builds run on dev3 with `CARGO_TARGET_DIR=/data/cache/targets/v080-features`
and four Cargo build jobs. Workspace builds run serially. Provider tests and
terminal captures use loopback fixtures, never real provider calls.

## Merge commits and conflicts

1. `56581657` merges macOS gate `fc56dce6`.
   - `CHANGELOG.md`: retain both guided plan-chain entries and all three macOS
     entries under v0.8.0.
   - `crates/squad-cli/tests/pty.rs`: retain the integration branch's exit-zero
     cancellation semantics and explicit cancellation messages, while using the
     macOS branch's `wizard_config_path` for every affected path assertion.
2. `23a16059` merges editor themes `c1e4e3f1`, without conflicts.
3. `cb554d16` merges MCP modes `386ed188`.
   - `CHANGELOG.md`: retain every theme and MCP entry under v0.8.0.
   - `crates/squad-cli/src/main.rs`: keep both credential-free theme dispatch
     and `--mcp-http` normalization, each with its complete conditional block.
   - `crates/squad-tui/src/help/content/room.rs`: use the MCP branch's more
     specific wording naming the displayed `w` PRD choice and private chain
     manifest; preserve all adjacent theme and guided-mode help.

The MCP merge also automatically combined a stale canonical PTY expectation
with the theme branch’s newer resume behavior. The full gate caught it: the
audit waited for a historical result menu even though newer ordinary recovered
work was correctly visible. The audit now requires the recovered answer and
asserts that the stale menu is absent; no deadline or provider assertion changed.

README merged automatically and retains both theme and MCP documentation.
No edits or pushes target main, tags, or `integration/v0.8.0`.

## Join verification

- MCP discovery checks every new direct tool's pricing, cancellation and report
  chaining help. Every direct tool is refused an escaping path with three
  labelled recovery choices, one selected, an exit, and zero provider requests.
  Existing protocol tests exercise all five real engines and HTTP/stdio paths.
- `help_coverage` opens `/theme` without pending work and verifies preview,
  persistence and restore instructions. F1 restores the previous palette and
  opens command help. `dead_end` checks visible keep/restore/exit and real Esc
  recovery. `palette_safety` checks all nine grouped/compact options and their
  contrast in every built-in theme at truecolor, 256 and 16 colors.
- The theme picker now displays F1 help and Ctrl+C exit. The evidence harness
  respects `CARGO_TARGET_DIR` and captures expert result forms in addition to
  startup, Markdown, Now what and the picker.

## Validation

The first full gate caught the two test-join problems documented above and
below. The refused-connection test dropped its listener before probing, allowing
a parallel synthetic provider to reuse the port and answer. It now holds a bound,
non-listening `TcpSocket` throughout the probe; the assertion still requires
`RequestNotSent` and zero remaining hold. No test timeout or business assertion
was relaxed.

The final real-terminal matrix reached **114/114 cases**, covering six screens
in all nineteen palettes (sixteen new and three legacy) in **109.4 seconds**.
Every final PNG was visually inspected at its original panel resolution.
[Capture grid](captures/grid.md) links each full-size PNG and terminal text;
[review hashes](visual-review.json) record all inspected files.
`80x24-<theme>-theme-start.png`, `theme-now-what.png`, `theme-expert-start.png`
and `theme-expert.png` are the four menu forms for each palette.
[Binary provenance](binary.json) identifies the actual captured binaries.
Capture cleanup confirmed the private tmux server, xterm and fixture were gone.

The final full gate exited **0**: formatting passed, all-target workspace Clippy
passed with warnings denied, and Cargo reported **2,758 passed, 0 failed,
15 ignored** across 380 summaries (including child-process summaries).
The precise serial Nextest inventory is reported separately below.
The two shell fixture scripts (`test-setup.sh` and
`test-update-homebrew-tap.sh`) and all four evidence-harness unit tests passed.

Commands (four build workers, the assigned target directory throughout):

```sh
env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
RUST_TEST_THREADS=1 NEXTEST_TEST_THREADS=1 CARGO_BUILD_JOBS=4 OPENROUTER_API_KEY="" SQUAD_TEST_TIMEOUT_MULTIPLIER=10 cargo nextest run --workspace --no-fail-fast
bash scripts/test-setup.sh
bash scripts/test-setup-doctor.sh
bash scripts/test-update-homebrew-tap.sh
```

The requested serial CI-profile command exited **0**: **2,756 tests run,
2,756 passed, 0 failed, 15 skipped** in **1,160.487 seconds**, across 371 binaries.
Installed Nextest was already available at version 0.9.152. All Rust source
changes were committed by `72abf772`; later commits contain the expanded
capture harness, evidence and documentation.

The final full gate runs under a bounded user service after a foreground rerun
was terminated with exit 143. That interrupted rerun is not counted as passing.
A first service startup lacked Cargo in its manager PATH and exited 127;
the actual passing service explicitly adds `/home/shoemoney/.cargo/bin` and
records separate stage exit files. No passing result is inferred from a quiet log.

`scripts/test-setup-doctor.sh` passed against its actual release-built doctor,
including missing-key and obstructed-data-directory cases. Its exit is **0**.
All three required shell scripts passed, with isolated fixture configuration.
The service completed all stages and exited **0**; see [validation](validation.json).

No feature implementation or validation issue remains open. The integrator can
merge `origin/integration/v0.8.0-features` into its own branch in one step.
The passing branch was pushed at `4b62fc70e62c6ccd36c576ca991277c822c0ae18`,
and `git ls-remote` matched the local head. The following documentation-only
commit adds cleanup evidence. `cargo clean` for the assigned target removed
**14,751 files / 135.5 GiB**; the target directory is absent. Compiler caches
outside that target were retained. No main branch, release tag or other
integration branch was changed. The worktree is clean after the final evidence
commit and push. Remaining issues: **none**.
