# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/sessions.mp4"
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
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@40s /Now what\?/
Ctrl+C
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Escape
Type "/sessions"
Enter
Sleep 1s
Show
Sleep 3s
Down
Sleep 2s
Enter
Sleep 4s
