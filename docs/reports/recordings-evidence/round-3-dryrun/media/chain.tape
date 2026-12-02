# Binary: /data/cache/targets/recordings/release/squad sha256 d8b75020133c42693adc6bfb9175d9c5430618a40b66841ba96007a4c0a2296b
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/media/chain.mp4"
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
Env REC_BINARY "/data/cache/targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/data/cache/targets/recordings"
Hide
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.8.0/reader-driver.py" squad`
Enter
Sleep 2s
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Sleep 250ms
Wait+Screen@20s /Now what\?/
Show
Sleep 300ms
Type "b"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "v"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/chain/steps/findings.png"
Sleep 2s
Escape
Type "p"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "v"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/chain/steps/patched-plan.png"
Sleep 3s
Escape
Type "n"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "w"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/chain/cuts/saved-prd.png"
Type "v"
Sleep 700ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/chain/marks/prd-title.png"
Sleep 2200ms
Ctrl+Y
Sleep 2s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/chain/steps/prd-content.png"
Sleep 4s
# Preserve the actual saved PRD for reviewers after the visible story ends.
Hide
Ctrl+C
Sleep 500ms
Type `cp design-a-job-queue-t-1-prd.md "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/chain/saved-report.md"`
Enter
Sleep 500ms
