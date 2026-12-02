# Squad v0.8.0 release at b99d6bdd; run from repository root.
# Needs /data/cache/targets/recordings/release/{squad,examples/mock_openrouter}.
# Build once: CARGO_TARGET_DIR=/data/cache/targets/recordings CARGO_BUILD_JOBS=8 cargo build --release -p squad-cli --bin squad --example mock_openrouter
# Loopback happy offline fixture; no real key, no paid calls; no time cuts.
# vhs docs/media/v0.8.0/themes.tape (VHS 0.12.1, ttyd, ffmpeg; then tools.py evidence/optimisation).
Output docs/media/v0.8.0/themes.mp4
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
Type "/theme"
Enter
# moment: mocha
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-1/themes/frames/mocha.png
Sleep 2s
Down
Sleep 2s
# moment: dracula
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-1/themes/frames/dracula.png
Down
Sleep 2s
Down
Sleep 2s
Down
# moment: fifth-theme
Sleep 300ms
Screenshot docs/reports/recordings-evidence/round-1/themes/frames/fifth-theme.png
Sleep 2s
Enter
Sleep 3s
