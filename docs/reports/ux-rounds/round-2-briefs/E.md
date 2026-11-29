# R2-E — CLI failures explain themselves (round-2 finding 9, the CLI part, and leftovers)

1. **catalog-down:** launching when the model catalog is unreachable prints `MODEL_RESOLUTION_FAILED catalog: OpenRouter HTTP 503` and a resume line, then exits. Add plain-language guidance: what failed, that it is usually temporary, the exact retry command, that `squad doctor --online` checks connectivity, and whether a cached catalog can be used. If a cached model resolution exists and is fresh enough, PREFER starting with it and showing a notice instead of exiting. Do that only if the code already has such a cache (`squad models` and `doctor` read a `models` cache); do not invent one.
2. **Every CLI error path:** audit all error exits of `squad`, `squad send`, `squad export`, `squad models`, `squad doctor` and `squad mcp`. Each must print (a) what happened in one sentence, (b) a `Fix:` line with a concrete command or setting, and (c) no raw debug formatting (`Some(..)`, `Err(..)`, "os error N"). Add a table-driven test over the error codes that asserts a Fix line exists for each.
3. **`squad doctor`:** add a final summary line that says the single most important next step when anything fails, and "You're ready: run `squad`" when everything passes.
4. **Exit hint:** on leaving the TUI the CLI prints `resume with: squad -r <id>`. Make it one tidy line that also says a bare `squad` starts a new session.
5. **`squad sessions`** (new, small): list sessions as `<short-id>  <last opened>  <N messages>  <first prompt…>`, newest first, so that nobody has to trigger an error to find an ID. Add `--json`. Update `--help`, the README command table and docs/prd/05-foundations-room-api-and-cli.md.

Territory: crates/squad-cli/src/**, crates/squad-cli/tests/**, the README CLI section, and docs/prd/05-foundations-room-api-and-cli.md. Do NOT touch crates/squad-tui/src/**.

# Shared rules (round 2)
- Squad is a Rust workspace. You are in a git worktree on your own branch, based on integration/v0.3.0 (the v0.3.0 release). This box (dev3) may build. Use the worktree's own target dir and run `cargo clean` when you finish. If `df -h /` shows less than 80G free, run `cargo clean` first.
- The UX review behind this task: `git fetch origin && git show origin/ux/round-2-review:docs/reports/ux-rounds/round-2.md`. Read the findings named in your brief there first: they have exact reproduction steps and captures.
- Drive the REAL TUI offline to reproduce and to verify: `scripts/offline-room.sh --scenario <name> --tmux 120x36` (and 80x24). The scenarios are in docs/offline-fixture.md. No live or paid API calls, ever. Never read, print or commit .env.
- STAY IN YOUR FILE TERRITORY. Four other workers are editing the rest of the tree in parallel. If you must touch a file outside it, make the smallest possible change and name it in your final reply.
- Help text must be true. Any key or command you mention in help or hints must come from the binding table (crates/squad-tui/src/help/bindings.rs) or the parser inventories, not be hand-typed. The tests `help_coverage` and `dead_end` must keep passing; extend them for what you add.
- Every behaviour change gets a test that fails when the change is reverted. State the mutation evidence.
- CHANGELOG.md: add your bullets under `## [Unreleased]` (create `### Added` / `### Changed` / `### Fixed` there if missing), and append at the END of the subsection.
- Commit after each numbered item, with conventional commits and emojis. NO AI attribution anywhere. Never push to main, never force-push, and create no tags. Push your branch.
- Gate before the final push: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` exits 0. Re-run it if a cold run times out.
- Final reply: the head SHA, one line per item, the files touched outside your territory, the test names, the mutation evidence, the gate totals, and one before/after tmux capture for your most important fix.
