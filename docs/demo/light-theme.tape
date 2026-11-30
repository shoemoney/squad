# Squad light theme demo (README): SQUAD_THEME=light on a light terminal, a survey and /save.
# Record from the repository root after building:
#   cargo build -p squad-cli --bin squad --example mock_openrouter
#   vhs docs/demo/light-theme.tape
# This checkout's debug build against the offline fixture (docs/offline-fixture.md):
# loopback provider, synthetic answers, no network, no key, no spend.

Output docs/media/light-theme.gif

Set Shell "bash"
Set FontSize 14
Set Width 1200
Set Height 760
Set Padding 10
Set Theme "Catppuccin Latte"
Set TypingSpeed 40ms
Set Framerate 12
Set WindowBar Colorful

Hide
Type 'export PS1="\$ "; export SQUAD_THEME=light; . docs/demo/fixture-shell.sh && clear'
Enter
Sleep 2s
Show

Type "squad"
Enter
Sleep 3s
Type "@all $survey Why test software?"
Sleep 600ms
Enter
Sleep 8s
Type "/save"
Sleep 500ms
Enter
Sleep 3s
Ctrl+C
Sleep 1s
