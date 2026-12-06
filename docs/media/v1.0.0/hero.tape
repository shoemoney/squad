# Hero, LIVE: real OpenRouter, three free models (picked for speed), $0. Fresh sandbox, roster given by env.
# Run from the repo root: vhs docs/media/v1.0.0/hero.tape
Output "docs/media/v1.0.0/.raw/hero.mp4"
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
Type `export REC_SANDBOX=/tmp/sq-demo-hero; source docs/media/v1.0.0/rec-shell.sh; export SQUAD_PING=off SQUAD_MODEL_SUPER=nvidia/nemotron-3.5-super-vl:free SQUAD_MODEL_LIGHTNING=nvidia/nemotron-3.5-lightning:free SQUAD_MODEL_PARTICLE=particle-ai/particle-1:free`
Enter
Sleep 1s
Show
Type "squad"
Enter
Wait+Screen@60s /Start here/
Sleep 2s
Escape
Sleep 1s
Type "$tournament Design a job queue that survives a crash"
Sleep 1s
Enter
Sleep 5s
Enter
Wait+Screen@900s /Now what\?/
Sleep 4s
