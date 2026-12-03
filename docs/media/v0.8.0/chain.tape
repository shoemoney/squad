# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/chain.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1312
Set Height 1120
Set LineHeight 1.35
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms
Set Framerate 10
Set WindowBar Colorful
Env REC_BINARY "/home/shoemoney/squad-targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/home/shoemoney/squad-targets/recordings"
Hide
Type `REC_PACE=0.18 source docs/media/v0.9.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Show
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/start.png"
Sleep 4s
Enter
Sleep 300ms
Enter
Type "Design a job queue that survives a crash"
Enter
Sleep 300ms
Enter
Wait+Screen@30s /Now what\?/
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/plan.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/attack.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/patch.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/nancy.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@60s /PRD saved:/
Wait+Screen@15s /Now what\?/
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/saved.png"
Sleep 5s
Enter
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/marks/reader.png"
Sleep 6s
Hide
Ctrl+C
Sleep 300ms
Type `cp *-prd.md "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/chain/saved-report.md"`
Enter
Sleep 300ms
