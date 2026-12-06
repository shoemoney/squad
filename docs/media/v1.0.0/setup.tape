# Guided setup, LIVE (real OpenRouter, free models, $0). Key is pre-saved to the sandbox env file and
# shows only as masked dots. Run from the repo root: vhs docs/media/v1.0.0/setup.tape
# Raw capture is real time; post.py cuts the scan wait and burns a measured TIME CUT label.
Output "docs/media/v1.0.0/.raw/setup.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 18
Set Width 1386
Set Height 826
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 60ms
Set Framerate 10
Hide
Type "source docs/media/v1.0.0/rec-shell.sh; unset SQUAD_DAILY_MAX_USD"
Enter
Sleep 1s
Show
Type "squad setup"
Enter
Sleep 4s
Enter
Sleep 4s
Type "f"
Wait+Screen@120s /Choose models/
Sleep 3s
Down 4
Sleep 1s
Type " "
Sleep 3s
Enter
Sleep 8s
