#!/usr/bin/env bash
# Namespace contains both the provider and application; only loopback is enabled.
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
if [[ ${1:-} == --help || ${1:-} == --list ]]; then
    exec python3 "$here/drive.py" "$@"
fi
exec sudo -n unshare --net -- bash -c '
    set -euo pipefail
    ip link set lo up
    exec setpriv --reuid="$1" --regid="$2" --init-groups env -i PATH=/usr/local/bin:/usr/bin:/bin DISPLAY="${3}" HOME="$4" LANG=C.UTF-8 REVIEW_KIT_HOST_NETNS="$6" python3 "$5/drive.py" "${@:7}"
' review-kit "$(id -u)" "$(id -g)" "${DISPLAY:-:1}" "$HOME" "$here" "$(readlink /proc/self/ns/net)" "$@"
