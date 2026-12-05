# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Fresh source and crop: python3 docs/media/v1.0.0/capture.py hero-close
# Camera times target the pinned take; re-anchor close-plan.json after a fresh take if UI timing changes.
# Phone close-up source recipe: real offline app, followed by the native-raster camera in close.py.
# Re-derive the pinned take: python3 docs/media/v1.0.0/close.py hero
# Then: python3 docs/media/v1.0.0/finish.py hero-close
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
Output "{{MEDIA}}/hero-close-source.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1312
Set Height 900
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `REC_PROFILE=hero REC_PACE=0.35 source docs/media/v1.0.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v1.0.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash @peers"
Escape
Show
Sleep 200ms
Screenshot "{{EVIDENCE}}/hero-close/marks/question.png"
Sleep 4s
Enter
Sleep 1s
Ctrl+T
Sleep 1s
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/marks/entry-a.png
Sleep 3s
PageDown
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/marks/entry-b.png
Sleep 3s
Ctrl+T
Ctrl+O
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/marks/vote-wait-start.png
Wait+Screen@30s /ELIMINATED/
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/marks/vote-wait-end.png
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/steps/elimination.png
Sleep 3s
Screenshot {{EVIDENCE}}/hero-close/marks/final-wait-start.png
Wait+Screen@30s /Now what\?/
Screenshot {{EVIDENCE}}/hero-close/marks/final-wait-end.png
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/marks/champion.png
Sleep 200ms
Screenshot {{EVIDENCE}}/hero-close/steps/champion-next-step.png
Sleep 3s
