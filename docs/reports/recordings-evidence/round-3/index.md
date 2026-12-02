# round-3 · candidate recordings · inspected

All clips are offline fixtures, with an unzoomed permanent caption. Camera moves are labelled “zoom”; every removed wait is labelled TIME CUT with its measured duration. No playback speed changes. [Build](build.json).

| Clip | GIF bytes | MP4 bytes | Dimensions | GIF / MP4 seconds | GIF / MP4 frames | MP4 fps | Evidence |
|---|---:|---:|---|---:|---:|---:|---|
| [hero](media/hero.gif) | 4,552,779 | 2,178,475 | 1320 × 904 | 21.60 / 21.60 | 214 / 216 | 10 | [contact](hero/contact.png), [measure](hero/measure.json), [edits](hero/timeline.json), [scan](hero/credential-scan.json) |
| [guided-start](media/guided-start.gif) | 3,601,337 | 1,618,607 | 1320 × 904 | 14.00 / 14.00 | 139 / 140 | 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [edits](guided-start/timeline.json), [scan](guided-start/credential-scan.json) |
| [chain](media/chain.gif) | 6,911,967 | 4,630,055 | 1320 × 904 | 29.63 / 29.60 | 232 / 296 | 10 | [contact](chain/contact.png), [measure](chain/measure.json), [edits](chain/timeline.json), [scan](chain/credential-scan.json) |
| [themes](media/themes.gif) | 2,890,883 | 1,584,497 | 1320 × 904 | 13.20 / 13.20 | 131 / 132 | 10 | [contact](themes/contact.png), [measure](themes/measure.json), [edits](themes/timeline.json), [scan](themes/credential-scan.json) |
| [expert](media/expert.gif) | 1,350,685 | 695,067 | 1320 × 904 | 12.00 / 12.00 | 118 / 120 | 10 | [contact](expert/contact.png), [measure](expert/measure.json), [edits](expert/timeline.json), [scan](expert/credential-scan.json) |
| [first-run](media/first-run.gif) | 3,258,234 | 1,438,635 | 1320 × 904 | 14.00 / 14.00 | 125 / 140 | 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [edits](first-run/timeline.json), [scan](first-run/credential-scan.json) |
| [failure](media/failure.gif) | 3,633,250 | 1,552,738 | 1320 × 904 | 15.40 / 15.40 | 147 / 154 | 10 | [contact](failure/contact.png), [measure](failure/measure.json), [edits](failure/timeline.json), [scan](failure/credential-scan.json) |
| [mcp](media/mcp.gif) | 1,729,890 | 891,312 | 1320 × 904 | 17.80 / 17.80 | 175 / 178 | 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [edits](mcp/timeline.json), [scan](mcp/credential-scan.json) |

Phone checks: full-size key PNGs and 420 px derivatives accompany each clip. These and every contact/strip were visually inspected. See [known limitations](limitations.md) for the observed build behavior and unexercised cases.

[Captions](captions.md).

[Retained product issues](product-bugs.md).

[Artifact verification](verification.json).

MCP: [all progress events](mcp/mcp-progress.jsonl), [actual saved report](mcp/job-queue-review.md).

Chain: [actual saved PRD](chain/saved-report.md).

## Candidate source and seven polish checks

Built once from application source at integration **6b9cbadf76edf842ff1fede40623247a1aea795e**; only recording fixture data differs. [Source/build proof](candidate-source.json), [release log](release-build.log). All eight clips are fresh round-three VHS captures, not round-two or dry-run footage. Recording branch commits in per-clip measurements identify the recording recipe state; the application binary hash is constant in every tape and build.json.

