# R2-A — Failed work is real, selectable and recoverable (round-2 findings 1, 3, 9)

1. **Finding 1: a failed reply has no card.** When a provider fails before the first token (scenarios auth-401, rate-429, server-500, one-member-offline), there is no reply card for that member, so the advised "select the failed reply and press t" has no target. Even partial-stream failures, whose cards ARE visible, cannot be focused and retried.
   - Fix: materialise a failed-work card for every member whose work failed. It shows the member, the cause in plain words, and its actions.
   - It must be focusable with F6 and the arrows, and `t` must retry it.
   - The footer names the member ("@member0 failed: …").
   - After a retry succeeds, the card and its notice update.
2. **Finding 9: typed recovery.** Recovery text must depend on the error's typed code, not be one generic sentence:
   - 401/403: the key is wrong or revoked. Run `squad doctor`, and say where the key lives.
   - 429: rate limited. Wait, then press `t` to retry; show the retry-after time if the provider gave one.
   - 5xx or network: a temporary provider problem. Retry with `t`, or ask another member.
   - Cap reached: how to raise the daily max, and that it resets tomorrow.
   - Malformed contest output: the contest failed, so rerun it (this is not a reply retry).
   - Accounting timeout: the cost is unknown and a reserve is held. Say what "pending" and "unknown" mean, and that it settles later.
   - Scope a recovery hint to the failed thing it belongs to. It must disappear when the user moves on, meaning a later successful request of the same kind or a dismissal. Round 2 found "Next: Inspect failed work…" still showing under a later successful reply.
3. **Finding 3: /save after a stopped contest saves an unrelated older reply.** Fix: `/save` on a stopped, failed or cancelled contest saves THAT contest's partial result when one exists (label the file and its content as partial). When none exists, it says so and offers `/export <scope>`. It must never silently fall back to a different subject. The acknowledgement always names what was saved (mode and prompt).
4. **Carry-over:** a survey judge case that failed with no ruling is removed when the contest ends, which hides "Judging failed". Keep it visible as a failed card.

Territory: crates/squad-tui/src/session.rs, transcript.rs, save.rs, help/mod.rs (next_action and classification only), help/content/errors.rs, widgets/case.rs, and tests under crates/squad-tui/tests/. Do NOT touch app.rs beyond a minimal hook for focusing or retrying the new card (name it), ui.rs, composed.rs, the per-mode widgets, contest_status.rs, input_events.rs, or the rest of help/.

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
