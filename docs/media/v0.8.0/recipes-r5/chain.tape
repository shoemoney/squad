# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r5.json. No real credentials.
Output "{{MEDIA}}/chain.mp4"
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
Type `REC_PACE=0.18 source docs/media/v0.8.0/fixture-shell.sh recording-compact`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.8.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@30s /Now what\?/
Show
Sleep 500ms
Screenshot {{EVIDENCE}}/chain/marks/attack-action.png
Type "b"
Screenshot {{EVIDENCE}}/chain/marks/attack-wait-start.png
Wait+Screen@15s /Continue to admission/
Enter
Wait+Screen@30s /Blow it up tested the plan/
Wait+Screen@15s /Now what\?/
Screenshot {{EVIDENCE}}/chain/marks/attack-wait-end.png
Type "v"
Sleep 200ms
Screenshot {{EVIDENCE}}/chain/steps/findings.png
Sleep 4s
Escape
Wait+Screen@15s /Now what\?/
Sleep 500ms
Screenshot {{EVIDENCE}}/chain/marks/patch-action.png
Type "p"
Screenshot {{EVIDENCE}}/chain/marks/patch-wait-start.png
Wait+Screen@15s /Continue to admission/
Enter
Wait+Screen@30s /Champion patched the plan/
Wait+Screen@15s /Now what\?/
Screenshot {{EVIDENCE}}/chain/marks/patch-wait-end.png
Type "v"
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/chain/steps/patched-plan.png
Sleep 4s
Escape
Wait+Screen@15s /Now what\?/
Sleep 500ms
Screenshot {{EVIDENCE}}/chain/marks/prd-action.png
Type "w"
Screenshot {{EVIDENCE}}/chain/marks/prd-wait-start.png
Wait+Screen@15s /Continue to admission/
Enter
Wait+Screen@30s /PRD saved:/
Wait+Screen@15s /Now what\?/
Screenshot {{EVIDENCE}}/chain/marks/prd-wait-end.png
Sleep 200ms
Screenshot {{EVIDENCE}}/chain/marks/saved-prd.png
Sleep 1s
Type "v"
Sleep 300ms
Sleep 200ms
Screenshot {{EVIDENCE}}/chain/marks/prd-title.png
Sleep 4s
Ctrl+Y
Sleep 1s
Sleep 200ms
Screenshot {{EVIDENCE}}/chain/steps/prd-content.png
Sleep 3400ms
Hide
Ctrl+C
Sleep 500ms
Type `cp design-a-job-queue-t-1-prd.md "{{EVIDENCE}}/chain/saved-report.md"`
Enter
Sleep 500ms
