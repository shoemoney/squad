#!/usr/bin/env bash
# Checks install.sh: syntax, shellcheck (when installed), the checksum sidecar
# reader, and real runs against a made-up release.
# The stand-in commands are single-quoted on purpose, and installer has no
# arguments for a plain install.
# shellcheck disable=SC2016,SC2119,SC2120,SC2329
set -euo pipefail
cd "$(dirname "$0")/.."
bash -n install.sh
if command -v shellcheck >/dev/null 2>&1; then shellcheck -S warning install.sh; fi

# Load only checksum_from_file and die, never run main.
eval "$(sed -n '/^die() {/,/^}/p;/^checksum_from_file() {/,/^}/p' install.sh)"
# shellcheck disable=SC2034 # die reads these
RED="" RESET=""
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
a=$(printf 'a%.0s' $(seq 64))
b=$(printf 'b%.0s' $(seq 64))

printf '# comment\n%s *squad-other.tar.xz\n%s  squad-cli-x.tar.xz\n' "$a" "$b" > "$tmp"
[ "$(checksum_from_file "$tmp" squad-cli-x.tar.xz)" = "$b" ] || { echo "FAIL: picked the wrong archive's hash"; exit 1; }

printf '%s *squad-other.tar.xz\n' "$a" > "$tmp"
if (checksum_from_file "$tmp" squad-cli-x.tar.xz) >/dev/null 2>&1; then echo "FAIL: used another archive's hash"; exit 1; fi

printf '%s\n' "$a" > "$tmp"
[ "$(checksum_from_file "$tmp" squad-cli-x.tar.xz)" = "$a" ] || { echo "FAIL: bare hash refused"; exit 1; }
# Everything below runs the real installer against a made-up release in a throwaway home.
# The real path: on a Mac the temporary folder is reached through a link.
work=$(cd "$(mktemp -d)" && pwd -P)
server=""
# shellcheck disable=SC2329 # called by the trap
finish() {
  [ -z "$server" ] || kill "$server" 2>/dev/null || true
  rm -rf "$work" "$tmp"
}
trap finish EXIT
mkdir -p "$work/libc" "$work/fake" "$work/cwd" "$work/home"
# The musl loader lives in /lib; point this copy at a folder the tests control.
sed "s|/lib/ld-musl-|$work/libc/ld-musl-|" install.sh >"$work/install.sh"

fail() {
  echo "FAIL: $*"
  [ ! -f "$work/out" ] || sed 's/^/  | /' "$work/out"
  exit 1
}
said() { grep -qF -- "$1" "$work/out"; }
# fake <command> <body>: a stand-in that comes first on PATH.
fake() {
  printf '#!/bin/sh\n%s\n' "$2" >"$work/fake/$1"
  chmod +x "$work/fake/$1"
}
unfake() { rm -f "$work/fake/"*; }
new_home() {
  rm -rf "${work:?}/home" "${work:?}/cwd"
  mkdir -p "$work/home" "$work/cwd"
}
# installer [args]: output lands in $work/out. MIRROR and MODIFY override the defaults.
installer() {
  (cd "$work/cwd" && env -i HOME="$work/home" PATH="$work/fake:/usr/bin:/bin" SHELL=/bin/bash TMPDIR="$work" \
    SQUAD_BASE_URL="${MIRROR-file://$work/mirror}" SQUAD_INSTALL_ALLOW_INSECURE=1 SQUAD_MODIFY_PATH="${MODIFY:-0}" \
    bash "$work/install.sh" "$@") >"$work/out" 2>&1
}
# release <version> [script body]: what the mirror serves.
release() {
  local target name
  rm -rf "$work/mirror" "$work/pack"
  mkdir -p "$work/mirror"
  for target in x86_64-unknown-linux-gnu aarch64-apple-darwin; do
    name="squad-cli-$target"
    mkdir -p "$work/pack/$name"
    printf '#!/bin/sh\n%s\n' "${2:-echo squad $1}" >"$work/pack/$name/squad"
    chmod +x "$work/pack/$name/squad"
    tar -cJf "$work/mirror/$name.tar.xz" -C "$work/pack" "$name"
    if command -v sha256sum >/dev/null 2>&1; then
      (cd "$work/mirror" && sha256sum "$name.tar.xz" >"$name.tar.xz.sha256")
    else
      (cd "$work/mirror" && shasum -a 256 "$name.tar.xz" >"$name.tar.xz.sha256")
    fi
  done
}

