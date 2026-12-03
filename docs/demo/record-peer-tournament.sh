#!/usr/bin/env bash
# Re-record the peer-voted tournament clips from the repository root:
#
#   docs/demo/record-peer-tournament.sh
#
# Builds the debug binary and the fixture, records docs/demo/peer-tournament.tape with VHS (one VHS at
# a time on a shared box), then adds the caption band and writes
#   docs/media/full/tournament-peers.gif   the complete GIF (1200x844)
#   docs/media/full/tournament-peers.mp4   the same take, higher quality
#   docs/media/tournament-peers.gif        the README cut (960 wide, lighter)
# Needs vhs, ffmpeg, ffprobe, gifsicle and tesseract. Nothing leaves the machine: the provider is the
# loopback fixture (docs/offline-fixture.md), scenario `peer-showcase`.
set -euo pipefail
if [[ ${1:-} == --help ]]; then
    echo 'Usage: docs/demo/record-peer-tournament.sh (needs cargo, python3, vhs, ffmpeg, ffprobe, gifsicle, tesseract and tmux)'
    exit 0
fi
for tool in cargo python3 vhs ffmpeg ffprobe gifsicle tesseract tmux; do
    command -v "$tool" >/dev/null 2>&1 || { echo "Missing $tool. Install the recording prerequisites in docs/demo.md, then retry; nothing was recorded." >&2; exit 2; }
done
cd "$(dirname -- "${BASH_SOURCE[0]}")/../.."
# Chrome refuses a socket path longer than ~100 characters, so keep TMPDIR short and off tmpfs.
export TMPDIR=${TMPDIR:-/var/tmp/pgv}
mkdir -p "$TMPDIR"
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4} cargo build -p squad-cli --bin squad --example mock_openrouter
rm -f peer-tournament-raw.mp4
vhs docs/demo/peer-tournament.tape
python3 docs/demo/peer-tournament-encode.py peer-tournament-raw.mp4 docs/media
rm -f peer-tournament-raw.mp4
