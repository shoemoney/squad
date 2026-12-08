# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "{{MEDIA}}/mcp.mp4"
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
Screenshot {{EVIDENCE}}/mcp/steps/progress.png
Wait+Screen@40s /RESULT COMPLETE/
# moment: result
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/steps/result.png
Sleep 4s
Type@1ms "python3 mcp-contest.py --read-report"
Sleep 200ms
Screenshot {{EVIDENCE}}/mcp/marks/paste-command.png
Sleep 800ms
Enter
Sleep 1s
Screenshot {{EVIDENCE}}/mcp/steps/report.png
Sleep 3500ms
Hide
Type `cp mcp-progress.jsonl job-queue-review.md "{{EVIDENCE}}/mcp/"`
Enter
Sleep 500ms
