# Prepared recipe: supplied release binary via REC_BINARY, loopback fixture example via CARGO_TARGET_DIR.
# Render with record-all.sh; camera/cut annotations are in camera-plan.json. No real credentials.
Output "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/media/hero.mp4"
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
Type `source docs/media/v0.8.0/fixture-shell.sh recording-showcase`
Enter
Sleep 1s
Type "squad"
Enter
Sleep 2s
Show
Sleep 1s
Enter
Sleep 700ms
Enter
Sleep 700ms
Type "@all $tournament Design a job queue that survives a crash @peers"
Escape
Enter
Wait+Screen@15s /PEER VOTING/
# moment: peer-vote
Sleep 200ms

Wait+Screen@15s /ELIMINATED/
Sleep 300ms
# moment: elimination
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/hero/steps/elimination.png"
Wait+Screen@15s /Now what\?/
Type "v"
Sleep 1s
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/hero/steps/entry-and-scores.png"
Sleep 5s
Escape
Up@70ms 8
# moment: champion-next-step
Sleep 200ms
Screenshot "/home/shoemoney/.t3/worktrees/Squad/docs-v0.8.0-recordings-5a39479658628f56/docs/reports/recordings-evidence/round-3-dryrun/hero/steps/champion-next-step.png"
Sleep 3500ms
