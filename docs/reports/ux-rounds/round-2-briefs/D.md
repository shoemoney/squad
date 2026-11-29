# R2-D — You always see that it finished, and what to do next (round-2 findings 5, 11, the per-mode table, and carry-overs)

1. **Finding 5: completion scrolls away.** For 14 of the 18 modes, the "Complete / Save the result" heading and next action sit ABOVE a long report, so the live bottom of the screen shows report tail or diagnostics instead.
   - Fix: pin a compact outcome bar for the latest contest outside the scrolling body, directly above the notice area. It is one or two rows: `<MODE> complete · <one-line result> · /save · /export <scope> · F7 details`, or the Stopped/Failed/Cancelled equivalent with its real next action.
   - It stays until the next request starts or it is dismissed. It must work at 80x24 without stealing more than 2 rows.
   - ALSO end every report body with the same terminal action row.
2. **Per-mode clean-up, all 18 modes.** Check the round-2 per-mode table. For each mode marked partial:
   - the final screen must lead with the answer (winner, plan, ranking, probability, findings), not with UUIDs or provenance;
   - move the internal IDs, case and claim IDs, Borda/steal appendices, split-pair diagnostics and dropped-check lists behind the existing details expansion (F7), or into a collapsed "Details" section;
   - Census: remove "Stop census first to release its active-contest claim" once the contest is terminal;
   - Readback: when it completes with OPEN entries, say "Complete with N open items" and list them.
3. **Finding 11:** a Debate follow-up or accepted-case title can come from an earlier unrelated chat prompt. Derive it from the owning contest's setup. Test chat → debate → follow-up, and the same after resume.
4. **Carry-over, budget header:** after a contest completes in the happy fixture, the header still shows `pending $1.36`. Find out whether a reservation really is not released (a core bug: fix it in core with a test) or whether it is display lag (fix the display). Report which it was.
5. **Carry-over, performance:** on every rebuild the composed view loops over every terminal contest and every event, renders an export and converts state to JSON. Cache per contest by `state_version`. Add a test or a counter proving that a second rebuild with unchanged state does no export render.

Territory: crates/squad-tui/src/composed.rs, ui.rs, layout.rs, widgets/contest_status.rs, all the per-mode widgets under widgets/, crates/squad-core/src/export/** (presentation text only), crates/squad-core and crates/squad-store ONLY for item 4 if it is a real reservation bug, snapshots, and tests. Do NOT touch app.rs (except a minimal dismiss hook for the outcome bar: name it), session.rs (except reading state for the bar: name it), help/**, input_events.rs or save.rs.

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
