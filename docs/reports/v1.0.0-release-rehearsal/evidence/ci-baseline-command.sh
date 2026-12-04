#!/usr/bin/env bash
# Replay of the successful build; run from the bumped checkout.
# Set SCRATCH to a fresh private folder; preserve any existing target/distrib.
set -euo pipefail
: "${SCRATCH:?Set a private scratch directory}"
repo=$(pwd)
common=$(git rev-parse --path-format=absolute --git-common-dir)
mkdir -p "$SCRATCH/baseline-distrib" target
# Rehearsal used an owned symlink here; do not replace an unrelated directory.
ln -sfn "$SCRATCH/baseline-distrib" target/distrib
free -g
df -h . /tmp
docker run --rm --name squad-rehearsal-baseline-build --network bridge --cpus=8 \
  -v "$repo:$repo" -v "$common:$common:ro" -v "$SCRATCH:$SCRATCH" \
  -v /home/shoemoney/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu:/toolchain:ro \
  -v /home/shoemoney/.cargo/registry:/cargo/registry:ro -w "$repo" \
  -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR="$SCRATCH/baseline-target" \
  -e CARGO_BUILD_JOBS=6 -e CARGO_NET_OFFLINE=true -e PATH=/toolchain/bin:/usr/bin:/bin \
  -e REHEARSAL_DIST="$SCRATCH/cargo-dist-x86_64-unknown-linux-gnu/dist" \
  ubuntu:22.04 bash -c '
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq && apt-get install -y -qq build-essential git ca-certificates python3 xz-utils pkg-config &&
    git config --global --add safe.directory "$PWD" &&
    "$REHEARSAL_DIST" build --tag v1.0.0 --artifacts=local --target x86_64-unknown-linux-gnu --print=linkage --output-format=json
  '
