#!/bin/sh
# No provider credential is read here; only secret-free measurement records.
exec python3 "$(dirname "$0")/cli-savings-ab.py" "$@"
