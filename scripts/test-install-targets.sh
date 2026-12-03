#!/usr/bin/env bash
# Offline installer contract tests. No real downloads, credentials or builds.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/bin" "$WORK/assets" "$WORK/home"
export PATH="$WORK/bin:/usr/bin:/bin:/usr/sbin:/sbin" HOME="$WORK/home"
export SQUAD_BASE_URL=https://installer.test/assets SQUAD_VERSION=NEXT_TAG
export TEST_OS=Linux TEST_ARCH=aarch64 TEST_LIBC=glibc TEST_GLIBC=2.28
export TEST_ASSETS="$WORK/assets"
cat > "$WORK/bin/uname" <<'MOCK'
#!/bin/sh
case "$1" in -s) echo "$TEST_OS";; -m) echo "$TEST_ARCH";; esac
MOCK
cat > "$WORK/bin/ldd" <<'MOCK'
#!/bin/sh
case "$TEST_LIBC" in
 glibc|glibc-ldd) echo "ldd (GNU libc) $TEST_GLIBC";;
 glibc-getconf) exit 127;;
 musl) printf 'musl libc (aarch64)\nVersion 1.2.5\n' >&2; exit 1;;
 unknown) echo 'unrecognized libc 9.99';;
esac
MOCK
cat > "$WORK/bin/getconf" <<'MOCK'
#!/bin/sh
case "$TEST_LIBC" in glibc|glibc-getconf) ;; *) exit 1;; esac
echo "glibc $TEST_GLIBC"
MOCK
cat > "$WORK/bin/sysctl" <<'MOCK'
#!/bin/sh
[ "${TEST_ROSETTA:-0}" = 1 ] || exit 1
echo 1
MOCK
cat > "$WORK/bin/curl" <<'MOCK'
#!/bin/bash
set -eu
while [ "$#" -gt 0 ]; do
 case "$1" in -o) dest=$2; shift;; https://*) url=$1;; esac
 shift
done
cp "$TEST_ASSETS/${url##*/}" "$dest"
MOCK
chmod +x "$WORK/bin/"*
passes=0
check_target() {
 local expected=$1 out
 out=$(bash "$ROOT/install.sh" --dry-run --dir "$WORK/dry")
 grep -q "platform:  $expected$" <<< "$out"
 [ ! -e "$WORK/dry" ]
 passes=$((passes + 1))
}
for TEST_ARCH in aarch64 arm64 x86_64 amd64; do
 export TEST_ARCH
 case "$TEST_ARCH" in aarch64|arm64) arch=aarch64; baseline=2.28;; *) arch=x86_64; baseline=2.35;; esac
 export TEST_LIBC=glibc TEST_GLIBC=$baseline
 check_target "$arch-unknown-linux-gnu"
 export TEST_GLIBC=2.27
 check_target "$arch-unknown-linux-musl"
 export TEST_GLIBC=3.0
 check_target "$arch-unknown-linux-gnu"
 export TEST_LIBC=musl
 check_target "$arch-unknown-linux-musl"
done
# Modern glibc can explicitly exercise the portable static artifact.
export TEST_ARCH=aarch64 TEST_LIBC=glibc TEST_GLIBC=2.99
out=$(bash "$ROOT/install.sh" --musl --dry-run --dir "$WORK/musl-explicit")
grep -q 'platform:  aarch64-unknown-linux-musl$' <<< "$out"
passes=$((passes + 1))
# Either standard probe can identify glibc when the other is unavailable.
export TEST_ARCH=aarch64 TEST_GLIBC=2.28
for TEST_LIBC in glibc-ldd glibc-getconf; do
 export TEST_LIBC
 check_target aarch64-unknown-linux-gnu
done
# No guessing from arbitrary version text; unknown libc must fail before download.
export TEST_ARCH=aarch64 TEST_LIBC=unknown
if out=$(bash "$ROOT/install.sh" --dry-run --dir "$WORK/unknown" 2>&1); then
 echo 'FAIL: unknown libc accepted' >&2; exit 1
