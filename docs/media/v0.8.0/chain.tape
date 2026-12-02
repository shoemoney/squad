# Binary: /data/cache/targets/recordings/release/squad sha256 7be64de8fe1b126cb19af6eba3430346e3d891f5018746af7186054713a61ab2
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter sha256 dc61ef91b6917174a2eb5dec93eb8cc9298062802dd0a56deb4caa5534873032; loopback only
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r6.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/media/chain.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 1120
Set LineHeight 1.35
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Env REC_BINARY "/data/cache/targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/data/cache/targets/recordings"
Hide
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.8.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@30s /Now what\?/
Show
Type "b"
Wait+Screen@15s /Continue to admission/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/attack-action.png"
Sleep 500ms
Enter
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/attack-wait-start.png"
Wait+Screen@30s /Blow it up tested the plan/
Wait+Screen@15s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/attack-wait-end.png"
Type "v"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/steps/findings.png"
Sleep 10s
Escape
Wait+Screen@15s /Now what\?/
Type "p"
Wait+Screen@15s /Continue to admission/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/patch-action.png"
Sleep 500ms
Enter
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/patch-wait-start.png"
Wait+Screen@30s /Champion patched the plan/
Wait+Screen@15s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/patch-wait-end.png"
Type "v"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/steps/patched-plan.png"
Sleep 10s
Escape
Wait+Screen@15s /Now what\?/
Type "w"
Wait+Screen@15s /Continue to admission/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/prd-action.png"
Sleep 500ms
Enter
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/prd-wait-start.png"
Wait+Screen@30s /PRD saved:/
Wait+Screen@15s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/prd-wait-end.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/saved-prd.png"
Sleep 500ms
Type "v"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/marks/prd-title.png"
Sleep 10s
Ctrl+Y
Wait+Screen@15s /Definition of done/
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/steps/prd-content.png"
Sleep 8s
Hide
Ctrl+C
Sleep 500ms
Type `cp design-a-job-queue-t-1-prd.md "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/chain/saved-report.md"`
Enter
Sleep 500ms
