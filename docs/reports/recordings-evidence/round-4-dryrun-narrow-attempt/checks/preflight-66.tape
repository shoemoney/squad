# Real candidate room preflight; loopback recording-compact fixture only.
# Binary: /data/cache/targets/recordings/release/squad
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/checks/preflight-66-raw.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 31
Set LetterSpacing 0
Set WindowBar Colorful
Set Width 1320
Set Height 1120
Set Padding 48
Set Theme "Catppuccin Mocha"
Set Framerate 10
Set TypingSpeed 1ms
Env REC_BINARY "/data/cache/targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/data/cache/targets/recordings"
Hide
Type `source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan|Terminal too small/
Show
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-4-dryrun/checks/preflight-66.png"
Sleep 2s
