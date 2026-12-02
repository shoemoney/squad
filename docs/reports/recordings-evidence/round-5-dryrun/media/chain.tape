# Binary: /data/cache/targets/recordings/release/squad sha256 eb1feac8ef5232cfd60f7e5c2c63abea9a6e0f48bc978962d7b228e5456d5d46
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter sha256 af7fc079d9ad382219746bd094b153ea992b81e681880e3d86ac2c390f6e99ca; loopback only
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r5.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/media/chain.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 900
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
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/attack-action.png"
Sleep 500ms
Enter
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/attack-wait-start.png"
Wait+Screen@30s /Blow it up tested the plan/
Wait+Screen@15s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/attack-wait-end.png"
Type "v"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/steps/findings.png"
Sleep 4s
Escape
Wait+Screen@15s /Now what\?/
Type "p"
Wait+Screen@15s /Continue to admission/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/patch-action.png"
Sleep 500ms
Enter
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/patch-wait-start.png"
Wait+Screen@30s /Champion patched the plan/
Wait+Screen@15s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/patch-wait-end.png"
Type "v"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/steps/patched-plan.png"
Sleep 4s
Escape
Wait+Screen@15s /Now what\?/
Type "w"
Wait+Screen@15s /Continue to admission/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/prd-action.png"
Sleep 500ms
Enter
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/prd-wait-start.png"
Wait+Screen@30s /PRD saved:/
Wait+Screen@15s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/prd-wait-end.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/saved-prd.png"
Sleep 500ms
Type "v"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/marks/prd-title.png"
Sleep 4s
Ctrl+Y
Wait+Screen@15s /Definition of done/
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/steps/prd-content.png"
Sleep 3600ms
Hide
Ctrl+C
Sleep 500ms
Type `cp design-a-job-queue-t-1-prd.md "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5-dryrun/chain/saved-report.md"`
Enter
Sleep 500ms
