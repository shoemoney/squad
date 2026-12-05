# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "{{MEDIA}}/result-reader.mp4"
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
Type `source docs/media/v1.0.0/fixture-shell.sh happy; export SQUAD_DAILY_MAX_USD=200`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Type "@all $readback The service retains records. The operator deletes backups. The client retries requests."
Escape
Enter
Wait+Screen@30s /READ IT BACK/
Type "1a 2a 3a"
Enter
Wait+Screen@30s /Now what\?/
Type "v"
Sleep 1s
Show
Screenshot "{{EVIDENCE}}/result-reader/marks/title.png"
Sleep 4s
PageDown
Sleep 1s
Screenshot "{{EVIDENCE}}/result-reader/marks/content.png"
Sleep 4s
PageDown
Sleep 3s
