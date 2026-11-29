# R3-P — A command palette: find any action by typing (the round-3 comparison with lazygit and helix, and "what a 9 would require")

The reviewers keep naming one missing convention. lazygit's `?` menu filters and EXECUTES actions, and helix's `:` and Space menus show the commands with descriptions before running them. Squad has help (to read) and typeahead (for `@`, `$` and `/` tokens), but no single place to find and run an action.

Build a command palette:
1. Open it with **Ctrl+P** from anywhere (check that it is free in the binding table and in input_events.rs; if it is taken, choose the nearest free conventional key and say so). It is a centred overlay with a filter field and a list.
2. **Entries**, generated from the real inventories and never hand-typed:
   - every action in the binding table that is valid in the CURRENT context, with its key shown on the right;
   - every slash command (from the parser's SLASH_COMMANDS), with its usage hint;
   - every contest mode (from Verb::NAMES and the mode help), as "Start $debate …";
   - every setting (from VARIABLE_INVENTORY), as "Set ROUNDS (now 3, 1–20)";
   - "Resume session …" entries from recent sessions are OUT of scope: sessions are a CLI concern.
3. **Behaviour:**
   - Type to fuzzy-filter (subsequence match, ranked: prefix first, then word starts, then subsequence).
   - Up/Down move, and PgUp/PgDn page.
   - A one-line description of the selected entry shows at the bottom.
   - **Enter runs** an action that needs no arguments (toggle the models panel, open search, dismiss the outcome, open a help topic).
   - **Enter inserts** a draft into the composer for anything that needs input (`/set ROUNDS `, `@all $debate `, `/export `), with focus in the composer and the cursor at the end, and the existing draft stashed to history as "insert example" already does.
   - Label each row's effect ("runs" or "inserts").
   - Esc closes it. Paste goes to the filter.
   - Actions that are unavailable in the current state are shown dimmed with the reason, and Enter on them explains without doing anything.
4. The palette owns the keyboard while it is open (no keystroke reaches the composer), it works at 80x24, and it never runs anything that costs money: starting a contest only INSERTS the draft.
5. Add it to the binding table, the key strip (`Ctrl+P commands` when there is room), the empty-room card and a help topic.
6. Tests: the entry inventory covers every slash command, mode and setting (generated, so that a new command appears automatically); ranking; run versus insert; unavailable entries; keyboard ownership; rendering at 80x24; and Ctrl+P from every focus state.

Territory: new files crates/squad-tui/src/widgets/palette.rs and crates/squad-tui/src/palette.rs (the model and ranking), a minimal hook in app.rs (open, close, key routing while open, and running an action through the existing action functions; keep the diff small and in one place), help/bindings.rs (add rows), one new help topic file under help/content/, a small rendering hook in ui.rs, and tests. Do NOT change existing key handling, widgets/help.rs, session.rs, composed.rs, layout.rs or widgets/input.rs.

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
