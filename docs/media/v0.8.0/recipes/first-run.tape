# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "{{MEDIA}}/first-run.mp4"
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
Type `source docs/media/v0.8.0/fixture-shell.sh wizard-paid wizard`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Show
# moment: no-key
Sleep 200ms
# No-key stage is included in the contact sheet.
Sleep 1500ms
Type "fixture-key"
Enter
Wait+Screen@15s /2 of 3/
# moment: free-scan
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/steps/free-scan.png
Sleep 2700ms
Enter
Wait+Screen@20s /Choose models/
# moment: picker
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/steps/picker.png
Sleep 4s
Enter
Wait+Screen@30s /Build a plan/
Sleep 200ms
Screenshot {{EVIDENCE}}/first-run/steps/room-open.png
Sleep 2s
