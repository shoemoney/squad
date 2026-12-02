# v0.8.0 recording evidence · round 1

Release build at `b99d6bdd`, recorded 2026-12-02. Loopback offline fixtures throughout; no real credentials loaded. Each `contact.png` samples once per second with 660 px wide tiles. Strips contain every encoded MP4 frame for one second and are located by matching a named VHS Screenshot step to the video, never by a fixed timestamp. Full-size lossless key screenshots are in `frames/`. `measure.json` includes both formats and matching details; credential scans OCR every frame (identical pixel frames share a result).

| Clip | GIF bytes | GIF duration | Source dimensions | MP4 duration | MP4 frames / fps | Review evidence |
|---|---:|---:|---|---:|---|---|
| [chain](../../../media/v0.8.0/chain.gif) | 1,201,665 | 16.00 s | 1320 × 804 | 16.00 s | 160 / 10 | [contact](chain/contact.png), [measure](chain/measure.json), [scan](chain/credential-scan.json) |
| [expert](../../../media/v0.8.0/expert.gif) | 929,030 | 12.30 s | 1320 × 804 | 12.30 s | 123 / 10 | [contact](expert/contact.png), [measure](expert/measure.json), [scan](expert/credential-scan.json) |
| [failure](../../../media/v0.8.0/failure.gif) | 613,428 | 12.70 s | 1320 × 804 | 12.70 s | 127 / 10 | [contact](failure/contact.png), [measure](failure/measure.json), [scan](failure/credential-scan.json) |
| [first-run](../../../media/v0.8.0/first-run.gif) | 900,917 | 12.70 s | 1320 × 804 | 12.70 s | 127 / 10 | [contact](first-run/contact.png), [measure](first-run/measure.json), [scan](first-run/credential-scan.json) |
| [guided-start](../../../media/v0.8.0/guided-start.gif) | 971,108 | 12.30 s | 1320 × 804 | 12.30 s | 123 / 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [scan](guided-start/credential-scan.json) |
| [hero](../../../media/v0.8.0/hero.gif) | 853,697 | 13.20 s | 1320 × 804 | 13.20 s | 132 / 10 | [contact](hero/contact.png), [measure](hero/measure.json), [scan](hero/credential-scan.json) |
| [mcp](../../../media/v0.8.0/mcp.gif) | 501,317 | 12.90 s | 1320 × 804 | 12.90 s | 129 / 10 | [contact](mcp/contact.png), [measure](mcp/measure.json), [scan](mcp/credential-scan.json) |
| [themes](../../../media/v0.8.0/themes.gif) | 582,735 | 12.10 s | 1320 × 804 | 12.10 s | 121 / 10 | [contact](themes/contact.png), [measure](themes/measure.json), [scan](themes/credential-scan.json) |

All listed contact sheets and moment strips were opened with the image viewer before committing. [Product issues](product-bugs.md). [Captions](../../../media/v0.8.0/captions.md). [README swaps](../../../media/v0.8.0/README-swap.md).

All eight requested clip files are supplied. The exact one-line expert strip cannot be shown at this width because the shipped strip wraps; the clip and caption retain that behavior. Proven-model-first ordering is absent in this base, so first-run shows catalog order with free answered models first. Only the chain removes waits: [measured cuts](chain/edits.json). [Build identity](build.json) and [final verification](verification.json).
