#!/bin/bash
set -euo pipefail
if command -v apt-get >/dev/null; then
 export DEBIAN_FRONTEND=noninteractive
 apt-get update -qq
 apt-get install -y -qq bash curl ca-certificates tar xz-utils python3 util-linux passwd
else
 dnf install -y --allowerasing bash curl ca-certificates tar xz python3 util-linux shadow-utils
fi
cat /etc/os-release
ldd --version
useradd -m stranger
chown stranger:stranger /evidence
python3 -m http.server 8765 --bind 127.0.0.1 --directory /artifacts >/tmp/local-artifacts-http.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
sleep 1
runuser -u stranger -- env -i HOME=/home/stranger PATH=/usr/bin:/bin:/usr/sbin:/sbin TERM=dumb python3 /checks.py
