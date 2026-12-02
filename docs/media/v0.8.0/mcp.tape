# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# recording-showcase loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/mcp.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py mcp
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/mcp.mp4
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 840
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=0.65 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type `cp "$REC_REPO/docs/media/v0.8.0/mcp-contest.py" .; clear`
Enter
Sleep 1s
Type "python3 mcp-contest.py --rounds 2"
Show
Sleep 1s
Enter
Wait+Screen@20s /progress:/
# moment: progress
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/mcp/steps/progress.png
Wait+Screen@40s /RESULT COMPLETE/
# moment: result
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/mcp/steps/result.png
Sleep 2s
Type "head -9 job-queue-review.md | fold -sw 80"
Enter
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/mcp/steps/report.png
Sleep 3s
