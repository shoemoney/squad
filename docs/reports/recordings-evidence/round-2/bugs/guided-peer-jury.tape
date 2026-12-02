# Reproduce guided @peers rejection; run from repository root with VHS.
# Requires the same v0.8.0 release squad and mock_openrouter example as round-2/build.json.
# Uses the recording-showcase offline fixture through fixture-shell.sh; no real credentials.
Output "/tmp/r2-guided-peer-bug.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 840
Set Padding 10
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PACE=1.7 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@15s /Build a plan/
Show
Enter
Sleep 700ms
Enter
Sleep 700ms
Type "Design a job queue that survives a crash @peers"
Enter
Sleep 700ms
Type "1 2 3"
Enter
Sleep 2s
Screenshot docs/reports/recordings-evidence/round-2/bugs/guided-peer-jury.png
Sleep 1s
