#!/bin/bash
# Fast, network-free argument and report-contract checks.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
exec python3 "$ROOT/scripts/release/test_verify_release.py"
