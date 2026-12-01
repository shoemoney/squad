# Offline Nancy demo. The launcher creates an isolated loopback fixture and temp session.
# See docs/offline-fixture.md; no paid calls.
Output docs/media/full/negative_nancy.mp4
Set Shell "bash"
Set FontSize 14
Set Width 1400
Set Height 860
Set Theme "Catppuccin Mocha"
Type "CARGO_BUILD_JOBS=6 scripts/offline-room.sh --scenario happy"
Enter
Wait+Screen@180s /Ask the squad/
Type "@all $negative_nancy --rounds 3 All requests are accepted without authentication."
Enter
Wait+Screen@60s /failure reason/
Sleep 3s
Type "/export negative_nancy"
Enter
Sleep 3s
Type "/quit"
Enter
