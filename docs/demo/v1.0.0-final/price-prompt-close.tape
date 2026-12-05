# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Fresh source and crop: python3 docs/media/v1.0.0/capture.py price-prompt-close
# Camera times target the pinned take; re-anchor close-plan.json after a fresh take if UI timing changes.
# Phone close-up source recipe: real offline app, followed by the native-raster camera in close.py.
# Re-derive the pinned take: python3 docs/media/v1.0.0/close.py price-prompt
# Then: python3 docs/media/v1.0.0/finish.py price-prompt-close
# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/price-prompt-close-source.mp4"
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 26
Set LetterSpacing 0
Set Width 1312
Set Height 1120
Set LineHeight 1.35
Set Padding 40
Set Theme "Catppuccin Mocha"
Set TypingSpeed 35ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `source docs/media/v1.0.0/fixture-shell.sh wizard-recording-compact; export SQUAD_DEBATE_CONFIRM_USD=100 SQUAD_DAILY_MAX_USD=0.5`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Enter
Sleep 300ms
Enter
Type "Save a job safely after a worker crash"
Enter
Sleep 300ms
Enter
Wait+Screen@20s /Whole guided path/
Show
Screenshot "{{EVIDENCE}}/price-prompt-close/marks/inside-limit.png"
Sleep 4s
Enter
Wait+Screen@30s /Now what\?/
Sleep 2s
Type "b"
Wait+Screen@20s /Likely/
Sleep 1s
Screenshot "{{EVIDENCE}}/price-prompt-close/marks/capped-quote.png"
Sleep 5s
