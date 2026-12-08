#!/usr/bin/env bash
# Re-edit retained raw captures; does not build or launch Squad/VHS.
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
exec /usr/bin/python3 docs/media/v0.8.0/edit-round.py "$@"
