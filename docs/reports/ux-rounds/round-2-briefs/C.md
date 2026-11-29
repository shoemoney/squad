# R2-C — The composer and text fields behave like a real editor (round-2 findings 2, 4)

1. **Finding 2: history.** Terminal cards say "press Up to recall", but only Alt+Up recalls. Make plain Up on an EMPTY draft, or with the cursor on the first line of a draft, recall the previous sent input. Make Down on the last line go forward. This is the shell and chat convention; Alt+Up/Alt+Down keep working. In a multi-line draft, Up and Down still move between lines first. History must survive `squad -r` (round 1 found it empty after resume): rebuild it from the session's own sent messages on restore.
2. **Finding 4: paste.** A bracketed paste with search open goes into the composer instead of the search box, and the help filter ignores paste.
   - Route paste to the top-most focused text field, in this order: the export or save path editor, the help filter, the search query, then the composer.
   - The composer draft must be untouched when another field has focus.
   - Paste is literal: newlines in a single-line field become spaces.
3. **Search polish:** the no-match line shows the query ("No matches for "dns" · edit or Esc"). Down and Shift+Enter work in search, and the hint lists them from the binding table.
4. **Readline basics**, if missing: Ctrl+W deletes the previous word, Ctrl+K kills to the end of the line, and Ctrl+A/Ctrl+E go to the start and end of the line. NOTE: Ctrl+A currently selects the whole draft. Keep whichever behaviour the code has and do NOT change it; add only the missing keys that have no existing binding. Register every key you add in the binding table so that help lists it.

Territory: crates/squad-tui/src/input_events.rs, widgets/input.rs, search.rs, the Event::Paste dispatch and the history calls in app.rs (keep the app.rs diff to those), the history restore in session.rs (a small, isolated function), and tests under crates/squad-tui/tests/. You may ADD rows to help/bindings.rs, but do not restructure it: another worker owns that file. Do NOT touch help/content, widgets/help.rs (except the paste entry point the help worker exposes; if it is not there yet, add a minimal `paste(&str)` method on the help filter and say so), composed.rs, or the per-mode widgets.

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
