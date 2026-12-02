# Compact-recipe product blockers

1. **Hard minimum blocks the recipe.** `MIN_WIDTH = 80` rejects 63 × 25 and 66 × 27. This blocks hero, guided-start, chain, themes, expert and first-run's required first question. [Actual 63-cell frame](checks/preflight-63.png), [66-cell frame](checks/preflight-66.png), [preflight measurements](checks/narrow-preflight.json), [application layout source](../../../../crates/squad-tui/src/layout.rs).
2. **Picker descriptions are ellipsized at 63 columns.** The frame has safe outer margins and complete footer glyphs, but descriptions such as “general chat…” are incomplete. It cannot pass the whole-line requirement. [Full picker frame](failure/frames/repair.png), [420 px render](failure/repair-420.png).
3. **Current MCP progress counts stages as rounds.** The request is `rounds: 2`; the unchanged engine emits five attack/revision stages labelled Round. The labelled wait cut removes sparse waiting, not this disclosure; all notifications are retained. [Actual transcript](mcp/mcp-progress.jsonl). Polish-f's progress wording is not assessed in this pinned build.

No new claim is made about the pending filename-only header, single Overview, Free scan wording, theme re-wrap, status-heading and hint-row changes. The six blocked compact stories must be exercised on a compatible candidate before those layouts or their durations can be accepted. In particular, chain's 10 fps GIF size is not measured; its prepared encoder attempts 10 fps before falling back only if necessary.

