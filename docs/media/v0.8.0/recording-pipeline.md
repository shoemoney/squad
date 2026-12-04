> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../../demo/walkthrough.md).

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

## Round six: reading budgets

Run `docs/media/v0.8.0/record-all.sh /path/to/release/squad 6`. The loopback `mock_openrouter` example must be built in `/data/cache/targets/recordings/release/examples/`; VHS captures remain serial under the recordings lock. The driver retains raw footage, matches named tape screenshots, and resumes only when the binary, fixture, tape, raw capture, plan and relevant script hashes match.

`camera-plan-r6.json` defines consecutive real-time excerpts and whole-raster card panels. A comparison can cite more than one named screenshot; it never synthesizes terminal text. Every internal omitted interval gets a CUT label, or TIME CUT when it overlaps a recorded model wait. Every spotlight has a one-second, every-frame review strip. `REC_ONLY=hero` selects a clip; `REC_EDIT_ONLY=1` preserves valid takes while editing.

`hold-check.py` routes schema-six timelines to the extended gate. It independently OCRs source panels, rejects cards above 35 words, enforces `max(2.5, words/3) <= stable_seconds <= max(2.5, words/3)+1`, excludes the 0.4-second eases, requires the named payoff at full size before 60%, and rejects clips longer than their round-five measurements. It also checks opacity, caption spacing and full-size strip coverage. Fourteen positive/negative reading/deadline cases exercise the gate.

The crop gate checks published key frames and every phone render with OCR, plus original source glyph pixels before any card padding. Source pixel checks distinguish text from flat dark/light/selected backgrounds and uniform terminal rules/cursors; right margins remain two character cells and source bottom margins two pixels. Six positive/negative pixel cases cover short text, masked fields, selected/light backgrounds and right/bottom clipping. No clip is exempt.

The final verifier compares encoded frame counts, durations, media/tape/raw SHA-256 values, credential scans, immutable round-five limits and source/output interval lengths. Source excerpts always advance at 10 fps; no freeze frames or speed changes. A credential scan may be reused only when the newly encoded GIF/MP4/tape and retained raw hashes are identical to an existing zero-match scan. All contacts, strips and 420 px renders still require visual inspection before publication; `visual-review.json` records their exact hashes.

## Round seven finishing pass

After rebuilding the pinned release binary and fixture, run `./docs/media/v0.8.0/record-all.sh /path/to/squad 7`. Round seven retains four verified round-six raw takes and retakes guided-start, themes, expert and first-run. Reuse is allowed only when the binary and fixture hashes match; per-clip provenance records the original raw/tape hashes and the path-only tape rewrite.

`camera-plan-r7.json` names the tighter, fixed canvas for each clip, real byline/request/menu excerpts, reading holds and payoff. Published glyphs keep the two-cell right margin. Tight internal source excerpts require clear glyph boundaries before composition; the final card/phone gate still measures the published edge. Palette insets appear directly; opaque spotlight moves retain the 0.4-second ease. Every omission remains labelled and every retained interval advances through consecutive real source frames.

The schema-7 hold gate preserves the 35-word and two-sided reading-time limits, and the named payoff deadline. The finishing duration bound is ±1.5 seconds from immutable round-six measurements. `check-theme-seven.py` verifies the same completed preview transcript and three ready members in all three palettes. `verify-seven.py` also checks bylines, equal hero action scales, the real expert action mapping, the actual MCP identity/request, source hashes and all eight zero-match scans. Visual approval is separate: open every contact sheet, strip and phone render, then record final image hashes before publishing media.
