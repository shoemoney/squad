#!/usr/bin/env bash
set -euo pipefail
if [[ $# -gt 1 || ( $# == 0 && -z "${SQUAD_BIN:-}" ) ]]; then
  echo "usage: SQUAD_BIN=/absolute/path/to/squad $0 [BINARY]" >&2
  exit 2
fi
root="$(cd "$(dirname "$0")/../.." && pwd)"
binary="${SQUAD_BIN:-${1:-}}"
if [[ -n "${SQUAD_BIN:-}" && "$binary" != /* ]]; then
  echo "SQUAD_BIN must be an absolute path" >&2
  exit 2
fi
exec python3 "$root/scripts/e2e/mcp_data.py" "$binary"
