# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# recording-showcase loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/hero.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py hero
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. No cuts or acceleration inside the story.
Output docs/media/v0.8.0/hero.mp4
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
Show
Sleep 1s
Enter
Sleep 700ms
Enter
Sleep 700ms
Type "@all $tournament Design a job queue that survives a crash @peers"
Escape
Enter
Wait+Screen@15s /PEER VOTING/
# moment: peer-vote
Sleep 200ms

Wait+Screen@15s /ELIMINATED/
Sleep 300ms
# moment: elimination
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/hero/steps/elimination.png
Wait+Screen@15s /Now what\?/
Type "v"
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/hero/steps/entry-and-scores.png
Sleep 2s
Escape
Up@70ms 8
# moment: champion-next-step
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/hero/steps/champion-next-step.png
Sleep 4s
