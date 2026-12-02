# Squad v0.8.0 release at b99d6bdd; run from repository root.
# Needs /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Build once: CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# Loopback happy offline fixture; no real key, no paid calls; no time cuts.
# vhs docs/media/v0.8.0/guided-start.tape (VHS 0.12.1, ttyd, ffmpeg; then tools.py evidence/optimisation).
Output docs/media/v0.8.0/guided-start.mp4
Set Shell "bash"
Set FontFamily "DejaVu Sans Mono"
Set FontSize 20
Set Width 1320
Set Height 900
Set Padding 12
Set Theme "Catppuccin Mocha"
Set TypingSpeed 45ms
Set Framerate 10
Set WindowBar Colorful
Hide
Type `source docs/media/v0.8.0/fixture-shell.sh happy`
Enter
Sleep 1s
Show
Type `printf 'Squad v0.8.0 | offline fixture\n'`
Enter
Sleep 2s
Type "squad"
Enter
Sleep 2s
# moment: start
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-1/guided-start/frames/start.png
Sleep 1s
Enter
Sleep 2s
Enter
Sleep 1s
Type "Design a reliable job queue"
Enter
Sleep 1s
# moment: participants
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-1/guided-start/frames/participants.png
Type "1 2 3"
Sleep 3s
