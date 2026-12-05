> 📚 Historical record (2026-12-02); describes the project as it was then. For current guidance see [the living documentation](../../demo/walkthrough.md).

# v0.9.0 README recordings

These captures use the release build at integration commit baab6cb4a3a4d0e0e75b7f4aa120395dc05d9f43. Its reported version is v0.9.0-beta.1. No real provider calls or credentials are used.

The workflow reuses the v0.8.0 VHS recipes, compact job-queue fixture, private fixture shell, screenshot matching and whole-raster spotlight camera. The terminal is 80 columns. Short fixture lines are captured from the actual application; cards enlarge original raster strips over a dimmed live frame. Excerpts play at the original 10 fps. Every omitted interval is labelled CUT or TIME CUT. The chain uses Enter defaults throughout, after typing its question.

Build sequentially with:

```sh
CARGO_TARGET_DIR="$HOME/squad-targets/recordings" CARGO_BUILD_JOBS=6 cargo build --release -p squad-cli --bin squad --example mock_openrouter
/usr/bin/python3 docs/media/v0.9.0/capture.py start-menu setup hero chain result-reader member-failover
```

Capture creates resolved tapes and source hashes. `recipes/` contains portable source tapes. The capture directory contains raw footage locally, named screenshots and the terminal grid report. `camera-plan.json` selects the new screens, using the existing spotlight camera. Match the current take with `docs/media/v0.8.0/match-capture.py`, run `spotlight.py`, then `finish.py` with REC_MEDIA_DIR, REC_EVIDENCE_ROOT and REC_CAMERA_PLAN pointing to this directory, its evidence subdirectory and camera-plan.json respectively.

`finish.py` creates an optimized GIF below 8 MB, retains the MP4, extracts six evenly spaced frames at 800 px width and creates a contact sheet. It checks all decoded MP4 frames for blank bodies and key-shaped text, along with tape bytes, GIF bytes and MP4 metadata. Visual inspection is required separately and recorded against final artifact hashes. Raw footage is excluded from commits; its SHA-256 and snapshot anchors remain in evidence. Only this task's target directory is deleted after final verification.

The hero and chain are copied to their established README paths under v0.8.0 so existing image references continue working. Their captions identify the current build.

The takeover recipe uses the existing `patch-format` scenario. The pacing proxy delays only the replacement patch response, keeping the application's failed-member line and replacement work hint visible. It does not alter provider content or prices. F7 shows the actual saved material during this wait and closes before the completed-result menu. `save-failover.py` retains only the private fixture database's MODEL_FAILOVER notice, proving that the displayed replacement happened. No Rust source changes are required.

2026-12-04 verification of the retained takeover recipe: Ctrl+T opens and closes the saved material. The proxy applies a baseline delay to completions and a longer delay to the replacement patch response.

After inspecting all six contact-sheet frames, write a `visual-review.json` receipt with the current media and contact hashes. `verify.py` checks those receipts, six 800 px frames per clip, source grids, real-time excerpt lengths, labelled cut positions, credential scan counts, GIF/MP4 durations and size limits, and every decoded MP4 frame for isolated flashes. It also checks that the hero/chain copies at the established README paths match and README.md is untouched.
