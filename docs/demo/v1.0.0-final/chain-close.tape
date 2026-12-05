# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Fresh source and crop: python3 docs/media/v1.0.0/capture.py chain-close
# Camera times target the pinned take; re-anchor close-plan.json after a fresh take if UI timing changes.
# Phone close-up source recipe: real offline app, followed by the native-raster camera in close.py.
# Re-derive the pinned take: python3 docs/media/v1.0.0/close.py chain
# Then: python3 docs/media/v1.0.0/finish.py chain-close
# Actual release binary; offline loopback fixture. 80 columns, no speed changes.
Output "{{MEDIA}}/chain-close-source.mp4"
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
Type `REC_PACE=0.18 source docs/media/v1.0.0/fixture-shell.sh wizard-recording-compact; export SQUAD_DAILY_MAX_USD=200`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Show
Screenshot "{{EVIDENCE}}/chain-close/marks/start.png"
Sleep 4s
Enter
Sleep 300ms
Enter
Type "Save a job safely after a worker crash"
Enter
Sleep 300ms
Enter
Wait+Screen@20s /Whole guided path/
Sleep 3s
Enter
Wait+Screen@30s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain-close/marks/plan.png"
Sleep 3s
Enter
Wait+Screen@15s /Run this step/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain-close/marks/attack.png"
Sleep 3s
Enter
Wait+Screen@15s /Run this step/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain-close/marks/patch.png"
Sleep 3s
Enter
Wait+Screen@15s /Run this step/
Sleep 300ms
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain-close/marks/nancy.png"
Sleep 3s
Enter
Wait+Screen@15s /Run this step/
Sleep 300ms
Enter
Wait+Screen@60s /PRD saved:/
Wait+Screen@15s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain-close/marks/saved.png"
Sleep 3s
Enter
Sleep 500ms
Screenshot "{{EVIDENCE}}/chain-close/marks/reader.png"
Sleep 3s
Hide
Ctrl+C
Sleep 300ms
Type `cp *-prd.md "{{EVIDENCE}}/chain-close/saved-report.md"`
Enter
Sleep 300ms
