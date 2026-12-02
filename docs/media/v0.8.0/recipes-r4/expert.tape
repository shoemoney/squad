# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r4.json. No real credentials.
Output "{{MEDIA}}/expert.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 900
Set Padding 44
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@30s /Now what\?/
Show
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/steps/guided.png
Sleep 800ms
Ctrl+G
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/steps/expert.png
Sleep 1400ms
Type "b"
Wait+Screen@15s /Continue to admission/
Enter
Wait+Screen@30s /Blow it up tested the plan/
Type "v"
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/steps/attack-result.png
Sleep 900ms
Escape
Ctrl+G
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/expert/marks/guided-restored.png
Sleep 2s
