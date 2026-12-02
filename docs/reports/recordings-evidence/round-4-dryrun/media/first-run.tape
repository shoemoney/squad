# Binary: /data/cache/targets/recordings/release/squad sha256 145a21f11ed6c748df9b6475c6fcb5e03b7844561bd3996b8623e2db855cb4a5
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r4.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/media/first-run.mp4"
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
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh wizard-recording-compact wizard`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Your OpenRouter key/
Show
Sleep 700ms
Type@1ms "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/first-run/steps/free-scan.png"
Sleep 2s
Type "f"
Wait+Screen@20s /Choose models/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/first-run/steps/picker.png"
Sleep 4s
Enter
Wait+Screen@30s /Build a plan/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/first-run/marks/room-open.png"
Sleep 300ms
Escape
Type@35ms "@ernie Save a job safely"
Enter
Wait+Screen@20s /LedgerQueue/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/first-run/steps/first-answer.png"
Sleep 4s
