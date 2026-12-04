#!/bin/bash
set -euo pipefail
cd /var/tmp/squad-linux-rehearsal-source-0dd4b95f5
export CARGO_TARGET_DIR=/data/cache/targets/squad-qualified-linux-0dd4b95f5
export CARGO_BUILD_JOBS=3
unset SOURCE_DATE_EPOCH
printf 'Start: '; date -u
printf 'Source: '; git rev-parse HEAD
/var/tmp/squad-linux-rehearsal-tools/cargo-dist-x86_64-unknown-linux-gnu/dist build --tag v0.9.0-beta.1 --artifacts=local --target x86_64-unknown-linux-gnu --print=linkage --output-format=json > /var/tmp/squad-linux-rehearsal-evidence/dist-manifest.json
printf 'End: '; date -u
