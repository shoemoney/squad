#!/usr/bin/env bash
# Checks install.sh: syntax, shellcheck (when installed), and the checksum sidecar reader.
set -euo pipefail
cd "$(dirname "$0")/.."
bash -n install.sh
if command -v shellcheck >/dev/null 2>&1; then shellcheck -S warning install.sh; fi

# Load only checksum_from_file and die, never run main.
eval "$(sed -n '/^die() {/,/^}/p;/^checksum_from_file() {/,/^}/p' install.sh)"
RED="" RESET=""
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
a=$(printf 'a%.0s' $(seq 64))
b=$(printf 'b%.0s' $(seq 64))

printf '# comment\n%s *squad-other.tar.xz\n%s  squad-cli-x.tar.xz\n' "$a" "$b" > "$tmp"
[ "$(checksum_from_file "$tmp" squad-cli-x.tar.xz)" = "$b" ] || { echo "FAIL: picked the wrong archive's hash"; exit 1; }

printf '%s *squad-other.tar.xz\n' "$a" > "$tmp"
if (checksum_from_file "$tmp" squad-cli-x.tar.xz) >/dev/null 2>&1; then echo "FAIL: used another archive's hash"; exit 1; fi

printf '%s\n' "$a" > "$tmp"
[ "$(checksum_from_file "$tmp" squad-cli-x.tar.xz)" = "$a" ] || { echo "FAIL: bare hash refused"; exit 1; }
echo "install.sh checks passed"
