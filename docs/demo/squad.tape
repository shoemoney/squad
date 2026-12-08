# Squad hero demo (README). Record from the repository root with:
#   cargo build -p squad-cli --bin squad --example mock_openrouter
#   vhs docs/demo/squad.tape
# Runs this checkout's debug build against the offline fixture (docs/offline-fixture.md):
# loopback provider, synthetic answers, no network, no key, no spend.
# Journey: version and doctor, ask the room, run a judged debate, /save, /export room,
# quit, list the files, then `squad -r` to resume the same session.

Output docs/media/squad-demo.gif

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

Type "squad --version"
Enter
Sleep 1s
Type "squad doctor | tail -2"
Enter
Sleep 2500ms

Type "clear; squad"
Enter
Sleep 3s

# 1. Ask the whole room
Type "@all In one sentence: what is the most underrated Unix command?"
Sleep 600ms
Enter
Sleep 4s

# 2. A judged contest
Type "@member0 @member1 $debate Compare designs @judge"
Sleep 600ms
Enter
Sleep 8s

# 3. Save the answer, export the transcript
Type "/save"
Sleep 400ms
Enter
Sleep 3s
Type "/export room"
Sleep 400ms
Enter
Sleep 2s
Enter
Sleep 3s

# 4. Quit, look at the files, resume the same session
Ctrl+C
Sleep 2500ms
Type "ls"
Enter
Sleep 1500ms
Type "squad -r"
Enter
Sleep 5s
Ctrl+C
Sleep 2s
