# Squad v0.8.0 recordings

Recorded 2026-12-02 from the release build at the current integration merge (see round-2/build.json). All clips use a loopback **offline fixture**: synthetic answers, ballots, prices and failures; no real model key or paid calls. Every clip carries “offline fixture · Squad v0.8.0” in a permanent caption strip. Real-time playback without acceleration. No silent acceleration or removed waits. The loopback proxy adds the per-tape delay to make progress visible (650 ms by default, 1.7 s for guided-start and 180 ms for chain); it never changes answers, ballots or prices. Claude, Gemini and OpenAI are roster aliases for synthetic fixture models, not those providers. The free fixture catalog drives the actual free UI. Source terminal: 1320 × 840 (about 82 columns × 26 rows), DejaVu Sans Mono 26 px; final frame 1320 × 892 including the caption. GIFs sample at 10 fps (optimisation merges unchanged frames), 128 colours and `gifsicle -O3 --lossy=60`.


All eight clips below are round-two recordings; round-one evidence is preserved separately.

- **guided-start:** Squad v0.8.0, offline fixture, 2026-12-02. Build a plan → Tournament → crash-safe job queue question → numbered participants. Ends with the free roster running the contest and substantive queue entries visible. No cuts.

- **hero:** Squad v0.8.0, offline fixture, 2026-12-02. From Build a plan, a one-line peer tournament compares three crash-safe queue designs. Blind votes give 9/8/6, eliminate the snapshot design, and choose LedgerQueue. Read the six-line champion plan, then return to Now what? with Blow it up highlighted for four seconds. No cuts.

- **expert:** Squad v0.8.0, offline fixture, 2026-12-02. Ctrl+G changes guided menus into compact expert controls; a one-line queue tournament reaches a champion, then Ctrl+G restores guidance. Each toggle has a one-second badge. The expert action strip still wraps at this width. No cuts.

- **failure:** Squad v0.8.0, offline fixture, 2026-12-02. A pre-pasted synthetic key is rejected with a named cause and Check key / Quit controls. A single masked replacement entry repairs it; choose the free scan and reach answered free models with paid rows unchecked. Enter badges mark the transitions. No cuts or real credentials.

- **themes:** Squad v0.8.0, offline fixture, 2026-12-02. A completed queue contest frames `/theme`: preview five dark palettes, visit light palettes, then keep GitHub Dark and return to the champion plan. Keystroke badges identify the picker and confirmation. The picker covers the conversation while open on this build; content is visible before and after. No cuts.

- **first-run:** Squad v0.8.0, offline fixture, 2026-12-02. No key → three-step wizard → free scan → answered free models, unchecked paid rows and a free judge → Enter Save and open → ready room. No picker backtracking. This build shows catalog order rather than a separate proven-model ranking. Enter badges mark key transitions. No cuts.

- **mcp:** Squad v0.8.0, offline fixture, 2026-12-02. A shell client starts with its command ready, calls `squad_negative_nancy` over MCP stdio with `rounds: 2`, streams actual round/member progress, and prints both returned finding titles and evidence plus the revised plan. It copies the actual saved report to `job-queue-review.md` and visibly reads a wrapped excerpt. No UUID filename as the payoff, no cuts.

- **chain:** Squad v0.8.0, offline fixture, 2026-12-02. From the champion, Blow it up finds three concrete risks; Patch fixes stale-worker commits and poison-job retries while accepting the untested failover risk. Negative Nancy adds two reasons; Write the PRD saves `design-a-job-queue-t-1-prd.md`. The reader ends on the real Overview and Definition of done. The raw finding ledger remains visible while scrolling. No cuts or acceleration.
