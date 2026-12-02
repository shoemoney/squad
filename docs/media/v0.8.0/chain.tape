# Squad v0.8.0 release current integration merge (see round-2/build.json). Run from repository root.
# Requires /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Built once with CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# recording-showcase loopback offline fixture; pace-fixture.py delays replies without rewriting them.
# vhs docs/media/v0.8.0/chain.tape; /usr/bin/python3 docs/media/v0.8.0/evidence.py chain
# evidence.py adds the persistent fixture/version caption, encodes GIF and generates evidence.
# Champion is pre-roll. All visible workflow steps run at original speed.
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
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Sleep 250ms
Wait+Screen@20s /Now what\?/
Show
Sleep 1s
Type "b"
Sleep 1100ms
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "v"
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/steps/findings.png
Sleep 1s
Escape
Type "p"
Sleep 1100ms
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "v"
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/steps/patched-plan.png
Sleep 1s
Escape
Type "n"
Sleep 1100ms
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "w"
Sleep 1100ms
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/cuts/saved-prd.png
Type "v"
Sleep 1s
PageDown
Sleep 1s
PageDown 8
Sleep 1s
Screenshot docs/reports/recordings-evidence/round-2/chain/steps/prd-content.png
Sleep 3s
# Preserve the actual saved PRD for reviewers after the visible story ends.
Hide
Ctrl+C
Sleep 500ms
Type `cp design-a-job-queue-t-1-prd.md "$REC_REPO/docs/reports/recordings-evidence/round-2/chain/saved-report.md"`
Enter
Sleep 500ms
