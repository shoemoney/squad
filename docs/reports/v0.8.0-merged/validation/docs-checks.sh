#!/usr/bin/env bash
set -euo pipefail
export PATH=/home/shoemoney/.cargo/bin:$PATH CARGO_TARGET_DIR=/data/cache/targets/v080-merged CARGO_BUILD_JOBS=8
cargo fmt --all --check
shellcheck setup.sh scripts/*.sh
bash scripts/test-setup.sh
bash scripts/test-setup-doctor.sh
bash scripts/test-update-homebrew-tap.sh
