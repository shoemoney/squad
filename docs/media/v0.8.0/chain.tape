# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# recording-showcase loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/chain.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py chain
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Launch is pre-roll. edit-chain.py cuts three waits between tape screenshots and labels every cut. No acceleration.
Output docs/media/v0.8.0/chain.mp4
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
Sleep 5s
Show
# moment: champion
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/chain/steps/champion.png
Sleep 1s
Type "b"
Sleep 1s
Enter
Sleep 200ms
Wait+Screen@30s /Now what\?/
# moment: findings-remain
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/chain/steps/findings-remain.png
Sleep 1s
Type "p"
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/patch-start.png
Sleep 100ms
Enter
Sleep 200ms
Wait+Screen@30s /Now what\?/
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/patch-end.png
Sleep 1s
Type "n"
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/nancy-start.png
Sleep 100ms
Enter
Sleep 200ms
Wait+Screen@30s /Now what\?/
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/nancy-end.png
Sleep 1s
Type "w"
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/prd-start.png
Sleep 100ms
Enter
Sleep 200ms
Wait+Screen@30s /Now what\?/
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/prd-end.png
# moment: saved-prd
Sleep 200ms
Screenshot docs/reports/recordings-evidence/round-2/chain/steps/saved-prd.png
Sleep 2500ms
