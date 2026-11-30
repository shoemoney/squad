# Squad debate demo (README): a three-round judged debate on the offline fixture.
# Record from the repository root after building:
#   cargo build -p squad-cli --bin squad --example mock_openrouter
#   vhs docs/demo/debate.tape
# This checkout's debug build against the offline fixture (docs/offline-fixture.md):
# loopback provider, synthetic answers, no network, no key, no spend.

Output docs/media/debate.gif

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
Type "/set ROUNDS 3"
Sleep 500ms
Enter
Sleep 2s
Escape
Sleep 500ms
Type "@member0 @member1 $debate Compare designs @judge"
Sleep 600ms
Enter
Sleep 14s
Ctrl+C
Sleep 1s
