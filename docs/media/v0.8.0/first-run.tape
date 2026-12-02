# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# wizard-paid loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/first-run.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py first-run
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/first-run.mp4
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
Type `source docs/media/v0.8.0/fixture-shell.sh wizard-paid wizard`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Show
# moment: no-key
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/first-run/steps/no-key.png
Sleep 1300ms
Type "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
# moment: free-scan
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/first-run/steps/free-scan.png
Sleep 1300ms
Enter
Wait+Screen@20s /3 of 3/
# moment: picker
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/first-run/steps/picker.png
Sleep 1300ms
Enter
Sleep 2s
Screenshot docs/reports/recordings-evidence/round-2/first-run/steps/room-open.png
Sleep 3s
