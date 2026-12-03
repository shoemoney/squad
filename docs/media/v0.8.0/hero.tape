# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/hero.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1312
Set Height 900
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Env REC_BINARY "/home/shoemoney/squad-targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/home/shoemoney/squad-targets/recordings"
Hide
Type `REC_PROFILE=hero REC_PACE=0.35 source docs/media/v0.9.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.8.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash @peers"
Escape
Show
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/question.png"
Sleep 4s
Enter
Sleep 1s
Ctrl+T
Sleep 1s
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/entry-a.png"
Sleep 10s
PageDown
Sleep 200ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/entry-b.png"
Sleep 10s
Ctrl+T
Ctrl+O
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/vote-wait-start.png"
Wait+Screen@30s /ELIMINATED/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/vote-wait-end.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/steps/elimination.png"
Sleep 10s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/final-wait-start.png"
Wait+Screen@30s /Now what\?/
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/final-wait-end.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/marks/champion.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/hero/steps/champion-next-step.png"
Sleep 10s
