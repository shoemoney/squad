# v0.8.0 recording evidence · round 1

Release build at `b99d6bdd`, recorded 2026-12-02. Loopback offline fixtures throughout; no real credentials loaded. Each `contact.png` samples once per second with 660 px wide tiles. Strips contain every encoded MP4 frame for one second and are located by matching a named VHS Screenshot step to the video, never by a fixed timestamp. Full-size lossless key screenshots are in `frames/`. `measure.json` includes both formats and matching details; credential scans OCR every frame (identical pixel frames share a result).

| Clip | GIF bytes | GIF duration | Source dimensions | MP4 duration | MP4 frames / fps | Review evidence |
|---|---:|---:|---|---:|---|---|
| [guided-start](../../../media/v0.8.0/guided-start.gif) | 594,508 | 16.40 s | 1320 × 900 | 16.36 s | 409 / 25 | [contact](guided-start/contact.png), [measure](guided-start/measure.json), [scan](guided-start/credential-scan.json) |
| [themes](../../../media/v0.8.0/themes.gif) | 821,156 | 20.60 s | 1320 × 900 | 20.64 s | 516 / 25 | [contact](themes/contact.png), [measure](themes/measure.json), [scan](themes/credential-scan.json) |

All listed contact sheets and moment strips were opened with the image viewer before committing. [Product issues](product-bugs.md). [Captions](../../../media/v0.8.0/captions.md). [README swaps](../../../media/v0.8.0/README-swap.md).
