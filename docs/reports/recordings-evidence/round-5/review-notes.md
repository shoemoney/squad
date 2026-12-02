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

All clips are offline fixtures, continuously labelled. Every model wait/navigation cut is labelled; no playback speed changes. All MP4s and GIF source sampling are 10 fps; gifsicle merges duplicate frames without changing their duration. No chain frame-rate exception. Optimization settings are recorded in each measure.json. Every GIF is below 8 MB. Credential matches: zero across tape text, raw/edited video frames and GIF frame OCR. No real key was retrieved.
