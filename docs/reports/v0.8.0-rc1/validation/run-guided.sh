#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.."
root=$PWD
exec sudo -n unshare --net -- bash -c '
    set -euo pipefail
    ip link set lo up
    exec setpriv --reuid="$1" --regid="$2" --init-groups env -i PATH=/home/shoemoney/.cargo/bin:/usr/local/bin:/usr/bin:/bin DISPLAY=:1 LANG=C.UTF-8 CARGO_TARGET_DIR=/data/cache/targets/v080-rc1 python3 "$3/scripts/onramp-evidence.py" --skip-build --guided-only --output "$3/docs/reports/v0.8.0-rc1/guided"
' rc-guided "$(id -u)" "$(id -g)" "$root"
