# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# recording-showcase loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/guided-start.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py guided-start
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/guided-start.mp4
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
Type `REC_PACE=1.7 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@15s /Build a plan/
Show
# moment: start
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/guided-start/steps/start.png
Sleep 1500ms
Enter
Sleep 1s
Enter
Sleep 1s
Type "Design a job queue that survives a crash"
Enter
Sleep 1s
Type "1 2 3"
# moment: participants
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/guided-start/steps/participants.png
Sleep 1500ms
Enter
Sleep 2100ms
# moment: contest-started
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/guided-start/steps/contest-started.png
Sleep 2s
