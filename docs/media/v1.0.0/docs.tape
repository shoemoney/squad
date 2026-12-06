# doctor.png and help.png. Offline commands plus the in-app help screen; no provider request. $0.
# Needs the free sandbox config from setup.tape: copy its .env into /tmp/sq-demo-ui/home/.config/squad/.env first.
# Run from the repo root: vhs docs/media/v1.0.0/docs.tape
Output "docs/media/v1.0.0/.raw/docs.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 18
Set Width 1386
Set Height 826
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 40ms
Set Framerate 10
Hide
Type `export REC_SANDBOX=/tmp/sq-demo-ui REC_KEEP=1; source docs/media/v1.0.0/rec-shell.sh; export SQUAD_PING=off`
Enter
Sleep 1s
Show
Type "squad doctor | head -27"
Sleep 500ms
Enter
Sleep 4s
Sleep 1s
Screenshot "docs/media/v1.0.0/doctor.png"
Sleep 1s
Type "clear"
Enter
Type "squad --no-ping"
Enter
Sleep 4s
Escape
Sleep 1s
Type "/help"
Sleep 500ms
Enter
Sleep 2s
Screenshot "docs/media/v1.0.0/help.png"
Sleep 1s
