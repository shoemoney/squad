# Squad command palette demo (README): Ctrl+P, search by action name and by key.
# Record from the repository root after building:
#   cargo build -p squad-cli --bin squad --example mock_openrouter
#   vhs docs/demo/palette.tape
# This checkout's debug build against the offline fixture (docs/offline-fixture.md):
# loopback provider, synthetic answers, no network, no key, no spend.

Output docs/media/palette.gif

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
Ctrl+P
Sleep 2500ms
Type "save"
Sleep 2500ms
Escape
Sleep 800ms
Ctrl+P
Sleep 1s
Type "export"
Sleep 2500ms
Down
Sleep 1500ms
Escape
Sleep 800ms
Ctrl+P
Sleep 1s
Type "repaint"
Sleep 3s
Escape
Sleep 1s
Ctrl+C
Sleep 1s
