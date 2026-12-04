#!/bin/bash
set -eu
if command -v apt-get >/dev/null; then
 export DEBIAN_FRONTEND=noninteractive
 apt-get update -qq
 apt-get install -y -qq bash python3 curl wget tar xz-utils ca-certificates coreutils util-linux passwd dash
elif command -v dnf >/dev/null; then
 dnf install -y --allowerasing bash python3 curl wget tar xz ca-certificates coreutils util-linux shadow-utils
elif command -v zypper >/dev/null; then
 zypper --non-interactive install bash python3 curl wget tar xz ca-certificates coreutils util-linux shadow
elif command -v pacman >/dev/null; then
 pacman -Syu --noconfirm bash python curl wget tar xz ca-certificates coreutils util-linux shadow
else
 apk add --no-cache bash python3 curl wget tar xz ca-certificates coreutils util-linux shadow
fi
cat /etc/os-release
if [ -e /lib/ld-musl-x86_64.so.1 ]; then
 mkdir -p /tmp/fresh-home
 set +e
 env -i HOME=/tmp/fresh-home PATH=/usr/bin:/bin bash /repo/install.sh --version v1.0.0 --dir /tmp/fresh-home/bin
 rc=$?
 set -e
 printf 'ALPINE_REFUSAL_EXIT=%s\n' "$rc"
 test "$rc" -eq 1
 test ! -e /tmp/fresh-home/bin/squad
 exit 0
fi
useradd -m tester
cd /tmp
runuser -u tester -- env -i HOME=/home/tester PATH=/usr/bin:/bin:/usr/sbin:/sbin bash /repo/scripts/test-installer-unit.sh
