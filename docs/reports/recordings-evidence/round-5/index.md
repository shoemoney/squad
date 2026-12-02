# Round 5 · opaque spotlights

All clips: Squad v0.8.0, offline fixture, 2026-12-02. [Build](build.json). No real key or paid calls.

| Clip | GIF bytes | MP4 bytes | Seconds | FPS | Evidence |
|---|---:|---:|---:|---:|---|
| [hero](media/hero.gif) | 5,864,621 | 2,409,547 | 20.1 | 10 | [contact](hero/contact.png), [measure](hero/measure.json), [timeline](hero/timeline.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 6,612,262 | 2,761,044 | 26.2 | 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [timeline](guided-start/timeline.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 7,488,499 | 3,352,658 | 22.1 | 10 | [contact](chain/contact.png), [measure](chain/measure.json), [timeline](chain/timeline.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 1,565,236 | 671,651 | 14.8 | 10 | [contact](themes/contact.png), [measure](themes/measure.json), [timeline](themes/timeline.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 3,078,942 | 1,411,446 | 11.7 | 10 | [contact](expert/contact.png), [measure](expert/measure.json), [timeline](expert/timeline.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 4,926,954 | 1,947,406 | 17.8 | 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [timeline](first-run/timeline.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 2,568,838 | 1,012,252 | 11.0 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [timeline](failure/timeline.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 2,835,617 | 1,115,921 | 16.6 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [timeline](mcp/timeline.json), [scan](mcp/credential-scan.json) |

Opaque cards over live dimmed/blurred context; 0.4 s ease; unscaled fixture/version caption. Theme-name insets preserve whole-room brightness. Every cut is labelled, with no speed changes. [Crop gate](checks/crop-check.json), [hold gate](checks/hold-check.json). Visual review is mandatory.

## Visual review and phone checks

Fresh footage from the final release build, not reused from round 4, round 4b or the dry run. [Build provenance](build-source.json) and [candidate ancestry](checks/candidate-ancestry.json) pin the binary and all three requested branches. No timeout fallback. The application source is integration fba392fe plus recording fixture data; no application-code edits were made for the clips.

All eight contact sheets, 23 every-frame strips and 37 phone renders were inspected with an image viewer. Their exact hashes are in [visual-review.json](visual-review.json). The crop and hold gates both pass; cards remain opaque throughout camera motion and the surrounding real terminal remains visible. Whole-line cameras were adjusted after Markdown rendering moved the reader text; [resolved edit findings](checks/layout-findings.json) retain the before frames.

| Clip | Readable at 420 px |
|---|---|
| hero | Contrasting entry lines, scores, ELIMINATED, champion and Now what? |
| guided-start | Build a plan, Tournament, typed question, member names and the finished plan |
| chain | Stale-worker finding, lease-token fix, PRD title, Overview and Definition of done |
| themes | The three palette names; whole-room colours stay bright |
| expert | Complete shortcut letters, the attack cause and Ctrl+G badges |
| first-run | Free scan: $0.00, FREE/ready rows, both contrasting answers |
| failure | Rejection cause, labelled options and repaired FREE/ready roster |
| mcp | rounds: 2, progress stages, both findings and saved report filename |

[Response to all 18 reviewer findings](reviewer-response.md).

## App fixes checked in the final frames

| Fix | Visible proof |
|---|---|
| Rendered reader/transcript Markdown | [Winning plan](guided-start/frames/first-result.png), [attack](expert/frames/attack-result.png) |
| Attacker names in patched risks | [Patch](chain/frames/patched-plan.png) |
| Replacement distinguishes the rejected prior key | [Visible paste step](failure/marks/paste.png) |
| Theme picker leaves the room/input area visible and rewraps room text | [Light preview](themes/steps/light.png), [contact](themes/contact.png) |
| Saved PRD starts with title and one Overview; no internal ledger, cache path or HTML comment | [Title](chain/frames/camera-prd-title.png), [Definition of done](chain/frames/prd-content.png) |
| Expert strip fits; guided menu descriptions and footer rows fit | [Strip](expert/frames/expert.png), [menu](hero/frames/champion-next-step.png), [picker](first-run/steps/picker.png) |
| Wizard opens the room without a shell flash | [Every-second contact](first-run/contact.png), retained raw capture |
| Updated chain defaults | [Hero recommendation](hero/frames/champion-next-step.png), [chain tape](media/chain.tape) follows the corrected actions |

## Still wrong in the app

No confirmed remaining issue in these captures. [Product checks and limitations](product-bugs.md). The fresh profile has no historical proven models, so proven-first sorting is not demonstrated. The MCP shell intentionally reads a Markdown excerpt; it does not claim to be the application’s formatted reader.

All clips are offline fixtures, continuously labelled. Every model wait/navigation cut is labelled; no playback speed changes. All MP4s are 10 fps; GIF sampling and optimization settings are recorded in each measure.json. Every GIF is below 8 MB. Credential matches: zero across tape text, raw/edited video frames and GIF frame OCR. No real key was retrieved.
