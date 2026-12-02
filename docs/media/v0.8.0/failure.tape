# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# wizard-paid loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/failure.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py failure
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/failure.mp4
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 840
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 1ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `source docs/media/v0.8.0/fixture-shell.sh wizard-paid wizard`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Type@1ms "bad-fixture-key"
Show
Sleep 1s
Enter
Wait+Screen@15s /Key rejected/
# moment: cause-and-options
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/failure/steps/cause-and-options.png
Sleep 1200ms
Type@1ms "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
Sleep 1s
Enter
Wait+Screen@20s /3 of 3/
# moment: repair
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/failure/steps/repair.png
Sleep 4s
