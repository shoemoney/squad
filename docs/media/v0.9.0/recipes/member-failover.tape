# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "{{MEDIA}}/member-failover.mp4"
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
Type `REC_PACE=0.8 source docs/media/v0.9.0/fixture-shell.sh patch-format`
Enter
Sleep 1s
Type "squad"
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Type "b"
Wait+Screen@15s /Continue to admission/
Enter
Wait+Screen@40s /Now what\?/
Type "p"
Wait+Screen@15s /Continue to admission/
Sleep 500ms
Show
Screenshot "{{EVIDENCE}}/member-failover/marks/cost.png"
Sleep 5s
Enter
Wait+Screen@40s /patching instead/
Sleep 200ms
Screenshot "{{EVIDENCE}}/member-failover/marks/takeover.png"
Sleep 6s
Wait+Screen@30s /Now what\?/
Sleep 500ms
Screenshot "{{EVIDENCE}}/member-failover/marks/done.png"
Sleep 6s
