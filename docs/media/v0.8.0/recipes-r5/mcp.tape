# Progress display: first three distinct stage notifications; full JSONL retained.
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r5.json. No real credentials.
Output "{{MEDIA}}/mcp.mp4"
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
Screenshot {{EVIDENCE}}/mcp/steps/progress.png
Sleep 4s
Wait+Screen@20s /progress: (Round started: Round 2|Stage started: Attack 2)/
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/marks/progress-complete.png
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/marks/wait-start.png
Wait+Screen@40s /RESULT COMPLETE/
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/marks/wait-end.png
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/steps/result.png
Sleep 5300ms
Type@1ms "python3 mcp-contest.py --read-report"
Sleep 300ms
Enter
Sleep 500ms
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/steps/report.png
Sleep 3600ms
Hide
Type `cp mcp-progress.jsonl job-queue-review.md "{{EVIDENCE}}/mcp/"`
Enter
Sleep 500ms
