# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r4.json. No real credentials.
Output "{{MEDIA}}/hero.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1320
Set Height 900
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PROFILE=hero REC_PACE=0.35 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.8.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash @peers"
Escape
Show
Sleep 700ms
Enter
Sleep 1s
Ctrl+T
Sleep 1s
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/marks/entry-a.png
Sleep 2s
PageDown
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/marks/entry-b.png
Sleep 2s
Ctrl+T
Ctrl+O
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/marks/vote-wait-start.png
Wait+Screen@30s /ELIMINATED/
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/marks/vote-wait-end.png
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/steps/elimination.png
Sleep 2s
Screenshot {{EVIDENCE}}/hero/marks/final-wait-start.png
Wait+Screen@30s /Now what\?/
Screenshot {{EVIDENCE}}/hero/marks/final-wait-end.png
Sleep 200ms
Type "v"
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/steps/entry-and-scores.png
Sleep 4s
Escape
Up@30ms 8
Sleep 200ms
Screenshot {{EVIDENCE}}/hero/marks/champion.png
Sleep 2s
Screenshot {{EVIDENCE}}/hero/steps/champion-next-step.png
Sleep 3s
