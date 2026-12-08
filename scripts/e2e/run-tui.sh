#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
if [[ $# -lt 1 && -z "${SQUAD_BIN:-}" ]]; then echo "Usage: $0 BINARY [--fast] [--output NEW_DIRECTORY] (or set SQUAD_BIN=/absolute/path/to/squad)" >&2; exit 2; fi
if command -v uv >/dev/null; then
  exec uv run --with pyte==0.8.2 --with pillow==12.3.0 python "$here/tui.py" "$@"
fi
exec python3 "$here/tui.py" "$@"
