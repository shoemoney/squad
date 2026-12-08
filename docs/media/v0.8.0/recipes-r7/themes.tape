# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "{{MEDIA}}/themes.mp4"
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
Type `REC_PROFILE=themes REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Escape
Type "@all Save a job safely"
Show
Enter
Wait+Screen@30s /A crash loses claimed jobs/
Sleep 1s
Type "/theme"
Enter
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/themes/steps/mocha.png
Sleep 10s
Screenshot {{EVIDENCE}}/themes/marks/nav-one-start.png
Down@180ms 3
Wait+Screen@10s /> everforest-dark/
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/themes/steps/everforest.png
Sleep 10s
Screenshot {{EVIDENCE}}/themes/marks/nav-two-start.png
Down@180ms 12
Wait+Screen@10s /> gruvbox-light/
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/themes/steps/light.png
Sleep 10s
Enter
Sleep 200ms
Sleep 200ms
Screenshot {{EVIDENCE}}/themes/steps/saved-theme.png
Sleep 4s
Screenshot {{EVIDENCE}}/themes/steps/kept-theme.png
Sleep 3s
