# saved.png: the saved result document in the reader, from the free run recorded by hero.tape (same sandbox).
# Run from the repo root right after hero.tape: vhs docs/media/v1.0.0/saved.tape
Output "docs/media/v1.0.0/.raw/saved.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 18
Set Width 1386
Set Height 826
Set Padding 20
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Hide
Type `export REC_SANDBOX=/tmp/sq-demo-hero REC_KEEP=1; source docs/media/v1.0.0/rec-shell.sh; export SQUAD_PING=off SQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free SQUAD_MODEL_LIGHTNING=nvidia/nemotron-3.5-lightning:free SQUAD_MODEL_PARTICLE=particle-ai/particle-1:free`
Enter
Sleep 1s
Show
Type "squad -r"
Enter
Sleep 6s
Type "v"
Sleep 3s
Screenshot "docs/media/v1.0.0/saved.png"
