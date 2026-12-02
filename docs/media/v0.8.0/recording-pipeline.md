# Prepared candidate recording pipeline

Round three has not been published. `round-3-dryrun` tests the pipeline on the round-two application build and is **not for review**. It intentionally retains the old reader, ledger, expert strip, footer, theme and wizard defects. Published media, README.md and prior evidence are untouched.

From any directory:

```sh
/path/to/repo/docs/media/v0.8.0/record-all.sh /absolute/path/to/release/squad 3
```

For a rehearsal use `3-dryrun` instead. The supplied binary is used by all eight tapes and by the MCP child. The helper fixture executable must be at `$CARGO_TARGET_DIR/release/examples/mock_openrouter` (default `/data/cache/targets/recordings`); the runner builds that example if missing, with eight jobs. Build the candidate application once before invoking the script. Do not build concurrently in this target directory.

Requirements: VHS, ttyd, Chromium, ffmpeg/ffprobe with drawtext, gifsicle, Tesseract, DejaVu Sans Mono, `/usr/bin/python3` with Pillow and pyte. On this machine all are installed. No credential helper is invoked. `fixture-shell.sh` gives each tape a private HOME, clears real provider variables, and routes requests through a loopback fixture and pacing proxy. Only synthetic masked keys are entered.

`recipes/*.tape` are templates; the runner emits fully resolved, directly rerunnable tapes in `docs/reports/recordings-evidence/round-N/media/`, alongside the GIFs and MP4s. Resolved tapes embed the supplied binary and fixture target in Env directives after all terminal settings. It runs VHS sequentially, then `camera.py`, `evidence.py` and `scan.py` for each clip. It does not replace the published media automatically. Each successful clip gets an index row. An interrupted run resumes hash-verified outputs; use a new round folder for a different candidate. Inspect every contact sheet and strip before committing, and push each inspected clip.

Camera windows and badges live in `camera-plan.json`. Named VHS Screenshot steps are matched to the raw capture before edits. `timeline.json` records raw and encoded frame indices, crop boxes, smooth 0.4-second cosine easing, badge intervals and exact removed wait durations. The terminal alone is zoomed; the 64-pixel fixture/version strip is composed afterwards and carries `zoom` while the camera is active. FPS stays 10 throughout. Guided-start removes only the wait between its explicit wait markers and labels its measured duration. Screenshots and strips are derived from the encoded timeline, never fixed timestamps.

The chain tape uses a transparent PTY helper: Ctrl+Y sends actual PageDown keys until the real reader displays Definition of done. It forwards every application screen byte unchanged. This avoids a hard-coded page count when the candidate relocates the ledger. All intermediate pages remain visible; no content is removed. If the heading is not found within 40 pages, inspect the take rather than ship it.

MCP prints one actual stage event per round, writes every progress notification to `mcp-progress.jsonl`, and keeps the result for four seconds. Its closing command reads a labelled excerpt from the actual saved Markdown at Reasons this will fail and ends with the readable saved filename. The fixture proxy spaces model replies; playback itself is neither slowed nor accelerated.

The runner rejects ignored VHS settings, incorrect raw geometry, missing saved reports/transcripts and missing expected payoff headings. Final verification also checks edited frame counts against the declared timeline. The pipeline checks every GIF and MP4 frame with OCR for the credential prefix, scans media/tape bytes, records hashes and measurements, and rejects GIFs at or above 10 MB. Aim below 8 MB. If palette optimisation is insufficient, GIF sampling falls from 10 to 8 fps at unchanged playback duration; the MP4 and its every-frame evidence stay at 10 fps. Actual encoding settings are recorded in measure.json. No real key is retrieved, so a real key's first-eight-character check is inapplicable. Human phone-width checks and application/story validation remain required; the script cannot certify readability or product polish.
