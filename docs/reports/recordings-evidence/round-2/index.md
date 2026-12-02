# v0.8.0 recording evidence · round 2

Release build at the integration merge and showcase fixture recorded in [build.json](build.json), recorded 2026-12-02. Loopback offline fixtures throughout; no real credentials loaded. Each `contact.png` samples once per second with 660 px wide tiles. Strips contain every encoded MP4 frame for one second and are located by matching a named VHS Screenshot step to the video, never by a fixed timestamp. Full-size lossless key screenshots are in `frames/`. `measure.json` includes both formats and matching details; credential scans OCR every frame (identical pixel frames share a result).

| Clip | GIF bytes | GIF duration | Source dimensions | MP4 duration | MP4 frames / fps | Review evidence |
|---|---:|---:|---|---:|---|---|
| [chain](../../../media/v0.8.0/chain.gif) | 5,157,870 | 25.10 s | 1320 × 892 | 25.10 s | 251 / 10 | [contact](chain/contact.png), [measure](chain/measure.json), [scan](chain/credential-scan.json) |
| [expert](../../../media/v0.8.0/expert.gif) | 1,584,539 | 13.50 s | 1320 × 892 | 13.50 s | 135 / 10 | [contact](expert/contact.png), [measure](expert/measure.json), [scan](expert/credential-scan.json) |
| [failure](../../../media/v0.8.0/failure.gif) | 836,271 | 12.30 s | 1320 × 892 | 12.30 s | 123 / 10 | [contact](failure/contact.png), [measure](failure/measure.json), [scan](failure/credential-scan.json) |
| [first-run](../../../media/v0.8.0/first-run.gif) | 1,071,808 | 12.30 s | 1320 × 892 | 12.30 s | 123 / 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [scan](first-run/credential-scan.json) |
| [guided-start](../../../media/v0.8.0/guided-start.gif) | 1,097,924 | 13.10 s | 1320 × 892 | 13.10 s | 131 / 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [scan](guided-start/credential-scan.json) |
| [hero](../../../media/v0.8.0/hero.gif) | 2,069,160 | 18.90 s | 1320 × 892 | 18.90 s | 189 / 10 | [contact](hero/contact.png), [measure](hero/measure.json), [scan](hero/credential-scan.json) |
| [mcp](../../../media/v0.8.0/mcp.gif) | 1,078,219 | 13.20 s | 1320 × 892 | 13.20 s | 132 / 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [scan](mcp/credential-scan.json) |
| [themes](../../../media/v0.8.0/themes.gif) | 1,783,993 | 14.20 s | 1320 × 892 | 14.20 s | 142 / 10 | [contact](themes/contact.png), [measure](themes/measure.json), [scan](themes/credential-scan.json) |

All listed contact sheets and moment strips were opened with the image viewer before committing. [Product issues](product-bugs.md). [Captions](../../../media/v0.8.0/captions.md). [README swaps](../../../media/v0.8.0/README-swap.md).

## Phone-width checks

Each key moment also has a 420 px derivative beside its contact sheet. At that width I could read the short headings and counters: Build a plan / participant names (guided-start), champion and 9/8/6 scores (hero), finding headline and fenced-plan title (chain), theme name (themes), champion and Ctrl+G badge (expert), wizard step and FREE answered (first-run), Key rejected (failure), COMPLETE and finding titles (MCP). Long instructions, paths, menu descriptions and report paragraphs still require the full-size view; these are not claimed comfortably phone-readable.

## Product limitations

See [product-bugs.md](product-bugs.md) for retained issues and frame links. The fixture/free header shows names rather than a session UUID; the paid-header case is not exercised. No cuts conceal product behavior. The theme picker replaces the conversation while open; populated contest content is visible before and after it, not behind it.

## Remaining issues by clip

| Clip | Still visible / not exercised |
|---|---|
| hero | Ellipsized result-menu descriptions. Free header shows names. |
| guided-start | No UUID header on the free route. Guided @peers rejection reproduced separately in product-bugs.md. |
| chain | Menu ellipses; serialized finding ledger in the PRD, visible while scrolling; raw report path during Nancy. |
| themes | Picker replaces the populated conversation; no half-repaint observed in the inspected named strips. |
| expert | Action strip wraps; restored menu descriptions truncate. |
| first-run | Picker/consent footer wrapping; brief launch-prompt flash; separate proven-first ordering not visible. |
| failure | Picker/consent footer wrapping after repair. |
| mcp | Actual report uses an internal UUID path; client copies it to a readable alias before reading it. |

Paid-header UUID behavior is not exercised. All 23 reviewer findings and their disposition are mapped in [reviewer-response.md](reviewer-response.md).