fi
grep -q 'Could not identify' <<< "$out"
grep -q 'Choose a path' <<< "$out"
[ ! -e "$WORK/unknown" ]
passes=$((passes + 1))
export TEST_OS=Darwin TEST_ARCH=arm64
check_target aarch64-apple-darwin
export TEST_ARCH=x86_64 TEST_ROSETTA=1
check_target aarch64-apple-darwin
export TEST_OS=Linux TEST_ARCH=armv7l
if bash "$ROOT/install.sh" --dry-run > "$WORK/unsupported" 2>&1; then exit 1; fi
grep -q 'no prebuilt release' "$WORK/unsupported"
passes=$((passes + 1))
# Full install and atomic checksum rejection for each Linux artifact.
for target in aarch64-unknown-linux-gnu aarch64-unknown-linux-musl x86_64-unknown-linux-gnu x86_64-unknown-linux-musl; do
 export TEST_ARCH=${target%%-*} TEST_LIBC=${target##*-} TEST_GLIBC=2.99
 [ "$TEST_LIBC" != gnu ] || export TEST_LIBC=glibc
 package="squad-cli-$target"
 mkdir -p "$WORK/package/$package"
 printf '#!/bin/sh\necho "squad test-fixture"\n' > "$WORK/package/$package/squad"
 tar -cJf "$WORK/assets/$package.tar.xz" -C "$WORK/package" "$package"
 sha256sum "$WORK/assets/$package.tar.xz" > "$WORK/assets/$package.tar.xz.sha256"
 dir="$WORK/install-$target"
 bash "$ROOT/install.sh" --dir "$dir" > "$WORK/install.log"
 [ "$("$dir/squad" --version)" = 'squad test-fixture' ]
 printf 'corrupt' >> "$WORK/assets/$package.tar.xz"
 if out=$(bash "$ROOT/install.sh" --dir "$dir" 2>&1); then exit 1; fi
 grep -q 'checksum mismatch' <<< "$out"
 [ "$("$dir/squad" --version)" = 'squad test-fixture' ]
 [ "$(ls -A "$dir")" = squad ]
 # A broken checksum sidecar and a missing asset also leave the old binary intact.
 printf '' > "$WORK/assets/$package.tar.xz.sha256"
 if out=$(bash "$ROOT/install.sh" --dir "$dir" 2>&1); then exit 1; fi
 grep -q 'no SHA-256 checksum in the release sidecar' <<< "$out"
 [ "$("$dir/squad" --version)" = 'squad test-fixture' ]
 [ "$(ls -A "$dir")" = squad ]
 rm "$WORK/assets/$package.tar.xz"
 if out=$(bash "$ROOT/install.sh" --dir "$dir" 2>&1); then exit 1; fi
 grep -q 'This tag may not provide' <<< "$out"
 [ "$("$dir/squad" --version)" = 'squad test-fixture' ]
 [ "$(ls -A "$dir")" = squad ]
 # An executable that fails at startup must never replace a working binary.
 printf '#!/bin/sh\nexit 127\n' > "$WORK/package/$package/squad"
 tar -cJf "$WORK/assets/$package.tar.xz" -C "$WORK/package" "$package"
 sha256sum "$WORK/assets/$package.tar.xz" > "$WORK/assets/$package.tar.xz.sha256"
 if out=$(bash "$ROOT/install.sh" --dir "$dir" 2>&1); then exit 1; fi
 grep -q 'Existing installation preserved' <<< "$out"
 [ "$("$dir/squad" --version)" = 'squad test-fixture' ]
 [ "$(ls -A "$dir")" = squad ]
 passes=$((passes + 5))
done
# setup.sh must accept both ARM64 names. Stop before config or toolchain changes.
cat > "$WORK/bin/rustup" <<'MOCK'
#!/bin/sh
echo 'fixture: stopped before toolchain install' >&2
exit 90
MOCK
chmod +x "$WORK/bin/rustup"
export CARGO_HOME="$WORK/empty-cargo"
for prerequisite in cc make pkg-config git; do
 printf '#!/bin/sh\nexit 0\n' > "$WORK/bin/$prerequisite"
 chmod +x "$WORK/bin/$prerequisite"
done
# Package manager discovery is allowed, but no fixture may install packages.
printf '#!/bin/sh\nexit 92\n' > "$WORK/bin/apt-get"
chmod +x "$WORK/bin/apt-get"
for TEST_ARCH in aarch64 arm64; do
 export TEST_ARCH
 if out=$(bash "$ROOT/setup.sh" --yes --no-build 2>&1); then exit 1; fi
 grep -q "Platform: Linux/$TEST_ARCH; package manager:" <<< "$out"
 grep -q 'fixture: stopped before toolchain install' <<< "$out"
 passes=$((passes + 1))
done
printf 'PASS: %s offline target, install, checksum and setup checks\n' "$passes"
