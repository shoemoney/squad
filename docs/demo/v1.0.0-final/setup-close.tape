# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Fresh source and crop: python3 docs/media/v1.0.0/capture.py setup-close
# Camera times target the pinned take; re-anchor close-plan.json after a fresh take if UI timing changes.
# Phone close-up source recipe: real offline app, followed by the native-raster camera in close.py.
# Re-derive the pinned take: python3 docs/media/v1.0.0/close.py setup
# Then: python3 docs/media/v1.0.0/finish.py setup-close
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
Output "{{MEDIA}}/setup-close-source.mp4"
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
Type `REC_PACE=0.18 source docs/media/v1.0.0/fixture-shell.sh wizard-recording-compact wizard`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Your OpenRouter key/
Show
Screenshot "{{EVIDENCE}}/setup-close/steps/key-screen.png"
Sleep 2s
Type@1ms "fixture-key"
Sleep 500ms
Screenshot "{{EVIDENCE}}/setup-close/steps/masked.png"
Sleep 3s
Enter
Wait+Screen@15s /2 of 3/
Sleep 200ms
Screenshot "{{EVIDENCE}}/setup-close/steps/free-scan.png"
Sleep 3s
Type "f"
Wait+Screen@20s /Choose models/
Sleep 200ms
Screenshot "{{EVIDENCE}}/setup-close/steps/picker.png"
Sleep 3s
Enter
Sleep 3s
Enter
Sleep 3s
