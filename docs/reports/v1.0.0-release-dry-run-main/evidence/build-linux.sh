#!/bin/bash
# Run from the dry-run checkout after verifying CI and other Cargo jobs are idle.
set -euo pipefail
common=$(git rev-parse --path-format=absolute --git-common-dir)
free -g
df -h . /var/tmp
ps -eo pid,etime,ni,args
# tools/ contains the prebuilt pinned cargo-dist 0.34.0.
docker run --rm --name squad-dry-main-build --network bridge --cpus=8 \
 -v "$PWD:$PWD" -v "$common:$common:ro" \
 -v /var/tmp/squad-release-dry-run:/var/tmp/squad-release-dry-run \
 -v /home/shoemoney/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu:/toolchain:ro \
 -v /home/shoemoney/.cargo/registry:/cargo/registry:ro -w "$PWD" \
 -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/var/tmp/squad-release-dry-run/build \
 -e CARGO_BUILD_JOBS=6 -e CARGO_NET_OFFLINE=true -e PATH=/toolchain/bin:/usr/bin:/bin \
 ubuntu:22.04 bash -c 'set -e; export DEBIAN_FRONTEND=noninteractive
 apt-get update -qq
 apt-get install -y -qq build-essential git ca-certificates python3 xz-utils pkg-config
 git config --global --add safe.directory "$PWD"
 nice -n 15 /var/tmp/squad-release-dry-run/tools/cargo-dist-x86_64-unknown-linux-gnu/dist build --tag v1.0.0 --artifacts=local --target x86_64-unknown-linux-gnu --print=linkage --output-format=json > /var/tmp/squad-release-dry-run/evidence/linux-build.json'
