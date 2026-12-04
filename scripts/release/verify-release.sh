#!/bin/bash
# Compatible with macOS system bash 3.2. Python is verification tooling only;
# the installed product always receives a factory PATH and an empty HOME.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
exec python3 "$ROOT/scripts/release/verify_release.py" "$@"
