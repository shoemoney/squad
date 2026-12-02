#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../../../.."
validation=docs/reports/v0.8.0-rc1/validation
source_commit=$(git rev-parse HEAD)
source_short=${source_commit:0:8}
capture_revision=${REVIEW_CAPTURE_REVISION:-1}
binary="/data/review-kit/bin/squad-0.8.0-rc1-$source_short"
provider="/data/review-kit/bin/mock_openrouter-0.8.0-rc1-$source_short"
mkdir -p /data/review-kit/bin
CARGO_TARGET_DIR=/data/cache/targets/v080-rc1 CARGO_BUILD_JOBS=10 cargo build -p squad-cli --bin squad --example mock_openrouter > "$validation/candidate-build.log" 2>&1
cp /data/cache/targets/v080-rc1/debug/squad "$binary"
cp /data/cache/targets/v080-rc1/debug/examples/mock_openrouter "$provider"
"$binary" --version > "$validation/version.txt"
python3 - "$source_commit" "$binary" "$provider" <<'PY'
import hashlib,json,subprocess,sys
from pathlib import Path
source,binary,provider=sys.argv[1:]
local_gate=json.loads(Path('docs/reports/v0.8.0-rc1/validation/full-gate.json').read_text())
ci=json.loads(Path('docs/reports/v0.8.0-rc1/validation/ci-release-proof.json').read_text())
assert local_gate['exit']==0 and ci['status']=='success'
verified=ci['source_commit']
subprocess.run(['git','diff','--quiet',verified,'--','Cargo.toml','Cargo.lock','crates','.cargo','rust-toolchain.toml'],check=True)
value={'source_commit':source,'verified_rust_commit':verified,'local_full_gate_commit':local_gate['source_commit'],'ci_run_url':ci['ci_url'],'rust_sources_match_verified_ci':True,'version':subprocess.check_output([binary,'--version'],text=True).strip(),
       'binary':binary,'provider':provider,
       'binary_sha256':hashlib.sha256(Path(binary).read_bytes()).hexdigest(),
       'provider_sha256':hashlib.sha256(Path(provider).read_bytes()).hexdigest(),
       'build':'cargo build -p squad-cli --bin squad --example mock_openrouter (debug)',
       'network':'Scenario driver runs app and provider in a private loopback-only namespace'}
assert value['version']=='squad 0.8.0',value['version']
Path('docs/reports/v0.8.0-rc1/candidate.json').write_text(json.dumps(value,indent=2)+'\n')
PY
failed=0
for size in 80x24 140x42; do
    for scenario in large-74k auth-401 rate-429 timeout-504 context-refused save-failed disconnect-resume cancelled-contest; do
        output="/data/review-kit/runs/v080-rc1-$source_short-r$capture_revision-$scenario-$size"
        destination="docs/reports/v0.8.0-rc1/scenarios/$scenario-$size"
        status=0
        setsid --wait scripts/review-kit/drive.sh "$scenario" --size "$size" --theme dark --binary "$binary" --provider "$provider" --source-commit "$source_commit" --output "$output" > "$validation/review-$scenario-$size.log" 2>&1 || status=$?
        printf '%s\n' "$status" > "$validation/review-$scenario-$size.exit"
        mkdir -p "$destination"
        python3 - "$output" "$destination" <<'PY'
from pathlib import Path
import shutil,sys
source,destination=map(Path,sys.argv[1:])
for path in source.iterdir():
    if path.is_file() and (path.suffix in {'.png','.txt','.ansi','.cast'} or path.name in {'events.jsonl','requests.json','large-result-proof.json','session.clock.json'}):
        shutil.copy2(path,destination/path.name)
PY
        check_status=0
        python3 scripts/review-kit/check-output.py "$output" > "$validation/recording-$scenario-$size.log" 2>&1 || check_status=$?
        printf '%s\n' "$check_status" > "$validation/recording-$scenario-$size.exit"
        printf '%s %s: scenario=%s recording=%s\n' "$scenario" "$size" "$status" "$check_status"
        if (( status != 0 || check_status != 0 )); then failed=1; fi
    done
done
exit "$failed"
