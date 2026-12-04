#!/bin/bash
set -euo pipefail
# No Cargo process starts until the integrator grants the helper-build slot.
while [[ ! -f /var/tmp/squad-linux-rehearsal-evidence/helper-slot-granted ]]; do sleep 2; done
log=/var/tmp/squad-linux-rehearsal-evidence/cargo-lock.log
last=/var/tmp/squad-linux-rehearsal-evidence/helper-last-release
python3 - "$last" <<'SPACING'
import pathlib,sys,time
p=pathlib.Path(sys.argv[1])
if p.exists():
 remaining=60-(time.time()-float(p.read_text()))
 if remaining>0: time.sleep(min(60,remaining))
SPACING
printf 'REQUEST %s pid=%s ' "$(date -u +%Y-%m-%dT%H:%M:%S.%NZ)" "$$" >> "$log"
printf '%q ' "$@" >> "$log"
printf '\n' >> "$log"
rc=0
flock /data/cache/targets/squad-dev3-cargo.lock nice -n 10 /home/shoemoney/.cargo/bin/cargo "$@" || rc=$?
date -u +%s.%N > "$last"
printf 'RELEASE %s pid=%s rc=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%S.%NZ)" "$$" "$rc" >> "$log"
exit "$rc"