# J1: a machine with no release gets build steps that work.
refused() {
  if installer; then fail "$1: installed anyway"; fi
  ! said setup.sh || fail "$1: points at the deleted setup.sh"
  said "cargo install --locked --path crates/squad-cli" || fail "$1: no build steps"
  said "(recommended)" || fail "$1: no recommended choice"
}
[ -f crates/squad-cli/Cargo.toml ] || fail "the build steps name a folder that is gone"
fake uname 'case "$1" in -s) echo Linux ;; -m) echo riscv64 ;; esac'
refused "unsupported system"
fake uname 'case "$1" in -s) echo Linux ;; -m) echo x86_64 ;; esac'
fake ldd 'echo "musl libc (x86_64)"'
refused "musl"
fake ldd 'echo "ldd (GNU libc) 2.31"'
refused "old glibc"
unfake

# J2: musl tools on a glibc machine are not a musl machine.
release 1.0.0
new_home
touch "$work/libc/ld-musl-x86_64.so.1"
fake uname 'case "$1" in -s) echo Linux ;; -m) echo x86_64 ;; esac'
fake ldd 'echo "ldd (Ubuntu GLIBC 2.43) 2.43"'
installer || fail "glibc machine with musl tools was refused"
fake ldd 'echo "musl libc (x86_64)" >&2; exit 1'
if installer; then fail "musl machine was accepted"; fi
said "musl system" || fail "musl machine: wrong reason"
# With no ldd at all, the loader file is the only clue.
(
  eval "$(sed -n '/^have() {/p;/^check_linux_libc() {/,/^}/p' "$work/install.sh")"
  refuse() { echo "refused: $1"; exit 3; }
  need() { echo "need $1"; exit 4; }
  PATH="$work/none" check_linux_libc
) >"$work/out" 2>&1 || true
said "musl system" || fail "no ldd but a musl loader: not treated as musl"
rm "$work/libc/"ld-musl-*
unfake

# J3: a release that cannot start never replaces a working one.
new_home
dest="$work/home/.local/bin/squad"
release 1.0.0
installer || fail "first install"
release 2.0.0 'echo "cannot load" >&2; exit 127'
if installer; then fail "a broken release was installed"; fi
! said "Installed squad" || fail "broken release: claims success"
[ "$("$dest" --version)" = "squad 1.0.0" ] || fail "broken release: the working copy was lost"
said "cannot load" || fail "broken release: does not say why"
[ -z "$(find "$work/home/.local/bin" -name '.squad.new.*')" ] || fail "broken release: left a staged file"
# A broken copy that is already there can still be dealt with.
printf '#!/bin/sh\nexit 127\n' >"$dest"
if installer --uninstall; then fail "uninstall removed a file it cannot identify"; fi
said "rm -- $dest" || fail "uninstall: no way to remove a broken copy"
said "(recommended)" || fail "uninstall: no recommended choice"

# J4: a profile with no final new line keeps its last line.
release 1.0.0
new_home
rc="$work/home/.bashrc"
[ "$(uname -s)" != Darwin ] || rc="$work/home/.bash_profile"
printf 'alias ll="ls -l"' >"$rc"
MODIFY=1 installer || fail "install with a PATH change"
grep -qx 'alias ll="ls -l"' "$rc" || fail "the last profile line was glued to the PATH line"
grep -q '^export PATH=' "$rc" || fail "the PATH line is not on its own line"

