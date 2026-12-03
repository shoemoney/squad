#!/usr/bin/env bash
# Offline generation campaign. Each selected test gets its own wall-clock budget.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$HOME/squad-targets/proptests"
export CARGO_BUILD_JOBS=4
export RUST_TEST_THREADS=1
export PROPTEST_CASES="${PROPTEST_CASES:-4096}"
export PROPTEST_MAX_SHRINK_ITERS="${PROPTEST_MAX_SHRINK_ITERS:-100000}"
export SQUAD_PROPERTY_SECONDS="${SQUAD_PROPERTY_SECONDS:-900}"
export SQUAD_PROPERTY_HEAVY_SECONDS="${SQUAD_PROPERTY_HEAVY_SECONDS:-1800}"
export SQUAD_PROPERTY_LOG_DIR="${SQUAD_PROPERTY_LOG_DIR:-/tmp/squad-property-campaign}"
# KEEP_TARGET is for chaining the final gate; the caller must remove it afterwards.
cleanup() {
    if [[ "${SQUAD_PROPERTY_KEEP_TARGET:-0}" != 1 ]]; then
        rm -rf -- "$CARGO_TARGET_DIR"
    fi
}
trap cleanup EXIT
mkdir -p "$SQUAD_PROPERTY_LOG_DIR"
cargo test --workspace --lib --tests --no-run --message-format=json > "$SQUAD_PROPERTY_LOG_DIR/build.jsonl"
python3 - <<'PYTHON'
import json, os, pathlib, random, re, subprocess, time
root = pathlib.Path(os.environ['SQUAD_PROPERTY_LOG_DIR'])
pattern = re.compile(os.environ.get('SQUAD_PROPERTY_FILTER', '.'))
extra = {'arbitrary_input_never_panics_and_spans_are_valid', 'structural_fragments_never_panic',
         'parse_format_parse_round_trip', 'hostile_config_never_unwinds',
         'arbitrary_unicode_layout_is_bounded', 'malformed_exports_and_unicode_never_panic',
         'unicode_human_answers_return_errors_without_partial_mutation'}
binaries = set()
for line in (root / 'build.jsonl').read_text().splitlines():
    try: item = json.loads(line)
    except ValueError: continue
    if item.get('reason') == 'compiler-artifact' and item.get('profile', {}).get('test') and item.get('executable'):
        binaries.add(item['executable'])
selected = []
for binary in sorted(binaries):
    result = subprocess.run([binary, '--list', '--format', 'terse'], check=True, text=True, capture_output=True)
    for line in result.stdout.splitlines():
        if not line.endswith(': test'): continue
        name = line[:-6]
        if ('property_' in name or name.split('::')[-1] in extra) and pattern.search(binary + ':' + name):
            selected.append((binary, name))
if not selected: raise SystemExit('No matching properties')
ledger = root / 'cases.tsv'
with ledger.open('w') as output:
    output.write('binary\ttest\tbatches\tcases_per_batch\tseconds\tstatus\n')
    for index, (binary, name) in enumerate(selected):
        heavy = any(word in name for word in ('markdown', 'sse', 'decoding', 'artifacts', 'complete_reply')) or 'property_semantics-' in binary
        budget = float(os.environ['SQUAD_PROPERTY_HEAVY_SECONDS' if heavy else 'SQUAD_PROPERTY_SECONDS'])
        start, batches, status = time.monotonic(), 0, 'PASS'
        logfile = root / f'{index:04d}.log'
        print(f'[{index+1}/{len(selected)}] {name}, budget {budget}s', flush=True)
        with logfile.open('w') as log:
            while batches == 0 or time.monotonic() - start < budget:
                env = dict(os.environ, PROPTEST_RNG_SEED=str(random.SystemRandom().randrange(2**64)))
                log.write('seed=' + env['PROPTEST_RNG_SEED'] + '\n'); log.flush()
                try:
                    result = subprocess.run([binary, '--exact', name, '--nocapture'], env=env,
                                            stdout=log, stderr=subprocess.STDOUT,
                                            timeout=max(120, budget * 2))
                    if result.returncode: status = 'FAIL'; break
                except subprocess.TimeoutExpired:
                    status = 'TIMEOUT'; break
                batches += 1
        output.write(f'{pathlib.Path(binary).name}\t{name}\t{batches}\t{os.environ["PROPTEST_CASES"]}\t{time.monotonic()-start:.3f}\t{status}\n')
        output.flush()
        if status != 'PASS': raise SystemExit(f'{status}: {name}; see {logfile}')
PYTHON
