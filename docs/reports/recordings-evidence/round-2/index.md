# v0.8.0 recording evidence · round 2

Release build at the integration merge and showcase fixture recorded in [build.json](build.json), recorded 2026-12-02. Loopback offline fixtures throughout; no real credentials loaded. Each `contact.png` samples once per second with 660 px wide tiles. Strips contain every encoded MP4 frame for one second and are located by matching a named VHS Screenshot step to the video, never by a fixed timestamp. Full-size lossless key screenshots are in `frames/`. `measure.json` includes both formats and matching details; credential scans OCR every frame (identical pixel frames share a result).

| Clip | GIF bytes | GIF duration | Source dimensions | MP4 duration | MP4 frames / fps | Review evidence |
|---|---:|---:|---|---:|---|---|
| [guided-start](../../../media/v0.8.0/guided-start.gif) | 1,097,924 | 13.10 s | 1320 × 892 | 13.10 s | 131 / 10 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [scan](guided-start/credential-scan.json) |
| [hero](../../../media/v0.8.0/hero.gif) | 1,434,839 | 15.30 s | 1320 × 892 | 15.30 s | 153 / 10 | [contact](hero/contact.png), [measure](hero/measure.json), [scan](hero/credential-scan.json) |

All listed contact sheets and moment strips were opened with the image viewer before committing. [Product issues](product-bugs.md). [Captions](../../../media/v0.8.0/captions.md). [README swaps](../../../media/v0.8.0/README-swap.md).
