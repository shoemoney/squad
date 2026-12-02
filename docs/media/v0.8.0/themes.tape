# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# recording-showcase loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/themes.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py themes
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/themes.mp4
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
Type `source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@20s /Now what\?/
Ctrl+G
Type "q"
Sleep 500ms
Show
Sleep 1s
Type "/theme"
Enter
# moment: mocha
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/themes/steps/mocha.png
Sleep 1300ms
Down
Sleep 1300ms
Down
# moment: dracula
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/themes/steps/dracula.png
Sleep 1300ms
Down
Sleep 1300ms
Down
Sleep 1300ms
# Also show a light palette, then keep GitHub Dark.
Down 11
Sleep 1300ms
Up 11
Enter
Sleep 300ms
# moment: kept-theme
Screenshot docs/reports/recordings-evidence/round-2/themes/steps/kept-theme.png
Sleep 3s
