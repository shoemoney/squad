#!/bin/bash
# Compatible with macOS system bash 3.2. Python is verification tooling only;
# the installed product always receives a factory PATH and an empty HOME.
# Linux x86_64/ARM64 select GNU or static musl from libc; --musl forces static.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
exec python3 "$ROOT/scripts/release/verify_release.py" "$@"
