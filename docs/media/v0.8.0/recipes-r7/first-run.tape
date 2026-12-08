# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "{{MEDIA}}/first-run.mp4"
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
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh wizard-recording-compact wizard`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Your OpenRouter key/
Show
Screenshot {{EVIDENCE}}/first-run/steps/key-screen.png
Sleep 2s
Type@1ms "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/steps/free-scan.png
Sleep 10s
Type "f"
Wait+Screen@20s /Choose models/
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/steps/picker.png
Sleep 10s
Down@120ms 2
Space
Down
Space
Down
Space
Down
Space
Down
Space
Sleep 300ms
Enter
Wait+Screen@30s /Build a plan/
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/marks/room-open.png
Sleep 300ms
Escape
Type@35ms "@all Save a job safely: compare storage"
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/marks/question.png
Sleep 2s
Enter
Wait+Screen@20s /Memory queue/
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/steps/first-answer.png
Sleep 10s
