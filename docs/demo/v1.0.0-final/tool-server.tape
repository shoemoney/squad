# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/tool-server.mp4"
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
Type `source docs/media/v1.0.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v1.0.0/mcp-demo.py"`
Show
Enter
Sleep 8s
