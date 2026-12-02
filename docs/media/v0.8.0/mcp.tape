# Binary: /data/cache/targets/recordings/release/squad sha256 004dfde50b021abbbfb65d6599b863fb5c2241b97a5b00bc3a45694938945036
# Fixture: /data/cache/targets/recordings/release/examples/mock_openrouter sha256 b281f191cde6ea3edd64d7f655d63685ce149f41d3fd178c7f1559356acfda5e; loopback only
# Progress display: first three distinct stage notifications; full JSONL retained.
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r5.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/media/mcp.mp4"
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
Type `REC_PACE=1.3 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `cp "$REC_REPO/docs/media/v0.8.0/mcp-contest-r5.py" mcp-contest.py; clear`
Enter
Sleep 500ms
Type "python3 mcp-contest.py --rounds 2"
Show
Sleep 700ms
Enter
Wait+Screen@20s /progress:/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/steps/progress.png"
Sleep 4s
Wait+Screen@20s /progress: (Round started: Round 2|Stage started: Attack 2)/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/marks/progress-complete.png"
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/marks/wait-start.png"
Wait+Screen@40s /RESULT COMPLETE/
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/marks/wait-end.png"
Sleep 300ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/steps/result.png"
Sleep 5300ms
Type@1ms "python3 mcp-contest.py --read-report"
Sleep 300ms
Enter
Sleep 500ms
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/steps/report.png"
Sleep 3600ms
Hide
Type `cp mcp-progress.jsonl job-queue-review.md "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-5/mcp/"`
Enter
Sleep 500ms
