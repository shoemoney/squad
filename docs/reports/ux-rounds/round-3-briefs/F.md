# R3-F — Saved files you would actually share (round-3 finding 8)

1. **Finding 8:** `/save` now picks the right subject, but the file is not answer-first. A saved Survey is about 265 lines of transcript, state changes, duplicated answers and UUIDs before the claim map. A partial Forecast dumps its accepted frame as raw JSON. A Debate is saved as `debate-1.md · debate: debate` instead of being named from its topic.
   - Define the saved artifact layout for ALL 18 modes:
     - a title (the mode and the user's topic);
     - a one-paragraph result (the winner, plan, ranking, probability or findings);
     - the full deliverable;
     - a "How this was produced" section (the members, the judge, the rounds, the cost, the date, the session ID);
     - an appendix with evidence and provenance, where IDs live.
   - No raw JSON anywhere in the main body. Render structured data as tables or lists.
   - A partial result (stopped, failed or cancelled) is labelled "PARTIAL — stopped before completion" at the top, with what exists rendered in human terms.
   - Name the file from the contest's own topic for every mode (Debate included), using the existing slug-plus-number rule.
   - The acknowledgement says what was saved: `Saved Survey result (38 lines) → /abs/path`.
2. Keep `/export <scope>` as the complete transcript and evidence export. `/save` is the shareable result. Make sure the first line of `/export` output and of `/save` output says which one it is, and how to get the other.
3. README and CHANGELOG: correct the description of `/save` if it changed. README says "headline result, not the evidence"; keep that promise true for all 18 modes.
4. Tests: one golden test per mode (18), rendering a `/save` artifact from the real exporter on fixture state. Each asserts that the title comes first, the result paragraph is present, there is no `{"` or UUID before the appendix heading, and the file is shorter than the `/export` of the same contest. Plus partial variants for 3 modes.

Territory: crates/squad-tui/src/save.rs, crates/squad-core/src/export/** (add a "result" rendering beside the existing full export; do not change what `/export` contains, apart from its first line), tests, the README `/save` and `/export` rows, and CHANGELOG. Do NOT touch session.rs, app.rs (except the acknowledgement string: name it), composed.rs, the per-mode TUI widgets or help/**.

# Shared rules (round 3)
- Squad is a Rust workspace. You are in a git worktree on your own branch, based on main at v0.4.0. This box may build. Use the worktree's own target dir and run `cargo clean` when you finish. If `df -h /` shows less than 80G free, run `cargo clean` first. On dev2, set `CARGO_BUILD_JOBS=8`.
- The UX review behind this task: `git fetch origin && git show origin/ux/round-3-review:docs/reports/ux-rounds/round-3.md`. Read the findings named in your brief there first, and also the sections "Keyboard audit", "Consistency audit" and "What a 9 would require". Earlier rounds are in docs/reports/ux-rounds/ on main.
- Drive the REAL TUI offline to reproduce and to verify: `scripts/offline-room.sh --scenario <name> --tmux 120x36` (and 80x24). The scenarios are in docs/offline-fixture.md. On the desktop (DISPLAY=:1) you also have xterm and kitty, plus lazygit and hx in ~/.local/bin for comparison. No live or paid API calls, ever. Never read, print or commit .env.
- STAY IN YOUR FILE TERRITORY. Six other workers are editing the rest of the tree in parallel. If you must touch a file outside it, make the smallest possible change and name it in your final reply.
- Help text must be true. Every key or command shown in help, hints, bars or menus must come from the binding table (crates/squad-tui/src/help/bindings.rs) or the parser inventories, and it must really work in that context. Add rows for the keys you add. `cargo test -p squad-tui -- help_coverage dead_end` must keep passing; extend those tests for what you add.
- Every behaviour change gets a test that fails when the change is reverted. State the mutation evidence.
- CHANGELOG.md: add your bullets under `## [Unreleased]` (create `### Added` / `### Changed` / `### Fixed` there if missing), and append at the END of the subsection.
- Commit after each numbered item, with conventional commits and emojis. NO AI attribution anywhere (no Co-Authored-By, no "Generated with"). Never push to main, never force-push, and create no tags. Push your branch.
- Gate before the final push: `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` exits 0. It takes about 10 minutes: run it in the background with a long timeout if your tool calls are capped.
- Final reply: the head SHA, one line per item, the files touched outside your territory, the test names, the mutation evidence, the gate totals, and one before/after tmux capture for your most important fix.
