#!/usr/bin/env bash
# Re-record the first-run clips from the repository root:
#
#   docs/demo/record-first-run.sh
#
# Builds the debug binary and the fixture, builds a stand-in release archive from that binary,
# records docs/demo/first-run.tape with VHS (one VHS at a time on a shared box), then adds the
# caption band and writes
#   docs/media/full/first-run.mp4   the master (1200x844)
#   docs/media/full/first-run.gif   the complete GIF (1200x844, under 8 MB)
#   docs/media/first-run.gif        the README cut (960 wide, lighter)
# Needs vhs, ffmpeg, gifsicle, tesseract and, once, sudo to create the empty home directory
# FIRST_RUN_HOME (default /home/you), so the installer prints an ordinary-looking path instead of
# the recording account's. Nothing leaves the machine: the provider is the loopback fixture,
# scenario `first-run-showcase`, the key is a made-up string, and the "release" the installer
# downloads is this checkout's own binary served by a local curl stand-in (see first-run-shell.sh).
set -euo pipefail
cd "$(dirname -- "${BASH_SOURCE[0]}")/../.."
# Chrome refuses a socket path longer than ~100 characters, so keep TMPDIR short and off tmpfs.
export TMPDIR=${TMPDIR:-/var/tmp/pgv}
mkdir -p "$TMPDIR"
export FIRST_RUN_HOME=${FIRST_RUN_HOME:-/home/you}
CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-8} cargo build -p squad-cli --bin squad --example mock_openrouter

made_home=false
if [[ ! -d $FIRST_RUN_HOME ]]; then
    sudo -n install -d -o "$(id -un)" -m 700 "$FIRST_RUN_HOME"
    made_home=true
fi
release=$TMPDIR/first-run-release
target=x86_64-unknown-linux-gnu
rm -rf "$release"
mkdir -p "$release/squad-cli-$target"
strip -o "$release/squad-cli-$target/squad" target/debug/squad
XZ_OPT=-1 tar -cJf "$release/squad-cli-$target.tar.xz" -C "$release" "squad-cli-$target"
(cd "$release" && sha256sum "squad-cli-$target.tar.xz" > "squad-cli-$target.tar.xz.sha256")
export FIRST_RUN_RELEASE=$release

rm -f first-run-raw.mp4
vhs docs/demo/first-run.tape
python3 docs/demo/first-run-encode.py first-run-raw.mp4 docs/media
rm -f first-run-raw.mp4
rm -rf "$release"
if $made_home; then sudo -n rmdir "$FIRST_RUN_HOME"; fi
