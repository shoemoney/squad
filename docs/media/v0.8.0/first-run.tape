# Binary: /data/cache/targets/recordings/release/squad sha256 cf29e82d525b7cc3469e78400ddbc2c1dbf6a2685779e1559b85cdfa1f46cb1a
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3/media/first-run.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 840
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Env REC_BINARY "/data/cache/targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/data/cache/targets/recordings"
Hide
Type `source docs/media/v0.8.0/fixture-shell.sh wizard-paid wizard`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Show
# moment: no-key
Sleep 200ms
# No-key stage is included in the contact sheet.
Sleep 1500ms
Type "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
# moment: free-scan
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3/first-run/steps/free-scan.png"
Sleep 2700ms
Enter
Wait+Screen@20s /Choose models/
# moment: picker
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3/first-run/steps/picker.png"
Sleep 4s
Enter
Wait+Screen@30s /Build a plan/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3/first-run/steps/room-open.png"
Sleep 2s
