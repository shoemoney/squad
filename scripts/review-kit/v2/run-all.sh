#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
if [[ $# != 2 ]]; then echo "Usage: $0 <review-state squad binary> <new output directory>" >&2; exit 2; fi
export SQUAD_REVIEW_CAPTURE="${SQUAD_REVIEW_CAPTURE:-auto}"
if command -v uv >/dev/null; then
  exec uv run --with pyte==0.8.2 --with pillow==12.3.0 python "$here/journeys.py" "$1" "$2"
fi
exec python3 "$here/journeys.py" "$1" "$2"
