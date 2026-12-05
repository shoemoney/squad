# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "{{MEDIA}}/setup.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1312
Set Height 900
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=0.18 source docs/media/v1.0.0/fixture-shell.sh wizard-recording-compact wizard`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Your OpenRouter key/
Show
Screenshot "{{EVIDENCE}}/setup/steps/key-screen.png"
Sleep 2s
Type@1ms "fixture-key"
Sleep 500ms
Screenshot "{{EVIDENCE}}/setup/steps/masked.png"
Sleep 3s
Enter
Wait+Screen@15s /2 of 3/
Sleep 200ms
Screenshot "{{EVIDENCE}}/setup/steps/free-scan.png"
Sleep 3s
Type "f"
Wait+Screen@20s /Choose models/
Sleep 200ms
Screenshot "{{EVIDENCE}}/setup/steps/picker.png"
Sleep 3s
Enter
Sleep 3s
Enter
Sleep 3s
