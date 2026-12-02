# Binary: /data/cache/targets/recordings/release/squad sha256 b922db5118f0ddb8cf615a8b2a0c3b3d0272f8852cfd193f1be91545790b5a63
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r4.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/media/guided-start.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 32
Set LetterSpacing 0
Set Width 1320
Set Height 1120
Set Padding 48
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
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Show
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/guided-start/steps/start.png"
Sleep 800ms
Enter
Sleep 400ms
Enter
Sleep 400ms
Type@35ms "Design a job queue that survives a crash"
Enter
Sleep 400ms
Type "1 2 3"
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/guided-start/steps/participants.png"
Sleep 2500ms
Enter
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/guided-start/marks/wait-start.png"
Wait+Screen@30s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/guided-start/marks/wait-end.png"
Type "v"
Sleep 300ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/guided-start/steps/first-result.png"
Sleep 5s
