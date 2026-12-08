# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "{{MEDIA}}/chain.mp4"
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
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.8.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Sleep 250ms
Wait+Screen@20s /Now what\?/
Show
Sleep 300ms
Type "b"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "v"
Sleep 1s
Screenshot {{EVIDENCE}}/chain/steps/findings.png
Sleep 2s
Escape
Type "p"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "v"
Sleep 1s
Screenshot {{EVIDENCE}}/chain/steps/patched-plan.png
Sleep 3s
Escape
Type "n"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Type "w"
Sleep 1s
Enter
Sleep 250ms
Wait+Screen@30s /Now what\?/
Sleep 1s
Screenshot {{EVIDENCE}}/chain/cuts/saved-prd.png
Type "v"
Sleep 700ms
Screenshot {{EVIDENCE}}/chain/marks/prd-title.png
Sleep 2200ms
Ctrl+Y
Sleep 2s
Screenshot {{EVIDENCE}}/chain/steps/prd-content.png
Sleep 4s
# Preserve the actual saved PRD for reviewers after the visible story ends.
Hide
Ctrl+C
Sleep 500ms
Type `cp design-a-job-queue-t-1-prd.md "{{EVIDENCE}}/chain/saved-report.md"`
Enter
Sleep 500ms
