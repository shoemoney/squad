# Squad peer-voted tournament demo: five models write, every model scores every other model's
# entry, the lowest is out, the survivors revise from the critiques, until one wins.
# Do not run this directly: docs/demo/record-peer-tournament.sh builds the room, records this
# tape and adds the caption band. The room is the offline fixture (docs/offline-fixture.md),
# scenario `peer-showcase`: loopback provider, synthetic answers, no network, no key, no spend.
#
# One difference from the other tapes: FontSize 18 instead of 14. This mode puts a table of
# scores and critiques on screen and the clip is made for a feed; at 14 pt the numbers are
# unreadable once the clip is scaled to phone width.

Output peer-tournament-raw.mp4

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
Type 'export PS1="\$ "; . docs/demo/peer-tournament-shell.sh && clear'
Enter
Sleep 2s
Show

Type "squad"
Enter
Sleep 2500ms
Type '@all $tournament Pitch a tool that ends "works on my machine". Two sentences. @peers'
Sleep 1500ms
Enter

# Five entries, five ballots per round, four rounds: about 35 seconds.
Wait+Screen@150s /Champion: @fable/
Sleep 2500ms

# Expand the verdict with the palette entry that runs F7 (VHS cannot send function keys).
Ctrl+P
Sleep 700ms
Type "details"
Sleep 900ms
Enter
Sleep 3500ms
PageDown
Sleep 3500ms
PageDown
Sleep 3500ms
PageDown
Sleep 3500ms
PageDown
Sleep 3500ms
PageDown
Sleep 3500ms
PageDown
Sleep 3500ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
PageDown
Sleep 80ms
Sleep 4s
