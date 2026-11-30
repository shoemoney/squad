# Squad help demo (README): /help opens searchable help; / filters topics, commands and keys.
# Record from the repository root after building:
#   cargo build -p squad-cli --bin squad --example mock_openrouter
#   vhs docs/demo/help-search.tape
# This checkout's debug build against the offline fixture (docs/offline-fixture.md):
# loopback provider, synthetic answers, no network, no key, no spend.

Output docs/media/help-search.gif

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
Type "/help"
Sleep 600ms
Enter
Sleep 2500ms
Type "/"
Sleep 800ms
Type "Ctrl+J"
Sleep 3s
Escape
Sleep 1s
Type "/help"
Sleep 600ms
Enter
Sleep 2s
Type "/"
Sleep 600ms
Type "export"
Sleep 3s
Escape
Sleep 1s
Ctrl+C
Sleep 1s
