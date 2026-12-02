# Candidate recording pipeline

Run from any directory with a real v0.8.0 release binary:

```sh
docs/media/v0.8.0/record-all.sh /absolute/path/to/release/squad 5-dryrun
docs/media/v0.8.0/record-all.sh /absolute/path/to/release/squad 5
```

The first command writes rehearsal evidence under `round-5-dryrun/`; the second records fresh footage under `round-5/`. They never substitute footage between rounds or automatically overwrite README media. A different binary requires a different evidence directory. The runner resumes only when capture, fixture, tape, edit inputs and scanned output hashes agree.

Build the application once before recording. Use `CARGO_TARGET_DIR=/data/cache/targets/recordings`, `CARGO_BUILD_JOBS=8`, and one build at a time. The helper fixture is `release/examples/mock_openrouter`; the runner builds it if missing. Requirements are VHS, ttyd, Chromium, ffmpeg/ffprobe, gifsicle, Tesseract, DejaVu Sans Mono and `/usr/bin/python3` with Pillow and pyte.

`recipes-r5/*.tape` and `camera-plan-r5.json` are the source recipes. Resolved tapes, raw captures, final GIF/MP4 files and evidence are retained in the selected round. Every tape launches the actual supplied binary. `fixture-shell.sh` creates a private HOME, clears provider variables and routes calls only to the loopback fixture. No credential helper or paid model is used. The permanent caption identifies offline fixture output and v0.8.0.

VHS captures run sequentially. `match-capture.py` locates named tape screenshots in that capture; it never locates moments from a fixed video timestamp. `spotlight-camera-r5.py` applies labelled cuts and opaque whole-raster cards over the live terminal at 30% brightness with light blur, border and shadow. The caption remains unscaled. Movement has a 0.4-second cosine ease; card opacity is always 100%. Palette insets keep the whole room undimmed. Their navigation cuts are labelled CUT; removed model waits say TIME CUT with measured durations. No playback speed is changed.

Cards can combine neighbouring whole source strips at their own fit scales; no text is retyped, reflowed or stretched. Every source rectangle and scale is recorded in `timeline.json`. Key PNGs and one-second strips sample the full-size hold. `crop-check.py` checks every key frame, every 420 px derivative and every source window, requiring a two-cell right margin and clear glyphs at source/card bottoms. `hold-check.py` deducts camera eases and rejects holds below 2.5 seconds, or three seconds for five or more lines. It also checks that a key strip stays wholly inside the full-size hold and rejects caption collisions. Eleven positive/negative gate cases run before captures. Expert must fit within 12 seconds.

`evidence.py` generates contacts with one frame per second, every-frame strips, full-size key PNGs, 420 px PNG/GIF payoff renders and measurements. `scan.py` scans all tape/media bytes and every decoded GIF, edited MP4 and raw capture frame. Identical pixel frames are OCRed once. A previous zero-match raw scan can be reused only for the exact raw SHA256. No real key is retrieved, so a real key's first-eight-character test is inapplicable.

GIFs must be below 8,000,000 bytes. Optimisation uses gifsicle -O3 with lossy palette optimisation; if necessary, GIF sampling falls from 10 to 8 fps without changing duration. MP4s and their every-frame evidence stay at 10 fps. Encoding settings are recorded in each measure file.

The chain's transparent PTY helper forwards app output unchanged; Ctrl+Y scrolls the actual PRD reader to Definition of done. Explicit b/p/w action keys avoid relying on changing menu defaults. MCP prints the real tool arguments, selected actual progress events and structured findings, then reads an excerpt of the saved report. Its complete progress transcript and saved report are retained.

Before final recording, fetch and use `candidate-check.py` to verify that polish-g, chain-c and chain-d are ancestors of integration. Record the pinned head after the gate passes, or after the requested 90-minute wait expires, documenting any missing fixes.

A successful script run is not visual approval. Look at every contact, strip and phone render before committing a clip. Record product defects with their frames; never disguise them. Publish only the inspected media, keep captions and README-swap instructions current, push after each completed clip, and clean the recording target when done. README.md is owned by the restyling branch.
