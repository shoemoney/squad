#!/usr/bin/env bash
# Exercise destructive cleanup boundaries without mounting or requiring sudo.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
helper="$root/scripts/ci-nextest-with-tmpfs.sh"
mkdir -p "$fixture/empty/squad-nextest-tmpfs.empty"
RUNNER_TEMP="$fixture/empty" "$helper" --cleanup-stale
[[ ! -e "$fixture/empty/squad-nextest-tmpfs.empty" ]]

# A later successful rmdir must not hide an earlier failure inside a function.
mkdir -p "$fixture/nonempty/squad-nextest-tmpfs.a-keep" "$fixture/nonempty/squad-nextest-tmpfs.z-empty"
printf 'preserve\n' > "$fixture/nonempty/squad-nextest-tmpfs.a-keep/marker"
if RUNNER_TEMP="$fixture/nonempty" "$helper" --cleanup-stale > "$fixture/out" 2>&1; then
    echo 'Scratch cleanup hid the nonempty-directory failure.' >&2
    exit 1
fi
[[ -f "$fixture/nonempty/squad-nextest-tmpfs.a-keep/marker" ]]
[[ -d "$fixture/nonempty/squad-nextest-tmpfs.z-empty" ]]
grep -q 'Next steps:' "$fixture/out"

# Prefix-matching symlinks must never be passed to mountpoint or umount.
mkdir -p "$fixture/symlinks" "$fixture/other" "$fixture/bin"
printf 'preserve\n' > "$fixture/other/marker"
ln -s "$fixture/other" "$fixture/symlinks/squad-nextest-tmpfs.link"
cat > "$fixture/bin/mountpoint" <<'MOCK'
#!/usr/bin/env bash
printf 'mountpoint called\n' >> "$SCRATCH_TEST_CALLS"
exit 0
MOCK
cat > "$fixture/bin/sudo" <<'MOCK'
#!/usr/bin/env bash
printf 'sudo called\n' >> "$SCRATCH_TEST_CALLS"
exit 1
MOCK
chmod +x "$fixture/bin/mountpoint" "$fixture/bin/sudo"
RUNNER_TEMP="$fixture/symlinks" SCRATCH_TEST_CALLS="$fixture/calls" PATH="$fixture/bin:$PATH" "$helper" --cleanup-stale
[[ ! -e "$fixture/calls" ]]
[[ -L "$fixture/symlinks/squad-nextest-tmpfs.link" ]]
[[ -f "$fixture/other/marker" ]]
echo 'Scratch cleanup passed: empty directories, failure propagation and symlink isolation.'
