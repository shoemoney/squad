# Native Linux receipt reservation proof

This adapter observes the unchanged shipping binary with `LD_PRELOAD`; it never
changes open flags or syscall results. It intercepts open/openat, large-file
variants and fortified entry points through `RTLD_NEXT`, with a thread-local
recursion guard. O_CREAT and O_TMPFILE mode arguments are forwarded correctly.
The existing macOS adapter is unchanged. Both routes use the same three release
assertions: exclusive create, no scrubbing before reservation, and preservation
of an existing receipt canary plus the conversation/spending rows.

On macOS, platform-selection, C syntax and the existing Mach-O observer tests
pass. The native loader test is explicitly skipped on macOS. No Linux runtime
PASS is claimed. Run on dev3 after obtaining its normal shared Cargo turn;
do not bypass its existing build lock or start a competing build. Requirements:
cc/clang, glibc dynamic loader, Python, tar/xz, and this branch checked out clean.

```sh
set -eu
# Run this helper-preparation command under dev3's existing shared build guard.
export CARGO_TARGET_DIR=/data/cache/targets/squad-receipt-linux-observer
export CARGO_BUILD_JOBS=3
nice -n 15 python3 scripts/e2e/prepare-mcp-data.py

# Native adapter unit tests (no Cargo, no provider calls).
python3 -m unittest discover -s scripts/e2e -p 'test_delete_receipt*py' -v

# Extract the exact retained artifact only after its sidecar verifies.
artifact_dir=/var/tmp/squad-rehearsal-artifacts-0dd4b95f5-linux
(cd "$artifact_dir" && sha256sum -c squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256) &&
proof_dir=$(mktemp -d /var/tmp/squad-linux-receipt-proof.XXXXXX) &&
tar -xJf "$artifact_dir/squad-cli-x86_64-unknown-linux-gnu.tar.xz" -C "$proof_dir"

fixture=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["artifacts"]["fixture"]["path"])' "$CARGO_TARGET_DIR/debug/squad-e2e-tools.json")
companion=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["artifacts"]["companion"]["path"])' "$CARGO_TARGET_DIR/debug/squad-e2e-tools.json")
env -i PATH="$PATH" HOME="$proof_dir" \
  SQUAD_E2E_FIXTURE="$fixture" SQUAD_E2E_MCP_TESTS="$companion" \
  SQUAD_E2E_TOOLS_MANIFEST="$CARGO_TARGET_DIR/debug/squad-e2e-tools.json" \
  SQUAD_E2E_EXPECT_BINARY_SOURCE_COMMIT=0dd4b95f5daa056b899ea27b00b6c35d39b1383c \
  SQUAD_E2E_FILTER='^data-session-delete-receipt-exclusive$' \
  SQUAD_E2E_RESULT="$proof_dir/result.json" \
  python3 scripts/e2e/mcp_data.py "$proof_dir/squad-cli-x86_64-unknown-linux-gnu/squad"
python3 - "$proof_dir/result.json" <<'PYPROOF'
import json,sys
r=json.load(open(sys.argv[1]));key='data-session-delete-receipt-exclusive'
assert r['features'][key]['status']=='PASS',r['features'][key]
assert r['features']['data-e2e-prerequisites']['status']=='PASS'
assert r['binarySha256']=='be759a67525550005d75a6a5426881bb9d7921eeec04f5777dd4f3edc20f88f9'
rows=[x for x in r['deleteSafetyEvidence'] if x['feature']==key and 'exclusiveCreate' in x]
assert len(rows)==1 and rows[0]['observerPlatform']=='linux'
assert all(rows[0][k] is True for k in ('exclusiveCreate','dataUnchangedBeforeOpen','existingReceiptPreserved'))
assert rows[0]['exitCode']!=0
print('Linux supplied-artifact exclusive receipt proof PASS')
PYPROOF
```

Save result.json, console output, native unit logs and the observer SHA-256
recorded in deleteSafetyEvidence. The test reports NEEDS_DEV_BUILD if the loader
did not activate the observer; that is a failed proof, never a pass or exemption.
Direct raw syscalls/static/set-id binaries may bypass LD_PRELOAD; the loaded and
entered markers prevent them silently passing. A missing compiler or unobserved
receipt open also fails. The wrapper handles both glibc ABI symbol spellings; the
actual retained Linux binary must establish which one it uses.

This filtered command is a diagnostic row proof, not full inventory acceptance.
The helper receipt binds current test-helper source; the candidate source/hash
are separately pinned to the retained 0dd4b95f5 artifact. Do not claim those source
commits are equal. A later full release gate must build helpers and shipping
artifacts from one qualified commit, without a filter.

Remove the owned CARGO_TARGET_DIR after the native check and extracted executable
when no longer needed. Keep the original packaged archive and proof results.
