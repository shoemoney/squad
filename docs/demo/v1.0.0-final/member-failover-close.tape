# Final release staging recipe. Resolve paths and inject binary/fixture through the capture helper.
# Fresh source and crop: python3 docs/media/v1.0.0/capture.py member-failover-close
# Camera times target the pinned take; re-anchor close-plan.json after a fresh take if UI timing changes.
# Phone close-up source recipe: real offline app, followed by the native-raster camera in close.py.
# Re-derive the pinned take: python3 docs/media/v1.0.0/close.py member-failover
# Then: python3 docs/media/v1.0.0/finish.py member-failover-close
# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
Output "{{MEDIA}}/member-failover-close-source.mp4"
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
Type `REC_PROFILE=failover REC_PACE=0.6 source docs/media/v1.0.0/fixture-shell.sh patch-format`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v1.0.0/reader-driver.py" squad`
Enter
Wait+Screen@30s /Build a plan/
Type "@all $tournament Design a job queue that survives a crash"
Escape
Enter
Wait+Screen@40s /Now what\?/
Sleep 500ms
Type "b"
Wait+Screen@15s /Run this step/
Enter
Wait+Screen@40s /Blow it up tested the plan/
Wait+Screen@15s /Now what\?/
Sleep 500ms
Type "p"
Wait+Screen@15s /Run this step/
Sleep 500ms
Show
Screenshot "{{EVIDENCE}}/member-failover-close/marks/cost.png"
Sleep 3s
Enter
Ctrl+T
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-01.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-02.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-03.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-04.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-05.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-06.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-07.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-08.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-09.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-10.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-11.png"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/progress-12.png"
Ctrl+T
Sleep 2s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/tail.png"
Sleep 4s
Type "v"
Sleep 1s
Screenshot "{{EVIDENCE}}/member-failover-close/marks/saved-result.png"
Sleep 4s
Hide
Ctrl+C
Sleep 300ms
Ctrl+C
Sleep 500ms
Type `python3 "$REC_REPO/docs/media/v1.0.0/save-failover.py" "$REC_ROOT/data" "{{EVIDENCE}}/member-failover-close/events.json"`
Enter
Sleep 500ms
