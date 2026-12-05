# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/help.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1312
Set Height 1120
Set LineHeight 1.35
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=0.18 source docs/media/v1.0.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v1.0.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
# reader-driver maps Ctrl+L to F1; VHS has no native function-key command.
Ctrl+L
Sleep 1s
Show
Sleep 3s
Type "g"
Sleep 3s
PageDown
Sleep 3s
