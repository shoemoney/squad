> 📚 Historical record (2026-12-03); describes the project as it was then. For current guidance see [the living documentation](../../demo/walkthrough.md).

# Current release recordings

Release build from `origin/integration/v0.9.0-rc1` at `baab6cb4a3a4d0e0e75b7f4aa120395dc05d9f43`. The binary reports `squad 0.9.0-beta.1`. [Build hashes](build.json), [workflow](recording-pipeline.md), [verification](verification.json), [cleanup](cleanup.json).

All footage is from the actual release application and loopback fixture. No real provider calls or real credentials. Eighty columns, whole-raster spotlight cards over a dimmed live frame, measured labelled cuts, and original real-time playback. README.md and Rust sources are untouched. The historical `../v0.8.0/` recordings remain at their original paths with their original version captions; current beta footage is published only in this versioned directory. The producer verification receipt predates this integration archive separation.

| Recording | GIF bytes | MP4 bytes | Seconds | GIF / MP4 frames | Shows | Review |
|---|---:|---:|---:|---:|---|---|
| [hero](hero.gif) · [MP4](hero.mp4) | 3,438,123 | 1,185,051 | 28.8 | 269 / 288 | Question, contrasting blind entries, peer scores, elimination and champion. | [Six frames](evidence/hero/contact.png), [GIF at 800 px](evidence/hero/gif-800.png), [measure](evidence/hero/measure.json), [receipt](evidence/hero/visual-review.json) |
| [chain](chain.gif) · [MP4](chain.mp4) | 3,639,717 | 1,241,119 | 32.4 | 281 / 324 | Enter defaults through Tournament, Blow it up, Patch, Negative Nancy, saved PRD and its reader. | [Six frames](evidence/chain/contact.png), [GIF at 800 px](evidence/chain/gif-800.png), [measure](evidence/chain/measure.json), [receipt](evidence/chain/visual-review.json) |
| [member-failover](member-failover.gif) · [MP4](member-failover.mp4) | 1,036,265 | 396,049 | 11.6 | 88 / 116 | Free cost preview; Gemini fails, OpenAI patches instead; completed patch. | [Six frames](evidence/member-failover/contact.png), [GIF at 800 px](evidence/member-failover/gif-800.png), [measure](evidence/member-failover/measure.json), [receipt](evidence/member-failover/visual-review.json) |
| [result-reader](result-reader.gif) · [MP4](result-reader.mp4) | 1,120,553 | 416,078 | 11.6 | 110 / 116 | Saved filename, champion, answer, supporting rankings and reader navigation. | [Six frames](evidence/result-reader/contact.png), [GIF at 800 px](evidence/result-reader/gif-800.png), [measure](evidence/result-reader/measure.json), [receipt](evidence/result-reader/visual-review.json) |
| [start-menu](start-menu.gif) · [MP4](start-menu.mp4) | 1,350,857 | 365,628 | 11.2 | 98 / 112 | Start choices, preview panel and the Build mode list. | [Six frames](evidence/start-menu/contact.png), [GIF at 800 px](evidence/start-menu/gif-800.png), [measure](evidence/start-menu/measure.json), [receipt](evidence/start-menu/visual-review.json) |
| [setup](setup.gif) · [MP4](setup.mp4) | 965,764 | 325,107 | 9.7 | 72 / 97 | Masked fixture key, then the free model roster. | [Six frames](evidence/setup/contact.png), [GIF at 800 px](evidence/setup/gif-800.png), [measure](evidence/setup/measure.json), [receipt](evidence/setup/visual-review.json) |

GIF optimization coalesces identical frames while preserving duration. MP4s retain 10 fps. All four shorts are 8–15 seconds; every GIF and MP4 is below 8,000,000 bytes. Every published MP4 frame was checked for blank bodies and key-shaped text; tape bytes, GIF bytes/strings and MP4 metadata have zero credential matches. All decoded MP4 frames also pass the isolated-flash check.

All 36 evenly spaced frames and the six decoded GIF samples were visually inspected at 800 px width. Crop margins were corrected before final publication. [Combined GIF review](gif-review.png). The takeover is corroborated by the actual [MODEL_FAILOVER event](evidence/member-failover/events.json). Raw capture hashes, named source screenshots, source rectangles and real-time excerpt intervals are retained per clip; raw MP4s remain local and untracked.

The dedicated build target was deleted after verification. No running services were stopped.
