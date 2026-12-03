#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
if command -v uv >/dev/null; then
  exec uv run --with pyte==0.8.2 --with pillow==12.3.0 python "$here/prepare.py" "$@"
fi
exec python3 "$here/prepare.py" "$@"
