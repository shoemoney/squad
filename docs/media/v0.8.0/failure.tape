# Squad v0.8.0 release b99d6bdd. Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# wizard-paid loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/failure.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py failure
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/failure.mp4
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 22
Set LetterSpacing 0
Set Width 1320
Set Height 760
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 200ms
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
Sleep 1s
Type "bad-fixture-key"
Enter
Sleep 100ms
# moment: cause-and-options
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-1/failure/steps/cause-and-options.png
Sleep 1200ms
Type "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
Sleep 1s
Enter
Wait+Screen@20s /3 of 3/
# moment: repair
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-1/failure/steps/repair.png
Sleep 2500ms
