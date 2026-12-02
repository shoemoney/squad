# Binary: /data/cache/targets/recordings/release/squad sha256 7be64de8fe1b126cb19af6eba3430346e3d891f5018746af7186054713a61ab2
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter sha256 dc61ef91b6917174a2eb5dec93eb8cc9298062802dd0a56deb4caa5534873032; loopback only
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r6.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/media/expert.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 900
Set Padding 44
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
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@30s /Now what\?/
Show
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/steps/guided.png"
Sleep 1800ms
Ctrl+G
Sleep 100ms
Sleep 100ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/steps/expert.png"
Sleep 8s
Type "b"
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/marks/wait-start.png"
Wait+Screen@15s /Continue to admission/
Enter
Wait+Screen@30s /Blow it up tested the plan/
Wait+Screen@15s /Now what\?/
Type "v"
Sleep 400ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/marks/wait-end.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/steps/attack-result.png"
Sleep 8s
Escape
Sleep 200ms
Ctrl+G
Sleep 100ms
Sleep 100ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/marks/guided-restored.png"
Sleep 400ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-6/expert/steps/guided-menu.png"
Sleep 8s
