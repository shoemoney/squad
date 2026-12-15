# Squad recordings and web screenshots

All media here show the **released v1.1.0-beta.1 Linux x86_64 binary**, captured on a headless Linux development box on 2026-12-15. The release archive's SHA-256 was checked before recording:

```text
b16bf6b049aa7ab1807705de6ec5203a08683469a88b82fb6503816ae319187c
```

The archive is `squad-cli-x86_64-unknown-linux-gnu.tar.xz` from the [beta release](https://github.com/shoemoney/squad/releases/tag/v1.1.0-beta.1). The extracted binary reports `squad 1.1.0-beta.1`.

**Demo/mock endpoint:** model requests go to [the repository's mock OpenRouter](../../scripts/dev/mock-openrouter.py). Prices, spend, plans, arguments and verdicts are fixture data, not paid-run results or quality evidence. CLI setup uses the [fake-CLI fixtures](../../tests/web-e2e/seats-setup.spec.ts) and [terminal fixture](../../scripts/dev/test_cli_seat_walkthrough_pty.py), never real credentials. No generation or real login is performed by the fake CLI; its digest is not qualified for dispatch. The walkthrough stops at the unsaved preview.

Desktop web sessions use a **1440 × 900** viewport; home/setup screens and the finale include the complete scrollable page. The phone session uses **390 × 844**, captured in full. Both built-in light and dark themes are represented. Browser images use Playwright with the real page served by `squad web` (`-w local --no-open`), reusing [the browser suite's stack and mock fixtures](../../tests/web-e2e/support/stack.ts). Reduced motion is enabled for readable stills. Terminal recordings are 1360 × 900 at 10 fps (hero: 5 fps); web streaming is a 1.5-second detail crop of the active writer at 4 fps, scaled to 1360 px wide. Demo sessions use explicitly configured mock rosters; they need not match the default five writers. **No time cuts** are used; the mock deliberately answers quickly. These timings do not measure provider latency.

## Terminal recordings

| Recording | What it shows | Size |
| --- | --- | ---: |
| [terminal-hero](terminal-hero.gif) · [VHS source](tapes/terminal-hero.tape) | Pinned beta install with checksum verification, version, idea, approval, writers, combine and result | 1329 KiB |
| [terminal-seats](terminal-seats.gif) · [VHS source](tapes/terminal-seats.tape) | Shift+S, seat/backend picker, path, interpreter, model, health and unsaved Save preview | 805 KiB |
| [terminal-doctor](terminal-doctor.gif) · [VHS source](tapes/terminal-doctor.tape) | doctor --seats: default OpenRouter-only PASS; no online checks | 166 KiB |
| [terminal-debate](terminal-debate.gif) · [VHS source](tapes/terminal-debate.tape) | One-round mock debate: question, price and ruling | 480 KiB |
| [terminal-mcp](terminal-mcp.gif) · [VHS source](tapes/terminal-mcp.tape) | mcp --allow-cli, all 11 tools and a quote; no seats configured, no start call | 96 KiB |

The MCP demo sets a $50 confirmation threshold and quotes a $50 ceiling so the quote has no blockers. It never invokes a start tool. `cliSeats: []` means the demo has no configured CLI seats; `--allow-cli` alone does not assign them.

## Web screenshots and streaming

Every row is from the demo/mock session described above. Error and empty-state stills are deliberate examples with their recovery choices; recordings contain successful flows.

| Media | Screen / feature | Dimensions | Size |
| --- | --- | --- | ---: |
| [web-home-dark](web-home-dark.png) | Start/home, dark theme | 1440 × 1207 | 149 KiB |
| [web-home-light](web-home-light.png) | Start/home, light theme | 1440 × 1207 | 167 KiB |
| [web-home-mobile](web-home-mobile.png) | Phone-width start/home, light theme | 390 × 1770 | 140 KiB |
| [web-prompt](web-prompt.png) | Prompt before requesting a price | 1440 × 900 | 98 KiB |
| [web-price](web-price.png) | Quote, worst case, typical cost, approve/cancel | 1440 × 1384 | 176 KiB |
| [web-running](web-running.png) | Live writer stream (still) | 1440 × 900 | 102 KiB |
| [web-stream](web-stream.gif) | Live writer stream (short animation) | 1360 × 533 | 88 KiB |
| [web-results](web-results.png) | Completed writers and next actions | 1440 × 900 | 104 KiB |
| [web-combine-price](web-combine-price.png) | Combine quote before approval | 1440 × 1235 | 154 KiB |
| [web-combined](web-combined.png) | Combined Ultimate PRD and next actions | 1440 × 900 | 102 KiB |
| [web-prd-reader](web-prd-reader.png) | Rendered Ultimate PRD reader | 1440 × 900 | 121 KiB |
| [web-finale](web-finale.png) | Blow it up finale and hand-off prompt | 1440 × 3098 | 381 KiB |
| [web-debate-price](web-debate-price.png) | Three-round debate quote | 1440 × 900 | 118 KiB |
| [web-debate-verdict](web-debate-verdict.png) | Debate verdict and Save recommendation | 1440 × 900 | 114 KiB |
| [web-code-review](web-code-review.png) | Repository picker, scan counts and recommended action | 1440 × 900 | 93 KiB |
| [web-new-feature](web-new-feature.png) | Plan a New Feature prompt | 1440 × 900 | 105 KiB |
| [web-design-review](web-design-review.png) | Design Review page and optional repository | 1440 × 900 | 121 KiB |
| [web-seats-home](web-seats-home.png) | Shift+S setup home, current backends | 1440 × 1071 | 113 KiB |
| [web-seats-picker](web-seats-picker.png) | Writer, leader and debate seat picker | 1440 × 1573 | 146 KiB |
| [web-seats-backends](web-seats-backends.png) | Backend picker, OpenRouter recommended | 1440 × 1268 | 162 KiB |
| [web-seats-health-problem](web-seats-health-problem.png) | Synthetic API-billing problem and selected recovery | 1440 × 904 | 122 KiB |
| [web-seats-save](web-seats-save.png) | Healthy synthetic seat, unsaved Save preview | 1440 × 900 | 117 KiB |
| [web-settings-help](web-settings-help.png) | Help dialog; theme and YOLO controls visible | 1440 × 1207 | 142 KiB |
| [web-error-repository](web-error-repository.png) | Missing repository and Change folder recommendation | 1440 × 900 | 107 KiB |
| [web-empty-saved](web-empty-saved.png) | Empty saved list with Plan My Idea recommendation | 1440 × 900 | 72 KiB |
| [web-empty-prompt](web-empty-prompt.png) | Empty idea guidance before any quote | 1440 × 900 | 101 KiB |

## Re-recording

Use a clean Linux development checkout with Python 3, Node, Chrome, Playwright (install with `npm ci` in `tests/web-e2e`), VHS, ttyd, ffmpeg and gifsicle. Work from the repository root. Download the beta archive and its `.sha256` from the release above, run `sha256sum -c`, and extract it outside the checkout. Do not record a locally modified binary.

1. Run `python3 docs/media/tapes/prepare-demo.py`. It prepares `/tmp/squad-media` using the repository's terminal fake-CLI fixture, a temporary home and synthetic environment. It copies the small [MCP display client](tapes/mcp-client.py). The terminal source [common.tape](tapes/common.tape) loads that environment while hidden. It clears inherited provider/Squad configuration before recording.
2. Copy the verified release executable to `/tmp/squad-media/bin/squad`. Start the mock in another terminal: `MOCK_DELAY=0.001 python3 scripts/dev/mock-openrouter.py --port 18765`. Keep it running for the recordings. The pinned installer in the hero downloads the public release again and verifies it itself.
3. Record each tape, for example `PATH=/tmp/squad-media/bin:$PATH vhs docs/media/tapes/terminal-hero.tape`. Record tapes separately; the setup clip never saves its draft. Do not point these sessions at a real provider or real home.
4. Optimize each GIF with `gifsicle -O3 --lossy=30 -b FILE.gif`. Keep it below 8 MB. Extract frames with `ffmpeg -i FILE.gif frames/%04d.png`, inspect them, and OCR/scan every image and capture source for secrets, account identifiers and personal home paths before committing. Inspect complete frames for errors, empty panes and clipped text. Label any time cut on screen with its measured duration; these recordings contain none.
5. For web captures, use `SQUAD_BIN` pointing at the verified binary with the [existing Playwright fixtures](../../tests/web-e2e/support/fixtures.ts) and [UI helpers](../../tests/web-e2e/support/ui.ts). Never capture the one-use URL or session token. The seat fixture is only for setup/health checks; do not use a test-only admission host as a release recording. Capture the real screen after each action settles.

Next choices: **browse the media above (recommended)**, [return to the README](../../README.md#web-front-end-preview), or close this document. To stop a demo, press Ctrl+C in its terminal and stop only the mock process you started.