| Requested fix | Observed in this build | Unzoomed frame / consecutive frames |
|---|---|---|
| Saved PRD opens with title and Overview, not ledger | Fixed: title, Overview, Requirements and Definition of done on its first page | [PRD first page](checks/prd-first-page.png), [actual Markdown](chain/saved-report.md) |
| Result reader has no cache path or HTML comment | Partial: HTML comment removed and readable basename first; abbreviated cache path remains | [Reader header](checks/reader-header.png) |
| Theme picker previews over live room | Fixed: populated contest remains visible through five palette previews, each about 1.5 s | [Mocha](checks/theme-live-preview.png), [Dracula](checks/theme-contrast-preview.png), [tape](media/themes.tape) |
| No shell flash after wizard | Fixed in captured transition: every 10 fps frame shows picker, opening screen or ready room | [All-frame transition](checks/wizard-transition.png), [source anchors](checks/sources.json) |
| Expert strip fits | Fixed: all compact actions stay on one row at this terminal size | [Entire expert screen](checks/expert-strip.png) |
| No ellipsized menu rows | Fixed in captured guided menus: short complete labels plus a complete selected explanation | [Champion menu](checks/guided-menu.png) |
| Footers do not wrap | Fixed on scan consent, picker, repaired picker and result menu at this terminal size | [Scan](checks/scan-footer.png), [picker](checks/picker-footer.png), [repair](checks/repair-footer.png), [menu](checks/guided-menu.png) |

## still wrong in the app

- **Cache paths:** abbreviated `/data/cache/...` still follows the filename in hero, guided-start and chain readers. Chain also exposes the original long saved-report path in the Nancy room output. These full views remain in the videos. [Reader frame](checks/reader-header.png), [chain contact at 18–19 s](chain/contact.png).
- **Repeated Overview:** the PRD repeats the same overview below the title and again under Overview. The unchanged renderer interpolates `d.overview` twice. [First page](checks/prd-first-page.png), [saved file](chain/saved-report.md).
- **Confusing scan price:** before selecting the free scan, the consent page prominently estimates about $0.18 for the optional paid scan. The same page says no paid model is called unless `a` is chosen; Enter takes the free path and the following scan/picker mark those models FREE. This is a copy/estimate ambiguity, not evidence of a paid call. Visible in first-run and failure. [Consent frame](checks/scan-footer.png).

[Product bug details](product-bugs.md). No app rendering changes were made to hide these observations.

## Review and phone readability

All eight contact sheets, all 23 consecutive-frame strips, every 420 px moment render, the additional PRD title render, the lossy GIF's PRD phone render and all unzoomed fix checks were opened in the image viewer. [Inspection record](visual-review.md). Payoff headlines are readable at 420 px during labelled punch-ins: champion / Now what, participant names / completed queue result, stale-worker finding / fenced patch / PRD title / Definition of done, rejection cause / Check key / Quit, free picker rows, expert actions, and both MCP findings. Full terminal screens, long line endings and secondary controls remain fine type at phone width; this does not claim every word is readable on a physical phone.

The picker has **0 proven** in this fresh fixture profile; the proven-model UI exists, but this footage does not demonstrate ordering with proven models. Only the free roster is selected. MCP requests `rounds: 2`; the engine's phase progress counts through five attack/revision stages. The client displays one actual event per stage at original speed, preserving all notifications in its transcript.

Every tape/GIF/MP4 byte scan and OCR scan of every GIF and MP4 frame reports **0 credential matches**. No real key was loaded; key-prefix checks beyond the generic prefix are therefore not applicable. All GIFs are under 8 MB. MP4s and evidence retain 10 fps; the chain GIF samples at 8 fps without changing playback speed. Only guided-start removes a measured model wait, visibly labelled TIME CUT 6.4 s. Camera moves have 0.4 s easing and a zoom label; the fixture caption stays unzoomed throughout.

README.md matches the integrated restyling branch and was not manually edited. Earlier round evidence remains unchanged. [Swap instructions](../../../media/v0.8.0/README-swap.md).

[Published-copy checks](publication-check.json), [successful one-command resume](record-all-resume.log), [build-target cleanup](cargo-clean.log).
