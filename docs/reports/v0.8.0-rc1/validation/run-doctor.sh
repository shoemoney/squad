#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.."
root=$PWD
binary=$(python3 -c 'import json; print(json.load(open("docs/reports/v0.8.0-rc1/candidate.json"))["binary"])')
exec sudo -n unshare --net -- bash -c '
    set -euo pipefail
    ip link set lo up
    exec setpriv --reuid="$1" --regid="$2" --init-groups env -i PATH=/usr/local/bin:/usr/bin:/bin DISPLAY=:1 LANG=C.UTF-8 python3 "$3/docs/reports/v0.8.0-rc1/validation/capture-doctor.py" --binary "$4"
' rc-doctor "$(id -u)" "$(id -g)" "$root" "$binary"
