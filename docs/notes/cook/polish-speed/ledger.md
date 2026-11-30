Status: running

# Ledger: polish-speed
- Started 2026-11-29 (night, CST). No time floor or cap given. Runs inside the Squad 0.9 beta mission.
- Criteria: see rubric.md (4 visual, eyeballed by reviewers; 2 speed, measured).
- Calibration: round-4 UX review (Sol) gave visual polish 7/10 and power-user 7/10 at v0.5.0. No user estimate yet.
- Best so far: v0.5.0 (main 006d4ac merge), baseline.

## Decisions (made without asking)
- Builders: polish = T3 thread r4-E (Sonnet, dev2, branch ux/r4-e-terminal, territory widened 2026-11-29);
  speed = T3 thread r4-H (Codex gpt-6.1-sol, dev3, branch ux/r4-h-speed).
- Reviewers: Codex gpt-6.1-sol (fresh delegate per round) and Kimi; Claude-built visuals are graded by Codex.
  Speed criteria are scored from measured numbers, not opinion.
- No Stop-hook marker: rounds wait on long worker builds, so the mission's own timers drive the loop.
- Speed work may not remove effects; it optimises the render path and measures.

## User feedback inbox
- 2026-11-29: "Let's work specifically on visual polish and speed" then "Yes cook". Open.

## Rounds
- Round 0 (baseline): not yet captured. Waiting on r4-E screenshots and r4-H baseline numbers.

- **Round 0 speed baseline (measured, dev3 under load, release build, r4-H report on `ux/r4-h-speed` ad974a7).** 140x42 / 80x24:
  twelve-stream input p99 16.9 / 54.0 ms (target <16); max frame 38 / 111 ms (target <33); cold frame 36 ms (target <150, met);
  resume 500 messages 108 ms (target <300, met); PgUp/PgDn/End/search p99 about 19 ms each (target <16, just missed).
  Criterion 6 (startup, long session): about 8. Criterion 5 (responsiveness): about 5 at 80x24.
- **r4-H changed almost nothing measurable** (markdown caching; numbers flat within noise). The hot paths are in files it did not own:
  1. `event_loop.rs::frame_deadline` caps redraw at one per 16.67 ms, so a key just after a draw waits a full frame before render.
  2. `fx/palette.rs::finish_buffer` (per-frame recolour of every cell) plus Ratatui's full-buffer diff lead the CPU profile.
  3. `App::refresh_search` clones all card text on each search key.
  4. `composed.rs::prepare` re-prepares every retained message synchronously on a width change.
- **Decision:** speed pass 2 runs after round-4 integration, as one worker owning `event_loop.rs`, `fx/palette.rs`, `composed.rs` and the search path, with the r4-H harness (`scripts/ux-speed.sh`) as the fixed measurement.
- Reference screenshots captured: `refs/` (48 shots, lazygit 0.66.3 and helix 25.07.1, kitty and xterm, light and dark, 80x24 and 140x42).
- Visual baseline: waiting on r4-E screenshots.
