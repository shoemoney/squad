# 🎬 Final v1.0.0 capture queue

**Status:** Tapes prepared for release day. All existing footage remains candidate evidence.

| Take | What to capture | Screenshot marks |
|:--|:--|:--|
| [chain-close](chain-close.tape) | Guided chain, approval and saved PRD (phone crop) | `start.png` · `plan.png` · `attack.png` · `patch.png` · `nancy.png` · `saved.png` · `reader.png` |
| [chain](chain.tape) | Guided chain, approval and saved PRD | `start.png` · `plan.png` · `attack.png` · `patch.png` · `nancy.png` · `saved.png` · `reader.png` |
| [command-line](command-line.tape) | Version, doctor and modes | Sample stills from the fresh clip |
| [help](help.tape) | Context help and key reference | Sample stills from the fresh clip |
| [hero-close](hero-close.tape) | Blind tournament, elimination and champion (phone crop) | `question.png` · `entry-a.png` · `entry-b.png` · `vote-wait-start.png` · `vote-wait-end.png` · `elimination.png` · `final-wait-start.png` · `final-wait-end.png` · `champion.png` · `champion-next-step.png` |
| [hero](hero.tape) | Blind tournament, elimination and champion | `question.png` · `entry-a.png` · `entry-b.png` · `vote-wait-start.png` · `vote-wait-end.png` · `elimination.png` · `final-wait-start.png` · `final-wait-end.png` · `champion.png` · `champion-next-step.png` |
| [member-failover-close](member-failover-close.tape) | Replacement progress and saved provenance (phone crop) | `cost.png` · `progress-01.png` · `progress-02.png` · `progress-03.png` · `progress-04.png` · `progress-05.png` · `progress-06.png` · `progress-07.png` · `progress-08.png` · `progress-09.png` · `progress-10.png` · `progress-11.png` · `progress-12.png` · `tail.png` · `saved-result.png` |
| [member-failover](member-failover.tape) | Replacement progress and saved provenance | `cost.png` · `progress-01.png` · `progress-02.png` · `progress-03.png` · `progress-04.png` · `progress-05.png` · `progress-06.png` · `progress-07.png` · `progress-08.png` · `progress-09.png` · `progress-10.png` · `progress-11.png` · `progress-12.png` · `tail.png` · `saved-result.png` |
| [price-prompt-close](price-prompt-close.tape) | Whole path, affordable stage and capped quote (phone crop) | `inside-limit.png` · `capped-quote.png` |
| [price-prompt](price-prompt.tape) | Whole path, affordable stage and capped quote | `inside-limit.png` · `capped-quote.png` |
| [result-reader](result-reader.tape) | Saved document and navigation | `title.png` · `content.png` |
| [sessions](sessions.tape) | Session picker and resume | Sample stills from the fresh clip |
| [setup-close](setup-close.tape) | Fresh setup, masked input, scan and save (phone crop) | `key-screen.png` · `masked.png` · `free-scan.png` · `picker.png` |
| [setup](setup.tape) | Fresh setup, masked input, scan and save | `key-screen.png` · `masked.png` · `free-scan.png` · `picker.png` |
| [start-menu](start-menu.tape) | Start menu and guided choices | `start.png` · `modes.png` |
| [themes](themes.tape) | Theme previews and selection | Sample stills from the fresh clip |
| [tool-server](tool-server.tape) | Tool inventory and roster | Sample stills from the fresh clip |

Each take supplies its MP4 and GIF plus six review stills and a contact sheet. The tapes name 80 additional screenshot marks. Rebuild all five phone crops from the fresh footage and re-anchor their camera intervals. Replace the derived phone checks and stills together. The static banner and historical beta and earlier media remain in place.

## 🧰 Release-day staging

1. Verify the final artifact with `squad --version` and the release sidecar. Obtain the matching loopback fixture separately. Use clean scratch state and synthetic responses, prices and credentials throughout.
2. In a disposable checkout, copy these tapes to `docs/media/v1.0.0/tapes/`. Move the candidate `build.json` aside in that checkout so the capture helper can pin the fresh binary. Put the verified binary at `$REC_TARGET/release/squad` and set `REC_FIXTURE` to the absolute fixture executable path.
3. Recheck waits and printed keys on the final build before each take. For each wide recipe run `python3 docs/media/v1.0.0/capture.py NAME` from the repository root. Confirm hero edit intervals before applying the cuts. For phone variants review the fresh source and update `close-plan.json` before publishing the crop.
4. Run `python3 docs/media/v1.0.0/finish.py NAME` for each asset, then check the screenshots and narrow layouts. Update captions from the observed release output and retain the new build identity. Keep the real-provider cost receipt separate from the synthetic demo.

See the [release re-record notes](../../reports/v1.0.0-docs-drift.md#-release-re-record-queue--do-this-last) for behavior-specific checks.

## 🔎 Final-build checks before capture

- 🏆 The hero now submits bare `$tournament` to exercise participants judging by default. The existing fixture configures three entrants. Separately verify first-four selection with at least five available members and capture the roster preview. Inspect a run that needs the honorary judge and check its evidence in the session `log.md`.
- 💸 The price tapes use `SQUAD_CONFIRM_USD`. Their fixture override drives the demonstration. Separately verify the default $2 threshold against the worst-case quote and capture the result-unknown menu with a deterministic interrupted-request fixture. Verify that Enter sends no new request.
- 🧾 The CLI take uses the loopback fixture’s own placeholder credential. Verify the visible version matches the exact release binary.
- 🔐 For an authenticated tool-server capture, use masked fixture tokens and keep the bearer token and saved client configuration off screen.
