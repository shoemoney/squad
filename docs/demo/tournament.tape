# Squad tournament demo (README): a six-entrant knockout on the offline fixture.
# Record from the repository root after building:
#   cargo build -p squad-cli --bin squad --example mock_openrouter
#   vhs docs/demo/tournament.tape
# This checkout's debug build against the offline fixture (docs/offline-fixture.md):
# loopback provider, synthetic answers, no network, no key, no spend.

Output docs/media/tournament.gif

Set Shell "bash"
Set FontSize 14
Set Width 1200
Set Height 760
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 40ms
Set Framerate 12
Set WindowBar Colorful

Hide
Type 'export PS1="\$ "; . docs/demo/fixture-shell.sh && clear'
Enter
Sleep 2s
Show

Type "squad"
Enter
Sleep 3s
Type "@all $tournament Propose a service"
Sleep 600ms
Enter
Sleep 12s
Ctrl+C
Sleep 1s
