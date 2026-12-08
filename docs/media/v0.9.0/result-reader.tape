# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/result-reader.mp4"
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
Type `REC_PACE=0.18 source docs/media/v0.9.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Type "v"
Sleep 500ms
Show
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/result-reader/marks/title.png"
Sleep 6s
PageDown
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/result-reader/marks/content.png"
Sleep 6s
