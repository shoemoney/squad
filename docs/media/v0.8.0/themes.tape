# Binary: /data/cache/targets/recordings/release/squad sha256 7be64de8fe1b126cb19af6eba3430346e3d891f5018746af7186054713a61ab2
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter sha256 dc61ef91b6917174a2eb5dec93eb8cc9298062802dd0a56deb4caa5534873032; loopback only
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/media/themes.mp4"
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
Type `REC_PROFILE=themes REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Escape
Type "@all Save a job safely"
Show
Enter
Wait+Screen@30s /A crash loses claimed jobs/
Sleep 1s
Type "/theme"
Enter
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/steps/mocha.png"
Sleep 10s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/marks/nav-one-start.png"
Down@180ms 3
Wait+Screen@10s /> everforest-dark/
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/steps/everforest.png"
Sleep 10s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/marks/nav-two-start.png"
Down@180ms 12
Wait+Screen@10s /> gruvbox-light/
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/steps/light.png"
Sleep 10s
Enter
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/steps/saved-theme.png"
Sleep 4s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-7/themes/steps/kept-theme.png"
Sleep 3s
