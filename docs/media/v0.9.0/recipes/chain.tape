# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/chain.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 1120
Set LineHeight 1.35
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=0.18 source docs/media/v0.9.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Show
Screenshot "{{EVIDENCE}}/chain/marks/start.png"
Sleep 4s
Enter
Sleep 300ms
Enter
Type "Design a job queue that survives a crash"
Enter
Sleep 300ms
Enter
Wait+Screen@30s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain/marks/plan.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain/marks/attack.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain/marks/patch.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain/marks/nancy.png"
Sleep 5s
Enter
Wait+Screen@15s /Continue to admission/
Sleep 300ms
Enter
Wait+Screen@60s /PRD saved:/
Wait+Screen@15s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain/marks/saved.png"
Sleep 5s
Enter
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain/marks/reader.png"
Sleep 6s
Hide
Ctrl+C
Sleep 300ms
Type `cp *-prd.md "{{EVIDENCE}}/chain/saved-report.md"`
Enter
Sleep 300ms