# J5: PATH only ever gets a full folder.
new_home
rc="$work/home/.bashrc"
[ "$(uname -s)" != Darwin ] || rc="$work/home/.bash_profile"
MODIFY=1 installer --dir bin || fail "install into a relative folder"
grep -qF "export PATH=$(cd "$work/cwd" && pwd)/bin:" "$rc" || fail "a relative folder went on PATH"
installer --uninstall --dir=./bin || fail "uninstall from a relative folder"
[ ! -e "$work/cwd/bin/squad" ] || fail "uninstall from a relative folder: still there"
for arg in '--dir=~/bin' '--dir=~'; do
  if installer "$arg"; then fail "$arg was accepted"; fi
  [ ! -e "$work/cwd/~" ] || fail "$arg made a folder named ~"
  said '$HOME' || fail "$arg: no hint"
done

# J8: a mirror cannot swap in another version.
new_home
release 1.0.0
installer --version 1.0.0 || fail "the asked-for version was refused"
if installer --version 9.9.9; then fail "asked for 9.9.9 and got 1.0.0"; fi
said "you asked for squad 9.9.9, but the download is squad 1.0.0" || fail "wrong version: does not name both"
said "(recommended)" || fail "wrong version: no recommended choice"
release 2.0.0
if installer --version v3.0.0; then fail "wrong version was installed over a working copy"; fi
[ "$("$work/home/.local/bin/squad" --version)" = "squad 1.0.0" ] || fail "wrong version replaced the working copy"

# J9: a dry run never goes online.
new_home
fake curl 'echo called >>"$HOME/online"; exit 6'
fake wget 'echo called >>"$HOME/online"; exit 4'
MIRROR="" installer --dry-run || fail "dry run failed with no connection"
[ ! -e "$work/home/online" ] || fail "dry run went online"
said "latest release" || fail "dry run: does not say which release"
said "releases/latest/download/squad-cli-" || fail "dry run: wrong download address"
unfake

# J12: a server that stops sending does not hang the installer.
new_home
cat >"$work/stall.py" <<'EOF'
import socket, sys, threading
s = socket.socket()
s.bind(("127.0.0.1", 0))
s.listen(16)
with open(sys.argv[1], "w") as f:
    f.write(str(s.getsockname()[1]))
while True:
    c, _ = s.accept()
    c.recv(4096)
    c.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 100000\r\n\r\nx")
    # Hang up in the end, so that a broken installer fails here and does not hang.
    threading.Timer(25, c.shutdown, [socket.SHUT_RDWR]).start()
EOF
python3 -I "$work/stall.py" "$work/port" &
server=$!
for _ in $(seq 100); do
  [ ! -s "$work/port" ] || break
  sleep 0.1
done
[ -s "$work/port" ] || fail "the stalling server did not start"
# The same installer with a 2 second limit and no retries, so the test is quick.
cp "$work/install.sh" "$work/install.full"
sed -e 's/--speed-time 30/--speed-time 2/' -e 's/--retry 3/--retry 0/' "$work/install.full" >"$work/install.sh"
started_at=$SECONDS
if MIRROR="http://127.0.0.1:$(cat "$work/port")" installer; then fail "a stalled download succeeded"; fi
[ $((SECONDS - started_at)) -lt 20 ] || fail "a stalled download did not give up"
said "download failed" || fail "stalled download: wrong message"
cp "$work/install.full" "$work/install.sh"
grep -q -- '--speed-time 30' install.sh || fail "the stall limit is not 30 seconds"
[ "$(grep -c 'wget --no-config' install.sh)" = "$(grep 'wget --no-config' install.sh | grep -c -- '--timeout=30')" ] ||
  fail "a wget call has no time limit"

