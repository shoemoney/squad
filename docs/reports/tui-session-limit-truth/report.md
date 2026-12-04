# Saved-session limit wording

Source tested at `13c0942d3`. The independent truth table was written against an earlier head. Its scope statement is correct: the saved session owns its own ledger, and the admission allowance is renewed by the local calendar date.

| Finding | Outcome on this branch |
| --- | --- |
| Parser refusal falsely claims the limit was reached | Already fixed by `4a91e8769` and `6387be306`. The parser states that the limit cannot cover the step, includes the canonical scope sentence, and preserves bounded submicro formatting. |
| Available funds omit holds | Already fixed by `b6fff1a3f`. Core reads settled spend and active holds. The CLI reads `reservedUsd` and uses the same hold-aware Store formatter. The regression covers $0.18 spent, $2.00 held and $0.32 available from $2.50. |
| Help, recovery, and deletion scope | Now clarified. Cap help and terminal recovery describe the saved-session and local-day scope. Follow-up review shows it during calculation and once a quote is ready. The delete confirmation and completion notice name the retained session ledger. |
| Raw code appears next to a refusal | The budget UI already hides it. The new refusal assertion keeps the code in serialized output and checks its absence on both rendered screens. |

The cap-help, calculating-quote, and deletion checks reproduced their respective gaps before the fix. The three focused TUI targets passed 40 cases after it. The old-day Today header and the prompt-pack default remain with their assigned owners.

All 123 planned commands completed. Formatting and strict CLI/TUI Clippy passed. The two parser checks and three hold-accounting checks passed.

| Suite | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| Full CLI | 817 | 2 | 2 |
| Onramp (included in CLI) | 54 | 0 | 0 |
| Tool server and shutdown (included in CLI) | 43 | 0 | 0 |
| Full TUI | 1,735 | 2 | 14 |
| Focused parser and Core checks | 5 | 0 | 0 |

The four failures reproduced the prior dev2 pattern: the two installer fixtures `shipped_example_is_exactly_foundations_and_setup_preserves_private_credentials` and `latest_installer_and_readme_explain_published_version_independently_of_candidate`, and the two TUI workflow timeouts `offline_each_menu_option_chains_saves_and_uses_fresh_provider_context` and `realistic_large_tournament_keeps_every_option_and_loads_only_selected_artifacts`. Both protected Enter-only PTY cases passed. No deadlines or fixtures were adjusted.

All 160 TUI source-lock hashes match. The TUI inventory was checked with its regenerated line citations present locally. The citation-only update to `docs/e2e/features-tui.md` belongs to the integrator and is excluded from the branch. The exact generated delta is retained at `/tmp/paid-r19-features-citations.patch`. The root feature inventory independently passed.

unverified
