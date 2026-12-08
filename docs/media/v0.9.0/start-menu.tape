# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/start-menu.mp4"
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
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/start-menu/marks/start.png"
Sleep 6s
Enter
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/start-menu/marks/modes.png"
Sleep 6s