# J13: install, upgrade, bad download and uninstall, start to finish.
new_home
dest="$work/home/.local/bin/squad"
release 1.0.0
installer || fail "install"
[ "$("$dest" --version)" = "squad 1.0.0" ] || fail "install: wrong binary"
mkdir -p "$work/home/.config/squad"
: >"$work/home/.config/squad/.env"
release 1.1.0
installer || fail "upgrade"
[ "$("$dest" --version)" = "squad 1.1.0" ] || fail "upgrade: the old binary is still there"
release 1.2.0
for archive in "$work/mirror/"*.tar.xz; do printf x >>"$archive"; done
if installer; then fail "a damaged download was installed"; fi
said "checksum mismatch" || fail "damaged download: wrong reason"
rm "$work/mirror/"*
if installer; then fail "a missing download was installed"; fi
said "download failed" || fail "missing download: wrong reason"
[ "$("$dest" --version)" = "squad 1.1.0" ] || fail "a bad download damaged the working copy"
installer --uninstall || fail "uninstall"
[ ! -e "$dest" ] || fail "uninstall: still there"
[ -f "$work/home/.config/squad/.env" ] || fail "uninstall: removed the config"
printf '#!/bin/sh\necho something-else\n' >"$dest"
chmod +x "$dest"
if installer --uninstall; then fail "uninstall removed another program"; fi
[ -f "$dest" ] || fail "uninstall removed another program"

# A wrong version from GitHub gets advice about releases, not about mirrors.
new_home
release 1.0.0
fake curl 'while [ $# -gt 1 ]; do
  [ "$1" != -o ] || out=$2
  shift
done
cp "$TMPDIR/mirror/${1##*/}" "$out"'
if MIRROR="" installer --version 9.9.9; then fail "GitHub download: the wrong version was installed"; fi
said "you asked for squad 9.9.9" || fail "GitHub download: wrong reason"
! grep -qE 'SQUAD_BASE_URL|mirror' "$work/out" || fail "GitHub download: advice about a mirror"
said "(recommended)" || fail "GitHub download: no recommended choice"
said "github.com/shoemoney/squad/releases" || fail "GitHub download: does not say where the releases are"
unfake
if installer --version 9.9.9; then fail "mirror: the wrong version was installed"; fi
said SQUAD_BASE_URL || fail "mirror: no advice about the mirror"

# A warning above the ldd answer changes nothing.
release 1.0.0
new_home
fake uname 'case "$1" in -s) echo Linux ;; -m) echo x86_64 ;; esac'
fake ldd 'echo "warning: cannot change locale" >&2; echo "musl libc (x86_64)" >&2; exit 1'
if installer; then fail "musl behind a warning was accepted"; fi
said "musl system" || fail "musl behind a warning: wrong reason"
fake ldd 'echo "warning: libfoo.so.9.9 cannot be preloaded" >&2; echo "ldd (GNU libc) 2.31"'
if installer; then fail "old glibc behind a warning was accepted"; fi
said "glibc 2.31" || fail "old glibc behind a warning: wrong version read"
# No glibc version at all: the loader file decides.
touch "$work/libc/ld-musl-x86_64.so.1"
fake ldd 'echo "cannot tell" >&2; exit 1'
if installer; then fail "no glibc version and a musl loader was accepted"; fi
said "musl system" || fail "no glibc version and a musl loader: wrong reason"
# A glibc answer wins over a warning that names a musl path.
fake ldd 'echo "warning: /usr/lib/x86_64-linux-musl/x.so ignored" >&2; echo "ldd (GNU libc) 2.43"'
installer || fail "glibc machine with a warning that names musl was refused"
rm "$work/libc/"ld-musl-*
unfake

# The curl that macOS ships can exit 0 after a failed download with --retry.
new_home
release 1.0.0
fake curl 'exit 0'
if installer; then fail "a download that wrote nothing was installed"; fi
said "download failed" || fail "curl reported success for nothing: wrong reason"
unfake

echo "install.sh checks passed"
