# Round-four preparation · blocked dry run

**Not for review or README publication.** The two bounds have not been established for all eight clips. The real candidate rejects both 63- and 66-column rooms: it requires 80 × 24. Six required stories cannot start or reach their endpoint. No wider footage was substituted and no application minimum was changed.

This rehearsal is pinned to integration `a3a15aac88084c24bdaaec8bdea6d5c99b111729`, merged as `3ddfb5f2`, with recording-only fixture changes. [Source proof](candidate-source.json), [build](build.json), [release log](release-build.log). It does not assess or publish polish-f. Integration advanced during preparation; the subsequently observed 915dec5c also still declares MIN_WIDTH = 80.

| Clip | Dry-run status | GIF bytes | MP4 bytes | Dimensions | Duration GIF / MP4 | GIF / MP4 frames | MP4 fps | Evidence / prepared tape |
|---|---|---:|---:|---|---:|---:|---:|---|
| hero | Blocked by room minimum | — | — | — | — | — | — | [prepared tape](media/hero.tape), [63-cell wall](checks/preflight-63.png), [66-cell wall](checks/preflight-66.png) |
| guided-start | Blocked by room minimum | — | — | — | — | — | — | [prepared tape](media/guided-start.tape), [63-cell wall](checks/preflight-63.png), [66-cell wall](checks/preflight-66.png) |
| chain | Blocked by room minimum | — | — | — | — | — | — | [prepared tape](media/chain.tape), [63-cell wall](checks/preflight-63.png), [66-cell wall](checks/preflight-66.png) |
| themes | Blocked by room minimum | — | — | — | — | — | — | [prepared tape](media/themes.tape), [63-cell wall](checks/preflight-63.png), [66-cell wall](checks/preflight-66.png) |
| expert | Blocked by room minimum | — | — | — | — | — | — | [prepared tape](media/expert.tape), [63-cell wall](checks/preflight-63.png), [66-cell wall](checks/preflight-66.png) |
| first-run | Blocked by room minimum | — | — | — | — | — | — | [prepared tape](media/first-run.tape), [63-cell wall](checks/preflight-63.png), [66-cell wall](checks/preflight-66.png) |
| [failure](media/failure.gif) | Recorded; picker layout fails | 942,203 | 437,731 | 1320 × 1184 | 13.90 / 13.90 | 139 / 139 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [edits](failure/timeline.json), [credential scan](failure/credential-scan.json), [tape](media/failure.tape) |
| [mcp](media/mcp.gif) | Recorded; crop margins pass, app wording pending | 507,872 | 237,611 | 1320 × 904 | 14.50 / 14.50 | 145 / 145 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [edits](mcp/timeline.json), [credential scan](mcp/credential-scan.json), [tape](media/mcp.tape) |

## Bounds and crop gate

[Crop/coverage result](checks/crop-check.json) is **FAIL**. All available key frames and 420 px renders clear the measured two-character-cell right and bottom margins. There are no zooms. That geometric check cannot establish semantic completion of app-rendered content: the narrow repaired picker ellipsizes descriptions, so a visual veto also fails the gate. Missing fresh payoffs for six clips fail it too. [Layout veto](checks/layout-findings.json), [OCR gate self-test](checks/crop-gate-self-test.json).

The gate uses Tesseract word boxes on every full-size key frame (including any future zoomed key frame) and every 420 px derivative. It rejects missing required clips, absent zoom evidence, edge glyphs and explicit visual layout failures. The self-test accepts safely inset text and rejects actual rendered text at the right and bottom edges. Those synthetic test images are not candidate footage.

The source is 1320 px wide with DejaVu Sans Mono 32, LetterSpacing 0 and 48 px padding; the real room reports 63 × 25. A second diagnostic at font 31/padding 48 reports 66 × 27. MCP uses a shorter full terminal frame, not a crop. The permanent offline-fixture/version caption remains outside the terminal. No magnification or speed changes.

## Still wrong in the app

1. **Hard minimum blocks the recipe.** `MIN_WIDTH = 80` rejects 63 × 25 and 66 × 27. This blocks hero, guided-start, chain, themes, expert and first-run's required first question. [Actual 63-cell frame](checks/preflight-63.png), [66-cell frame](checks/preflight-66.png), [preflight measurements](checks/narrow-preflight.json), [application layout source](../../../../crates/squad-tui/src/layout.rs).
2. **Picker descriptions are ellipsized at 63 columns.** The frame has safe outer margins and complete footer glyphs, but descriptions such as “general chat…” are incomplete. It cannot pass the whole-line requirement. [Full picker frame](failure/frames/repair.png), [420 px render](failure/repair-420.png).
3. **Current MCP progress counts stages as rounds.** The request is `rounds: 2`; the unchanged engine emits five attack/revision stages labelled Round. The labelled wait cut removes sparse waiting, not this disclosure; all notifications are retained. [Actual transcript](mcp/mcp-progress.jsonl). Polish-f's progress wording is not assessed in this pinned build.

No new claim is made about the pending filename-only header, single Overview, Free scan wording, theme re-wrap, status-heading and hint-row changes. The six blocked compact stories must be exercised on a compatible candidate before those layouts or their durations can be accepted. In particular, chain's 10 fps GIF size is not measured; its prepared encoder attempts 10 fps before falling back only if necessary.

## What was inspected and preserved

The two available contact sheets, all five one-second consecutive-frame strips, every available 420 px key render and both full-size preflight frames were opened in the image viewer before their artifacts were committed. The cause, repaired free model rows, MCP findings, saved-report title and basename are readable at 420 px. This is not acceptance of the picker descriptions or the six absent payoffs. [Visual inspection](visual-review.md), [captions](captions.md).

All created clips are offline fixtures; no paid/live model calls or real credentials. Byte scans and every-frame GIF/MP4 OCR for the two recorded clips report zero credential matches. Diagnostic MP4s and all eight prepared tapes also have zero matches. [Diagnostic scan](checks/preflight-credential-scan.json). Key-first-eight scanning is not applicable because no real key was loaded. The only keys typed are explicitly synthetic fixtures.

All eight tapes and the new concise fixture are prepared. All 26 findings are mapped in [preparation.md](preparation.md). Plan lines, finding titles, critiques and fixes are at most 38 characters. The runner attempts all eight on a candidate that supports the narrow room; on this build it collects the independent repair/MCP rehearsal and exits nonzero with the failed gate. [One-command log](record-all.log), [verification](verification.json).

Public `docs/media/v0.8.0/*.gif`, `*.mp4`, their published tapes/captions and README.md were not manually changed. Earlier evidence is preserved. Actual `round-4/` publication has not been run.

[Artifact/preservation checks](artifact-check.json), [recording-target cleanup](cargo-clean.log).
