# Binary: /data/cache/targets/recordings/release/squad sha256 d8b75020133c42693adc6bfb9175d9c5430618a40b66841ba96007a4c0a2296b
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/media/mcp.mp4"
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
Type `REC_PACE=1.3 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type `cp "$REC_REPO/docs/media/v0.8.0/mcp-contest.py" .; clear`
Enter
Sleep 1s
Type "python3 mcp-contest.py --rounds 2"
Show
Sleep 1s
Enter
Wait+Screen@20s /progress:/
# moment: progress
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/mcp/steps/progress.png"
Wait+Screen@40s /RESULT COMPLETE/
# moment: result
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/mcp/steps/result.png"
Sleep 4s
Type@1ms "python3 mcp-contest.py --read-report"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/mcp/marks/paste-command.png"
Sleep 800ms
Enter
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/mcp/steps/report.png"
Sleep 3500ms
Hide
Type `cp mcp-progress.jsonl job-queue-review.md "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/mcp/"`
Enter
Sleep 500ms
