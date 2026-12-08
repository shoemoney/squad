# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan-r7.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/member-failover.mp4"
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
Env REC_BINARY "/home/shoemoney/squad-targets/recordings/release/squad"
Env CARGO_TARGET_DIR "/home/shoemoney/squad-targets/recordings"
Hide
Type `REC_PROFILE=failover REC_PACE=0.6 source docs/media/v0.9.0/fixture-shell.sh patch-format`
Enter
Sleep 1s
Type `python3 "$REC_REPO/docs/media/v0.9.0/reader-driver.py" squad`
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
Wait+Screen@40s /Blow it up tested the plan/
Wait+Screen@15s /Now what\?/
Sleep 500ms
Type "p"
Wait+Screen@15s /Continue to admission/
Sleep 500ms
Show
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/cost.png"
Sleep 5s
Enter
Ctrl+T
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-01.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-02.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-03.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-04.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-05.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-06.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-07.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-08.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-09.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-10.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-11.png"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/progress-12.png"
Ctrl+T
Sleep 2s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/marks/tail.png"
Sleep 4s
Hide
Ctrl+C
Sleep 300ms
Ctrl+C
Sleep 500ms
Type `python3 "$REC_REPO/docs/media/v0.9.0/save-failover.py" "$REC_ROOT/data" "/home/shoemoney/.t3/worktrees/Squad/docs-v0.9.0-recordings-446a4442efe4edca/docs/media/v0.9.0/evidence/member-failover/events.json"`
Enter
Sleep 500ms
