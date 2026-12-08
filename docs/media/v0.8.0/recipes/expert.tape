# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "{{MEDIA}}/expert.mp4"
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
Type `source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Show
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/steps/guided.png
Sleep 3s
Ctrl+G
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/steps/expert.png
Sleep 5s
Ctrl+G
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/steps/guided-restored.png
Sleep 3500ms
