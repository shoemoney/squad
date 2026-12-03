#!/usr/bin/env bash
# Test an installed or locally built artifact without rebuilding that artifact.
set -euo pipefail
repo=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)
if (($# != 1)); then
    echo "Usage: $0 BINARY (SQUAD_E2E_FIXTURE must name mock_openrouter)" >&2
    exit 2
fi
binary=$1
fixture=${SQUAD_E2E_FIXTURE:-$(dirname -- "$binary")/examples/mock_openrouter}
if [[ ! -x $fixture ]]; then
    echo 'Set SQUAD_E2E_FIXTURE to the offline mock_openrouter executable. See scripts/e2e/README.md.' >&2
    exit 2
fi
exec python3 "$repo/scripts/e2e/suite.py" "$binary" --fixture "$fixture" --output "${SQUAD_E2E_RESULTS:-e2e-results.json}"
