#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 1 ]]; then
  echo "usage: $0 BINARY" >&2
  exit 2
fi
root="$(cd "$(dirname "$0")/../.." && pwd)"
exec python3 "$root/scripts/e2e/mcp_data.py" "$1"
