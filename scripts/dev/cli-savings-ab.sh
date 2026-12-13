#!/bin/sh
# Optional paid pipeline runner; credentials enter only through the environment.
exec python3 "$(dirname "$0")/cli-savings-ab.py" "$@"
