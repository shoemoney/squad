#!/usr/bin/env bash
# Rebuild the exact release refs sequentially, then collect twenty offline pairs.
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
output=${1:?Pass a new output directory; it is retained after cleanup}
if [[ "$(rtk proxy rustc --version)" != 'rustc 1.100.1 '* ]]; then
    echo 'Reproduction requires the recorded Rust 1.100.1 toolchain.' >&2
    exit 1
fi
internal="$HOME/squad-build-internal"
rtk proxy mkdir -p "$internal"
beta_target="$internal/speed-repeat-beta"
trunk_target="$internal/speed-repeat-trunk"
python_target="$internal/speed-repeat-python"
for directory in "$beta_target" "$trunk_target" "$python_target"; do
    if [[ -e "$directory" ]]; then
        echo "Refusing to reuse an existing directory: $directory" >&2
        exit 1
    fi
done
source_root=$(mktemp -d "$internal/speed-repeat-source.XXXXXX")
cleanup() {
    for name in beta trunk; do
        if [[ -d "$source_root/$name" ]]; then
            rtk proxy rm -f "$source_root/$name/crates/squad-store/examples/speed_open.rs"
            rtk git -C "$repo" worktree remove "$source_root/$name"
        fi
    done
    rtk proxy rm -rf "$beta_target" "$trunk_target" "$python_target" "$source_root"
}
trap cleanup EXIT
rtk git -C "$repo" worktree add --detach "$source_root/beta" 6cfa5104e16fdc398dfa0933a2a0c598848d369a
rtk git -C "$repo" worktree add --detach "$source_root/trunk" 0dd4b95f5daa056b899ea27b00b6c35d39b1383c
rtk proxy rustc -vV
for name in beta trunk; do
    rtk proxy mkdir -p "$source_root/$name/crates/squad-store/examples"
    rtk proxy cp "$repo/crates/squad-store/examples/speed_open.rs" "$source_root/$name/crates/squad-store/examples/speed_open.rs"
    (
        cd "$source_root/$name"
        rtk proxy env CARGO_TARGET_DIR="$internal/speed-repeat-$name" \
            RUSTFLAGS= CARGO_ENCODED_RUSTFLAGS= \
            cargo build --locked --release -j 8 -p squad-cli -p squad-store \
            --bin squad --example mock_openrouter --example speed_open
    )
done
rtk proxy python3 -m venv "$python_target"
rtk proxy "$python_target/bin/pip" install pyte==0.8.2 wcwidth==0.9.6
rtk proxy clang -dynamiclib -O2 "$repo/scripts/review-kit/v2/egress_connect.c" -o "$python_target/egress.dylib"
rtk proxy "$python_target/bin/python" "$repo/scripts/perf-event-loop.py" --beta-pair \
    --beta "$beta_target/release/squad" --trunk "$trunk_target/release/squad" \
    --guard "$python_target/egress.dylib" --out "$output" --runs 20
