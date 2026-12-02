# Squad v0.8.0 release b99d6bdd. Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# mcp-free loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/mcp.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py mcp
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/mcp.mp4
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 22
Set LetterSpacing 0
Set Width 1320
Set Height 760
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=0.65 source docs/media/v0.8.0/fixture-shell.sh mcp-free`
Enter
Sleep 1s
Type `cp "$REC_REPO/docs/media/v0.8.0/mcp-contest.py" .; clear`
Enter
Sleep 1s
Show
Set TypingSpeed 130ms
Sleep 1500ms
Type "python3 mcp-contest.py --rounds 2"
Enter
Wait+Screen@20s /progress:/
# moment: progress
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-1/mcp/steps/progress.png
Wait+Screen@40s /RESULT COMPLETE/
# moment: result
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-1/mcp/steps/result.png
Sleep 3s
