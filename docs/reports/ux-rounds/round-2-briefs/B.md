# R2-B — Help that follows what you are looking at (round-2 findings 6, 7, 8, 10, and the help-accuracy audit)

1. **Finding 6: help context.** F1 picks its topic from global flags. With the `/set` table or the message action menu visible it shows "Scores and details" (a sticky F7 flag wins), or "Room composer". During a running or finished mode with composer focus it shows "Room composer". F1 during an armed Esc-stop cancels the arm and explains nothing.
   - Fix: resolve the topic from the TOP-MOST VISIBLE surface first (overlay, modal, menu, table, panel), then the active mode and phase, then focus.
   - Composer help during a contest shows a "Now running: <mode> · <phase>" block with that mode's keys, and a link to the mode topic.
   - The armed-stop state has its own topic, and F1 does not disarm it silently.
2. **Finding 7: human steps.** The "Human review" topic is generic. Project the ACTUAL pending prompt into help: the mode and step, the question, the choices, a valid `/answer …` example built from the real pending step (for example `/answer O1 <what you saw>`, `/answer 3: your own reading`), what `/continue` does right now, and how to stop.
3. **Finding 8: multiline.** Mode examples with `--` and several lines never say how to type a newline.
   - Add "Ctrl+J newline · Enter send" to composer help and beside every multiline example.
   - Add ALL working editor keys to the binding table and to help: Ctrl+J, Alt+Enter, Shift+Enter (Kitty), Alt+Up/Alt+Down history, Ctrl+A, Ctrl+U, the Shift+arrow selection keys, Shift+Tab in suggestions, Down and Shift+Enter in search, and the mouse wheel.
   - Add an action in the mode reference: Enter on an example INSERTS it into the composer as a draft, without sending it.
4. **Finding 10: search inside help.** The filter matches topic titles only. Index every topic's full body, keys and commands. Show the match count and position. Typing `Ctrl+J`, `newline`, `retry` or `/export` must find the right topic. Accept paste into the filter (coordinate with nobody: the filter widget is yours).
5. **Progressive disclosure:** stop appending the long "Global keys" block to every topic at 80x24. Show the local keys first, and put the global keys behind one key or at the end of the index, as lazygit separates Local and Global.
6. Explain the F12 debug counters and the budget meter (spent, pending, reserve, "unknown") in their topics.

Territory: crates/squad-tui/src/widgets/help.rs, help/content/** except errors.rs, help/bindings.rs, the `help_context` function and the help-open paths in app.rs (keep the app.rs diff to those), widgets/debug.rs, and tests under crates/squad-tui/tests/. Do NOT touch session.rs, input_events.rs, the paste dispatch in app.rs, composed.rs, ui.rs layout, or the per-mode widgets.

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
