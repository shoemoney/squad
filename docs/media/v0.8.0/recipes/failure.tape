# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "{{MEDIA}}/failure.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 840
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 1ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `source docs/media/v0.8.0/fixture-shell.sh wizard-paid wizard`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Type@1ms "bad-fixture-key"
Show
Sleep 1s
Enter
Wait+Screen@15s /Key rejected/
# moment: cause-and-options
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/steps/cause-and-options.png
Sleep 4s
Type@1ms "fixture-key"
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/marks/paste.png
Sleep 1200ms
Enter
Wait+Screen@15s /2 of 3/
Sleep 3s
Enter
Wait+Screen@20s /Choose models/
# moment: repair
Sleep 200ms
Screenshot {{EVIDENCE}}/failure/steps/repair.png
Sleep 4s
