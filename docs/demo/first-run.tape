# Squad first-run demo: install, paste one key, press Enter twice, and watch free models debate.
# Do not run this directly: docs/demo/record-first-run.sh prepares the release archive and the
# home directory, records this tape and adds the caption band. The room is the offline fixture
# (docs/offline-fixture.md), scenario `first-run-showcase`: loopback provider, synthetic answers,
# a synthetic key, no network, no spend. The install is the real install.sh, served locally.
#
# Same terminal as the peer-voted tournament clip: FontSize 18, 1200x760, Catppuccin Mocha.

Output first-run-raw.mp4

Set Shell "bash"
Set FontSize 18
Set Width 1200
Set Height 760
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 40ms
Set Framerate 15
Set WindowBar Colorful

Hide
Type 'export PS1="\$ "; . docs/demo/first-run-shell.sh && clear'
Enter
Sleep 2s
Show

# 1. The one-line install from the README, pasted (typed fast) and run.
Sleep 500ms
Set TypingSpeed 6ms
Type "curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash"
Set TypingSpeed 40ms
Sleep 1200ms
Enter
Wait+Screen@30s /To remove it later/
Sleep 5s

# 2. Start squad with no key: the key screen.
Ctrl+L
Sleep 400ms
Type "squad"
Sleep 600ms
Enter
Wait+Screen@20s /paste it here/
Sleep 3500ms

# The key is pasted (typed fast), shown masked.
Set TypingSpeed 4ms
# Two Type lines so the repository never holds a key-shaped string (GitHub push protection flags one).
Type "sk-or-v1-"
Type "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
Set TypingSpeed 40ms
Sleep 2500ms
Enter

# 3. Catalog line, then the model check filling in.
Wait+Screen@30s /Choose models/
Sleep 5s

# 4. The picker, free models ticked; Enter opens the room.
Enter
Wait+Screen@20s /Start here/
Sleep 4500ms

# 5-6. One debate, to its verdict.
Type "@ultra @gemma $debate Is it ever okay to deploy on a Friday? @judge"
Sleep 1s
Enter
Wait+Screen@120s /VERDICT/
Sleep 2300ms
