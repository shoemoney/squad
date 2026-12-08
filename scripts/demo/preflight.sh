#!/usr/bin/env bash
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
if ! command -v python3 >/dev/null 2>&1; then
  echo 'Missing python3. Demo tools need Python 3.9 or newer (macOS: brew install python; Linux: install python3), then rerun this command. Squad itself needs no Python.' >&2
  exit 2
fi
if ! python3 -c 'import sys; sys.exit(sys.version_info < (3, 9))' >/dev/null 2>&1; then
  echo 'Python 3.9 or newer is required. Install Python (macOS: brew install python), then rerun this command.' >&2
  exit 2
fi
exec python3 "$here/preflight.py" "$@"
