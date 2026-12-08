#!/bin/bash
set -eu
report="$PWD/docs/reports/v0.9.0-catalog-install"
name=squad-proof-homebrew
exec > "$report/homebrew.log" 2>&1
set -x
docker run -d --name "$name" --cpus=1 --memory=1536m homebrew/brew:latest sleep infinity
trap 'docker rm -f "$name"' EXIT
docker exec "$name" bash -c 'id; if command -v rustc; then exit 1; fi; brew --version; brew install shoemoney/tap/squad; squad --version; squad --help'
status=$?
echo "Homebrew install and commands exit: $status"
if [ "$status" = 0 ]; then
    docker network disconnect bridge "$name"
    python3 "$report/homebrew-first-run-probe.py"

fi
