#!/usr/bin/env bash
# Read-only host health check. Never restart a runner or modify networking.
set -euo pipefail

fail() {
  printf 'Squad runner network unhealthy: %s; inspect auxiliary dockerd launches and runner assignments before repairing.\n' "$1" >&2
  exit 1
}

[[ -d /sys/class/net/docker0/bridge ]] || fail 'docker0 bridge is missing'
[[ $(cat /sys/class/net/docker0/mtu) == 1500 ]] || fail 'docker0 MTU differs from 1500'
if ! addresses=$(ip -4 -o addr show dev docker0 2>/dev/null); then
  fail 'docker0 is missing or unreadable in this network namespace'
fi
[[ $addresses == *' inet 172.17.0.1/16 '* ]] || fail 'docker0 gateway 172.17.0.1/16 is missing'
[[ $(cat /sys/class/net/docker0/operstate) == up ]] || fail 'docker0 has no carrier; check the runner veth attachment'
printf 'Squad runner bridge healthy: docker0 172.17.0.1/16 MTU1500 carrier up\n'
