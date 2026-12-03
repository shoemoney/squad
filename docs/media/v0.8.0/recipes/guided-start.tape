# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "{{MEDIA}}/guided-start.mp4"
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
Type `REC_PACE=1.7 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@15s /Build a plan/
Show
# moment: start
Sleep 200ms
Screenshot {{EVIDENCE}}/guided-start/steps/start.png
Sleep 1500ms
Enter
Sleep 1s
Enter
Sleep 1s
Type@1ms "Design a job queue that survives a crash"
Sleep 1s
Screenshot {{EVIDENCE}}/guided-start/marks/paste.png
Sleep 300ms
Enter
Sleep 1s
Type "1 2 3"
# moment: participants
Sleep 200ms
Screenshot {{EVIDENCE}}/guided-start/steps/participants.png
Sleep 1500ms
Enter
Sleep 700ms
Screenshot {{EVIDENCE}}/guided-start/marks/wait-start.png
Wait+Screen@40s /Now what\?/
Screenshot {{EVIDENCE}}/guided-start/marks/wait-end.png
Sleep 500ms
Type "v"
Sleep 700ms
Screenshot {{EVIDENCE}}/guided-start/steps/first-result.png
Sleep 4s
