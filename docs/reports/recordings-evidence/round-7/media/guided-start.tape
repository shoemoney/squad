# Binary: /data/cache/targets/recordings/release/squad sha256 7be64de8fe1b126cb19af6eba3430346e3d891f5018746af7186054713a61ab2
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter sha256 dc61ef91b6917174a2eb5dec93eb8cc9298062802dd0a56deb4caa5534873032; loopback only
# Six-second fixture waits keep the real score rows stable; removed waits are labelled.
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/media/guided-start.mp4"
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
Type `REC_PACE=6.0 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Show
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/steps/start.png"
Sleep 10s
Enter
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/marks/tournament.png"
Sleep 10s
Enter
Sleep 200ms
Type@35ms "Design a job queue that survives a crash"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/marks/question.png"
Sleep 10s
Enter
Sleep 400ms
Type "1 2 3"
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/steps/participants.png"
Sleep 10s
Enter
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/marks/wait-start.png"
Wait+Screen@30s /ELIMINATED/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/steps/scores.png"
Sleep 7s
Wait+Screen@30s /Now what\?/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/marks/wait-end.png"
Type "v"
Sleep 300ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/guided-start/steps/first-result.png"
Sleep 10s
