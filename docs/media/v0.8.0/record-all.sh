#!/usr/bin/env bash
# Run from any directory. Binary must be a real release build; fixtures are loopback only.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
exec /usr/bin/python3 docs/media/v0.8.0/record-all.py "$@"
