# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/command-line.mp4"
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
Type `source docs/media/v1.0.0/fixture-shell.sh recording-compact; export OPENROUTER_API_KEY=$(printf '%s%s%s' sk -or- offline-fixture)`
Enter
Sleep 1s
Show
Type "squad --version"
Enter
Sleep 2s
Type "squad doctor"
Enter
Sleep 3s
Type "squad modes"
Enter
Sleep 4s
