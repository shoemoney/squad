# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/setup.mp4"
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
Type `REC_PACE=0.18 source docs/media/v0.9.0/fixture-shell.sh wizard-recording-compact wizard`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Your OpenRouter key/
Show
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/setup/steps/key-screen.png"
Sleep 2s
Type@1ms "fixture-key"
Sleep 500ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/setup/steps/masked.png"
Sleep 6s
Enter
Wait+Screen@15s /2 of 3/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/setup/steps/free-scan.png"
Sleep 6s
Type "f"
Wait+Screen@20s /Choose models/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/setup/steps/picker.png"
Sleep 6s
