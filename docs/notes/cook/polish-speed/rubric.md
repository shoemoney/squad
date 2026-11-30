# Rubric: Squad TUI visual polish and speed

Subject: the Squad terminal UI (Ratatui) on the round-4 branches heading to v0.6.0, judged on real
kitty and xterm screenshots and on release-build measurements. Reference bar: lazygit, helix, k9s.

## Criteria (score each 0-10)
1. **One visual system.** 10: every screen uses the same few roles (text, quiet, accent, focus, success,
   warning, error, border, selected) the same way; no one-off colours or styles. 5: most screens agree but
   several panels have their own colours, border styles or bold habits.
2. **Focus and hierarchy.** 10: in any screenshot a stranger names the focused pane or field in under two
   seconds, in dark, light and mono; one clear title per panel; secondary text is quiet. 5: focus is findable
   but relies on colour alone or competes with other bold or accented text.
3. **Spacing, alignment and density.** 10: consistent padding and borders, aligned columns, right-aligned
   numbers, nothing touching a border or cut mid-word at 80x24, and the wide layout (140x42) uses its space.
   5: readable but uneven: ragged columns, cramped or wasted areas, clipped labels.
4. **States and themes.** 10: empty, loading, failure, too-small and confirm states look designed; light,
   16-colour and mono are as legible as dark. 5: the happy dark path is good and the rest is merely usable.
5. **Responsiveness (measured).** 10: release build, 12 streaming members, 80x24 and 140x42: input-to-frame
   p99 under 16 ms, no frame over 33 ms, typing never lags a stream. 5: p99 around 50 ms or visible stalls
   when a long reply renders.
6. **Startup and long sessions (measured).** 10: cold start to first frame under 150 ms; resuming a
   500-message session under 300 ms; paging and search in that session under 16 ms p99; RSS flat over a
   30-minute run. 5: start or resume near 1 s, or paging that visibly hitches.

## Hard limits (a fix may not break these)
- No change to key handling, command names or wording owned by other workers.
- Full gate stays green; no assertion weakened; snapshots regenerated only with each difference explained.
- No feature or effect removed to gain speed without the owner's say; SQUAD_FX behaviour unchanged.
- No AI attribution anywhere.

## Evidence list (every round)
- Screenshots, kitty and xterm on DISPLAY=:1, dark and light, 80x24 and 140x42, plus mono at 80x24:
  first run, idle room, streaming room (6 members), debate mid-round, finished contest with outcome bar,
  models panel, debug panel, preflight confirm, failure card, too-small.
  Path: `docs/reports/ux-rounds/round-4-terminal/polish/` on `ux/r4-e-terminal`.
- Reference screenshots of lazygit and helix at the same sizes, same terminal.
- Speed numbers from a release build with the command that produced each:
  `docs/reports/ux-rounds/round-4-speed/` on `ux/r4-h-speed`.
