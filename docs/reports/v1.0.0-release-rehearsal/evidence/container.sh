#!/bin/bash
set -euo pipefail
if command -v apt-get >/dev/null; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  apt-get install -y -qq bash curl ca-certificates xz-utils python3 util-linux passwd ruby
elif command -v dnf >/dev/null; then
  dnf install -y --allowerasing bash curl ca-certificates tar xz python3 util-linux shadow-utils
elif command -v zypper >/dev/null; then
  zypper --non-interactive install bash curl ca-certificates tar xz python3 util-linux shadow
elif command -v pacman >/dev/null; then
  pacman -Syu --noconfirm bash curl ca-certificates tar xz python util-linux shadow
else
  echo "Unsupported test bootstrap" >&2; exit 2
fi
cat /etc/os-release
ldd --version
useradd -m clean
python3 -m http.server 8765 --bind 127.0.0.1 --directory /artifacts >/tmp/server.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
sleep 1
runuser -u clean -- env -i HOME=/home/clean PATH=/home/clean/.local/bin:/usr/bin:/bin TERM=xterm-256color SHELL=/bin/bash SQUAD_BASE_URL=http://127.0.0.1:8765 python3 /input/clean-install.py
