#!/usr/bin/env bash
set -euo pipefail
repo=$(git rev-parse --show-toplevel)
output=${1:?new output directory required}
[[ ! -e "$output" ]] || { echo 'Output must be new' >&2; exit 1; }
[[ "$(rtk proxy rustc --version)" == 'rustc 1.100.1 '* ]] || exit 1
internal="$HOME/squad-build-internal"
target="$internal/speed-pass2-repro-build"
python="$internal/speed-pass2-repro-python"
bins="$internal/speed-pass2-repro-binaries"
for dir in "$target" "$python" "$bins"; do [[ ! -e "$dir" ]] || exit 1; done
sources=$(mktemp -d "$internal/speed-pass2-repro-source.XXXXXX")
cleanup() {
  for name in beta fixed; do
    if [[ -d "$sources/$name" ]]; then
      if [[ "$name" == beta ]]; then rtk proxy rm -f "$sources/$name/crates/squad-store/examples/speed_open.rs"; fi
      rtk git -C "$repo" worktree remove "$sources/$name"
    fi
  done
  rtk proxy rm -rf "$target" "$python" "$bins" "$sources"
}
trap cleanup EXIT
rtk git -C "$repo" worktree add --detach "$sources/beta" a8dfd63161d32c83c863bd0e2d572dc7130d5efc
rtk git -C "$repo" worktree add --detach "$sources/fixed" 1169e3568092eb2cb109b4b471cbcf3f2e57bfec
rtk proxy mkdir -p "$sources/beta/crates/squad-store/examples"
rtk proxy cp "$repo/crates/squad-store/examples/speed_open.rs" "$sources/beta/crates/squad-store/examples/speed_open.rs"
for name in beta fixed; do
  (
    cd "$sources/$name"
    rtk proxy env CARGO_TARGET_DIR="$target" cargo build --locked --release -j 8 \
      -p squad-cli -p squad-store --example mock_openrouter --example speed_open
    # Both compared terminal executables use this exact target selection.
    rtk proxy env CARGO_TARGET_DIR="$target" cargo build --locked --release -j 8 -p squad-cli --bin squad
  )
  rtk proxy mkdir -p "$bins/$name/examples"
  rtk proxy cp "$target/release/squad" "$bins/$name/squad"
  rtk proxy cp "$target/release/examples/mock_openrouter" "$bins/$name/examples/mock_openrouter"
  rtk proxy cp "$target/release/examples/speed_open" "$bins/$name/examples/speed_open"
done
rtk proxy python3 -m venv "$python"
rtk proxy "$python/bin/pip" install pyte==0.8.2 wcwidth==0.9.6
rtk proxy clang -dynamiclib -O2 "$repo/scripts/review-kit/v2/egress_connect.c" -o "$python/guard.dylib"
rtk proxy "$python/bin/python" "$repo/scripts/perf-event-loop.py" --beta-pair \
  --beta "$bins/beta/squad" --trunk "$bins/fixed/squad" --guard "$python/guard.dylib" \
  --out "$output" --runs 20 --cases startup,store,catalog --max-load 14
