# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r5.json. No real credentials.
Output "{{MEDIA}}/failure.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 900
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 1ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=2.2 source docs/media/v0.8.0/fixture-shell.sh wizard-free wizard`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Your OpenRouter key/
Type@1ms "bad-fixture-key"
Show
Sleep 600ms
Enter
Wait+Screen@15s /Key rejected/
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/steps/cause-and-options.png
Sleep 4s
Type@1ms "fixture-key"
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/marks/paste.png
Sleep 500ms
Enter
Wait+Screen@15s /2 of 3/
Sleep 200ms
Type "f"
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/marks/wait-start.png
Wait+Screen@20s /Choose models/
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/marks/wait-end.png
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/steps/repair.png
Sleep 3400ms
