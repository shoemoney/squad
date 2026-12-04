#!/usr/bin/env bash
# Squad installer: downloads the latest release for this machine, verifies its
# SHA-256 checksum and puts one binary, `squad`, in ~/.local/bin. No sudo.
#
#   curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
#   wget -qO- https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
#
# Definitions perform no installation. The final compound command must be
# complete, including its arguments and closing brace, before main can run.

retry_has_opaque_run() (
  # POSIX syntax: this helper also runs before the Bash guard under dash.
  squad_scan=$1 squad_run=0
  while [ -n "$squad_scan" ]; do
    squad_char=${squad_scan%"${squad_scan#?}"}
    squad_scan=${squad_scan#?}
    case "$squad_char" in
      [a-zA-Z0-9_-]) squad_run=$((squad_run + 1)) ;;
      *) squad_run=0 ;;
    esac
    [ "$squad_run" -lt 32 ] || return 0
  done
  return 1
)

safe_retry_arg() {
  case "$1" in
    *ghp_*|*github_pat_*|*gho_*|*ghu_*|*ghs_*|*ghr_*|*sk-*|*[Bb][Ee][Aa][Rr][Ee][Rr]*|*eyJ*.*.*|*[Tt][Oo][Kk][Ee][Nn]=*|*[Ss][Ee][Cc][Rr][Ee][Tt]=*|*[Pp][Aa][Ss][Ss][Ww][Oo][Rr][Dd]=*|*[Kk][Ee][Yy]=*)
      printf '%s' '[REDACTED: re-enter locally]'; return ;;
    *://*) printf '%s' '[REDACTED URL: re-enter locally]'; return ;;
  esac
  if retry_has_opaque_run "$1"; then
    printf '%s' '[REDACTED: re-enter locally]'; return
  fi
  case "$1" in
    *=*) safe_retry_arg "${1%%=*}"; printf '='; safe_retry_arg "${1#*=}" ;;
    *[!a-zA-Z0-9_.+-]*) printf '%s' "$1" ;;
    *) if [ "${#1}" -ge 24 ]; then printf '%s' '[REDACTED: re-enter locally]'; else printf '%s' "$1"; fi ;;
  esac
}

retry_environment() {
  printf '%s\n' 'Before retrying, set again any temporary environment variables you used: SQUAD_VERSION, SQUAD_BASE_URL, SQUAD_EXPECTED_ARCHIVE_SHA256, SQUAD_INSTALL_DIR, SQUAD_MODIFY_PATH, HOME, PATH, SHELL, NO_COLOR. Values and credentials are not echoed; re-enter redacted arguments locally.' >&2
}

if [ -z "${BASH_VERSION:-}" ]; then
  posix_quote() {
    printf "'"
    while :; do
      case "$1" in
        *"'"*) printf '%s' "${1%%\'*}" "'\\''"; set -- "${1#*\'}" ;;
        *) printf "%s'" "$1"; break ;;
      esac
    done
  }
  printf '%s\n' 'Bash is required; nothing was changed.' >&2
  printf '%s' 'A — Retry with Bash (recommended): ' >&2
  if [ -f "$0" ]; then
    printf 'bash ' >&2
    posix_quote "$(safe_retry_arg "$0")" >&2
  else
    printf '%s' 'curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash -s --' >&2
  fi
  for squad_arg in "$@"; do printf ' ' >&2; posix_quote "$(safe_retry_arg "$squad_arg")" >&2; done
  printf '\n' >&2
  retry_environment
  printf '\n%s\n' 'B — Cancel: leave the existing installation unchanged.' >&2
  exit 1
fi

# Arm recovery before parsing the remaining stream. A truncated compound main
# never enters installation, but Bash still runs this EXIT handler on EOF error.
SQUAD_INSTALLER_ENTERED=0
squad_retry_arg=""
trap 'if [ "$SQUAD_INSTALLER_ENTERED" = 0 ]; then
  printf "%s\n" "The installer stream ended or could not be parsed; nothing was installed." "A — Download the complete installer and retry with Bash (recommended):" >&2
  printf "%s" "    curl -fSLo install.sh https://raw.githubusercontent.com/shoemoney/squad/main/install.sh && bash install.sh" >&2
  for squad_retry_arg in "$@"; do printf " %q" "$(safe_retry_arg "$squad_retry_arg")" >&2; done
  printf "\n" >&2
  retry_environment
  printf "\n%s\n" "B — Stop; keep existing installations unchanged and delete any incomplete install.sh download." >&2
  exit 2
fi' EXIT

set -euo pipefail

REPO="shoemoney/squad"
MIN_GLIBC="2.35"

DRY_RUN=0
UNINSTALL=0
ALLOW_DOWNGRADE=0
FORCE_UNINSTALL=0
EXPLICIT_DIR=0
VERSION="${SQUAD_VERSION:-}"
INSTALL_DIR="${SQUAD_INSTALL_DIR:-}"
BASE_URL="${SQUAD_BASE_URL:-}"
TMP=""
STAGED=""
FETCH=""

setup_colour() {
  BOLD="" RED="" GREEN="" YELLOW="" RESET=""
  if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-dumb}" != "dumb" ]; then
    BOLD=$(printf '\033[1m')
    RED=$(printf '\033[31m')
    GREEN=$(printf '\033[32m')
    YELLOW=$(printf '\033[33m')
    RESET=$(printf '\033[0m')
  fi
}

say() { printf '%s\n' "$*"; }
# Here-documents without a dependency on cat (also used by --help).
lines() { local line; while IFS= read -r line || [ -n "$line" ]; do say "$line"; done; }
ok() { printf '%s%s%s\n' "$GREEN" "$*" "$RESET"; }
warn() {
  printf '%s%s%s\n' "$YELLOW" "$*" "$RESET" >&2
  case "$*" in
    *"cannot update"*|*"could not append"*)
      lines >&2 <<'EOF'
A — Add the following PATH line manually (recommended).
B — Fix profile permissions/space and retry with SQUAD_MODIFY_PATH=1.
C — Keep the profile unchanged and run Squad by its full path.
EOF
      ;;
  esac
}
die() {
  printf '%serror:%s %s\n' "$RED" "$RESET" "$*" >&2
  case "$*" in *"(recommended)"*) ;; *) recovery_choices "$*" ;; esac
  exit 1
}

recovery_choices() {
  case "$1" in
    *"download failed"*|*"latest release"*) lines >&2 <<'EOF'
A — Check the connection/proxy and retry (recommended).
B — Select a published release with --version TAG.
C — Cancel; keep any existing copy.
EOF
      ;;
    *checksum*|*SHA-256*) lines >&2 <<'EOF'
A — Download again from the trusted release source (recommended).
B — Choose another published --version TAG; never bypass verification.
C — Cancel; nothing installed.
EOF
      ;;
    *"need "*|*"before installing"*) lines >&2 <<'EOF'
A — Install or restore the named prerequisites, then retry (recommended).
B — Cancel; nothing installed.
EOF
      ;;
    *"unpack"*|*"archive did not contain"*) lines >&2 <<'EOF'
A — Check free space and tar/xz support, then retry (recommended).
B — Choose another published --version TAG.
C — Cancel; keep any existing copy.
EOF
      ;;
    *"--dir"*|*"directory"*|*"replace"*|*"permissions"*|*"write"*) lines >&2 <<'EOF'
A — Choose a writable, executable --dir path (recommended).
B — Inspect permissions and free space before retrying.
C — Cancel; keep existing files.
EOF
      ;;
    *) lines >&2 <<'EOF'
A — Inspect the reported problem and --help before retrying (recommended).
B — Cancel; keep existing files.
EOF
      ;;
  esac
}

cleanup() {
  [ -n "$STAGED" ] && rm -f "$STAGED"
  [ -n "$TMP" ] && rm -rf "$TMP"
  return 0
}

usage() {
  lines <<'EOF'
Squad installer

Usage: install.sh [options]

  --version <tag>   Install a specific release, for example TAG
                    (same as SQUAD_VERSION=TAG). Default: the latest release.
  --dir <path>      Install into this directory
                    (same as SQUAD_INSTALL_DIR). Default: ~/.local/bin
  --dry-run         Print what would happen. Downloads and changes nothing.
  --uninstall       Remove the squad binary from the install directory.
                    Your config, key and data are left alone.
  --allow-downgrade Replace a newer/unknown existing version after your backup.
  --force-uninstall With --uninstall --dir, remove a confirmed regular Squad file
                    even if its version probe fails. Never removes package links.
  --help            Show this help.

Environment:
  SQUAD_VERSION       Release tag to install.
  SQUAD_INSTALL_DIR   Install directory.
  SQUAD_MODIFY_PATH=1 Add the install directory to your shell's rc file when it
                      is not on PATH. Without it, the exact line is printed.
  SQUAD_BASE_URL      Directory URL that holds the release assets (a mirror).
  SQUAD_EXPECTED_ARCHIVE_SHA256  Optional independently pinned archive digest.
SQUAD_INSTALL_RECEIPT  Optional new absolute file for the installed archive SHA-256.
  NO_COLOR            Turn off colour.

Supported: macOS on Apple silicon (arm64) and Linux x86_64 with glibc 2.35 or
newer. Other platforms have no verified build. Linux ARM64 and musl builds
are planned for 2.0. Advanced manual source compilation is unverified:
  https://github.com/shoemoney/squad/blob/main/docs/install.md#from-source

Piped, with arguments:
  curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash -s -- --version TAG
EOF
}

parse_args() {
  while [ $# -gt 0 ]; do
    case "$1" in
      --help | -h)
        usage
        exit 0
        ;;
      --version)
        [ $# -ge 2 ] || die "--version needs a tag, for example --version TAG"
        VERSION="$2"
        shift
        ;;
      --version=*) VERSION="${1#--version=}" ;;
      --dir)
        [ $# -ge 2 ] || die "--dir needs a path"
        EXPLICIT_DIR=1
        INSTALL_DIR="$2"
        shift
        ;;
      --dir=*) EXPLICIT_DIR=1; INSTALL_DIR="${1#--dir=}" ;;
      --dry-run) DRY_RUN=1 ;;
      --uninstall) UNINSTALL=1 ;;
      --allow-downgrade) ALLOW_DOWNGRADE=1 ;;
      --force-uninstall) FORCE_UNINSTALL=1 ;;
      *) die "unknown option: $1 (try --help)" ;;
    esac
    shift
  done
}

have() { command -v "$1" >/dev/null 2>&1; }

need() {
  have "$1" && return 0
  local packages
  case "$1" in
    curl|wget) packages="Debian/Ubuntu: apt-get install $1 ca-certificates; Fedora/Rocky: dnf install $1 ca-certificates; openSUSE: zypper install $1 ca-certificates; Arch: pacman -S $1 ca-certificates; macOS: use the system curl" ;;
    tar) packages="Debian/Ubuntu: apt-get install tar; Fedora/Rocky: dnf install tar; openSUSE: zypper install tar; Arch: pacman -S tar; macOS: restore the system tar" ;;
    xz) packages="Debian/Ubuntu: apt-get install xz-utils; Fedora/Rocky: dnf install xz; openSUSE: zypper install xz; Arch: pacman -S xz; macOS: restore the system /usr/bin/tar, which reads .xz itself" ;;
    ldd) packages="Debian/Ubuntu: apt-get install libc-bin; Fedora/Rocky: dnf install glibc-common; openSUSE: zypper install glibc-tools; Arch: pacman -S glibc" ;;
    sysctl) packages="macOS: restore the system /usr/sbin/sysctl or include /usr/sbin in PATH" ;;
    *) packages="Debian/Ubuntu: apt-get install coreutils; Fedora/Rocky: dnf install coreutils; openSUSE: zypper install coreutils; Arch: pacman -S coreutils; macOS: restore the standard system utilities" ;;
  esac
  die "need $1 before installing Squad. Install its package ($packages), then rerun this command. Nothing was downloaded or installed."
}

preflight() {
  local tool
  for tool in mkdir mktemp rm cp mv chmod tar; do need "$tool"; done
  # A tar built on libarchive with liblzma (the macOS system tar) unpacks .tar.xz
  # by itself; a stock Mac has no xz command. Every other tar needs the xz program.
  case "$(tar --version 2>/dev/null)" in
    *liblzma*) ;;
    *) need xz ;;
  esac
  if ! have sha256sum && ! have shasum; then
    die "need sha256sum or shasum to verify downloads. Install coreutils (Debian/Ubuntu: apt-get install coreutils; Fedora/Rocky: dnf install coreutils; openSUSE: zypper install coreutils; Arch: pacman -S coreutils), or restore macOS /usr/bin/shasum. Nothing was downloaded or installed."
  fi
}

pick_fetcher() {
  if have curl; then
    FETCH=curl
  elif have wget; then
    FETCH=wget
  else
    need curl
  fi
}

# download <url> <dest>
download() {
  if [ "$FETCH" = curl ]; then
    curl -fsSL --retry 3 --connect-timeout 20 -o "$2" "$1"
  else
    wget -q --tries=3 --timeout=30 -O "$2" "$1"
  fi
}

# Prints the platform triple that has a release build, or exits with a message.
detect_target() {
  local os arch
  need uname
  os=$(uname -s) || die "cannot determine the OS with uname -s. Check your system utilities, then retry."
  arch=$(uname -m) || die "cannot determine the architecture with uname -m. Check your system utilities, then retry."

  case "$os" in
    Darwin)
      # An x86_64 shell on Apple silicon is Rosetta: the machine is still arm64.
      if [ "$arch" = x86_64 ]; then
        need sysctl
        if [ "$(sysctl -in hw.optional.arm64 2>/dev/null || true)" = 1 ]; then arch=arm64; fi
      fi
      case "$arch" in
        arm64 | aarch64) echo "aarch64-apple-darwin"; return 0 ;;
      esac
      ;;
    Linux)
      case "$arch" in
        x86_64 | amd64)
          check_linux_libc
          echo "x86_64-unknown-linux-gnu"
          return 0
          ;;
      esac
      ;;
  esac
  unsupported "$os" "$arch"
}

unsupported() {
  lines >&2 <<EOF
Squad has no prebuilt release for $1 on $2.

Prebuilt releases exist for:
  - macOS on Apple silicon (arm64)
  - Linux x86_64 with glibc $MIN_GLIBC or newer

There is no verified build for this platform. Linux ARM64 and musl builds are
planned for 2.0. Intel Mac and Windows/Git Bash are unverified.
A — Use a supported machine/distribution (recommended).
B — Advanced manual source compilation is unverified; check prerequisites:
    https://github.com/$REPO/blob/main/docs/install.md#from-source
C — Cancel; nothing installed.
EOF
  exit 1
}

probe_linux_libc() (
  # Fixed system paths win over PATH. Tests virtualize only these roots; the
  # normal installer/setup never requires a fixture or a companion script.
  local system_root="${SQUAD_TEST_SYSTEM_ROOT:-}" probe="" timer="" candidate
  local first="" _discard="" probe_status
  for candidate in "$system_root/usr/bin/ldd" "$system_root/bin/ldd"; do
    if [ -e "$candidate" ] || [ -L "$candidate" ]; then probe=$candidate; break; fi
  done
  if [ -z "$probe" ]; then probe=$(command -v ldd) || return 127; fi
  [ -x "$probe" ] || return 126
  # Coreutils timeout is a stock Linux tool; never trust a PATH-selected timer.
  for candidate in "$system_root/usr/bin/timeout" "$system_root/bin/timeout"; do
    if [ -x "$candidate" ]; then timer=$candidate; break; fi
  done
  [ -n "$timer" ] || return 127
  set +e
  "$timer" -k 1 2 "$probe" --version 2>&1 | {
    # Retain only the first bounded line. Drain (never retain) later output so
    # a valid multi-line GNU banner keeps its real exit status instead of SIGPIPE.
    IFS= read -r -n 513 first || :
    if [ "${#first}" -le 512 ]; then printf '%s\n' "$first"; fi
    while IFS= read -r -n 512 _discard; do :; done
  }
  probe_status=${PIPESTATUS[0]}
  exit "$probe_status"
)

check_linux_libc() {
  local out ver="" major minor musl=0 probe_rc=0 rest version_pattern='[0-9]+\.[0-9]+'
  out=$(probe_linux_libc) || probe_rc=$?
  # musl normally exits 1; timeout/killed/broken probes are never classified.
  if [ "$probe_rc" -ne 0 ] && [ "$probe_rc" -ne 1 ]; then out=""; fi
  case "$out" in
    ldd\ \(*"GNU libc"*|ldd\ \(*"GNU C Library"*|ldd\ \(*GLIBC*|ldd\ \(*glibc*)
      [ "$probe_rc" = 0 ] || die "Cannot determine the running C library: ldd --version failed; nothing installed.
A — Restore the system ldd and coreutils timeout, then retry (recommended).
B — Use a supported glibc machine.
C — Cancel; keep existing installations."
      ;;
    musl*|Musl*) musl=1 ;;
    *) die "Cannot determine the running C library from ldd --version; nothing installed.
A — Restore the system ldd and coreutils timeout, then retry (recommended).
B — Use a supported glibc machine.
C — Cancel; keep existing installations." ;;
  esac
  if [ "$musl" = 1 ]; then
    lines >&2 <<EOF
This looks like a musl system (for example Alpine). The Squad release is built
for glibc and will not run here, so it was not installed.

There is no verified musl build; Linux ARM64 and musl are planned for 2.0.
A — Use a supported glibc distribution (recommended).
B — Advanced manual source compilation is unverified; check prerequisites:
    https://github.com/$REPO/blob/main/docs/install.md#from-source
C — Cancel; nothing installed.
EOF
    exit 1
  fi
  rest=$out
  while [[ $rest =~ $version_pattern ]]; do
    ver=${BASH_REMATCH[0]}
    rest=${rest#*"$ver"}
  done
  if [ -z "$ver" ]; then
    die "Cannot determine the running glibc version; Squad needs glibc $MIN_GLIBC or newer. Nothing installed.
A — Restore the system ldd and coreutils timeout, then retry (recommended).
B — Use a supported glibc machine.
C — Cancel; keep existing installations."
  fi
  major=${ver%%.*}
  minor=${ver#*.}
  if [ "$major" -lt "${MIN_GLIBC%%.*}" ] ||
    { [ "$major" -eq "${MIN_GLIBC%%.*}" ] && [ "$minor" -lt "${MIN_GLIBC#*.}" ]; }; then
    lines >&2 <<EOF
This system has glibc $ver, and the Squad release needs glibc $MIN_GLIBC or newer
(Ubuntu 22.04, Debian 12, Fedora 36 or later). It was not installed.

A — Upgrade to a supported glibc distribution (recommended).
B — Advanced manual source compilation on this OS is unverified; see:
    https://github.com/$REPO/blob/main/docs/install.md#from-source
C — Cancel; nothing installed.
EOF
    exit 1
  fi
}

# Prints the latest release tag, without jq.
resolve_latest() {
  local url tag="" headers header value _rest line
  url="https://github.com/$REPO/releases/latest"
  if [ "$FETCH" = curl ]; then
    tag=$(curl -fsSLI --retry 2 --connect-timeout 20 -o /dev/null -w '%{url_effective}' "$url" 2>/dev/null || true)
    tag=${tag##*/}
  else
    headers=$(wget -S --spider --max-redirect=0 "$url" 2>&1 || true)
    while read -r header value _rest; do
      case "$header" in [Ll]ocation:) tag=${value%$'\r'}; break ;; esac
    done <<< "$headers"
    tag=${tag##*/}
  fi
  case "$tag" in
    v[0-9]*) ;;
    *)
      # GitHub's tag_name field, parsed without external text utilities.
      local json
      json=$(mktemp "$TMP/api.XXXXXX")
      download "https://api.github.com/repos/$REPO/releases/latest" "$json" 2>/dev/null || true
      while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in
          *\"tag_name\"*)
            tag=${line#*\"tag_name\"}; tag=${tag#*:}; tag=${tag#*\"}; tag=${tag%%\"*}
            break ;;
        esac
      done < "$json"
      ;;
  esac
  case "$tag" in
    v[0-9]*) echo "$tag" ;;
    *) die "could not work out the latest release. Check your connection/proxy and retry, or pin one with SQUAD_VERSION=TAG or --version TAG." ;;
  esac
}

sha256_of() {
  local output digest _rest
  if have sha256sum; then
    output=$(sha256sum "$1") || die "could not calculate the download's SHA-256. Nothing was installed."
  else
    output=$(shasum -a 256 "$1") || die "could not calculate the download's SHA-256. Nothing was installed."
  fi
  read -r digest _rest <<< "$output"
  printf '%s\n' "$digest"
}

checksum_from_file() {
  local digest="" _rest
  # Release tooling includes comments. Do not pass the sidecar to shasum -c.
  while IFS=$' \t\r' read -r digest _rest || [ -n "$digest" ]; do
    case "$digest" in ''|\#*) continue ;; esac
    case "$digest" in *[!0123456789abcdefABCDEF]*) die "invalid SHA-256 checksum in the release sidecar. Nothing was installed. Retry the download or choose another --version <tag>." ;; esac
    [ "${#digest}" = 64 ] || die "invalid SHA-256 checksum length in the release sidecar. Nothing was installed. Retry or choose another --version <tag>."
    digest=${digest//A/a}; digest=${digest//B/b}; digest=${digest//C/c}
    digest=${digest//D/d}; digest=${digest//E/e}; digest=${digest//F/f}
    printf '%s\n' "$digest"
    return 0
  done < "$1"
  die "no SHA-256 checksum in the release sidecar. Nothing was installed. Retry or choose another --version <tag>."
}

default_dir() {
  [ -n "${HOME:-}" ] || die "HOME is not set. Choose a directory: --dir <path> or SQUAD_INSTALL_DIR."
  echo "$HOME/.local/bin"
}

on_path() {
  local d="${1%/}" p IFS=:
  for p in ${PATH:-}; do
    [ "${p%/}" = "$d" ] && return 0
  done
  return 1
}

path_advice() {
  local dir="$1" shell_name rc line quoted
  printf -v quoted '%q' "$dir"
  if [ -z "${HOME:-}" ]; then
    say "HOME is not set; no shell profile was changed.
A — Run $quoted/squad directly (recommended).
B — Set HOME and rerun with SQUAD_MODIFY_PATH=1 to edit your profile.
C — Keep the profile unchanged."
    return 0
  fi
  shell_name=${SHELL:-bash}; shell_name=${shell_name##*/}
  case "$shell_name" in
    zsh)
      # Never advise or modify a profile in an inherited, different home.
      rc="$HOME/.zshrc"
      line="export PATH=$quoted:\"\$PATH\""
      ;;
    fish)
      rc="$HOME/.config/fish/config.fish"
      line="fish_add_path -- $quoted"
      ;;
    *)
      if [ "$(uname -s)" = Darwin ]; then rc="$HOME/.bash_profile"; else rc="$HOME/.bashrc"; fi
      line="export PATH=$quoted:\"\$PATH\""
      ;;
  esac

  if [ "${SQUAD_MODIFY_PATH:-0}" = 1 ]; then
    if ! mkdir -p "${rc%/*}" 2>/dev/null || ! ( : >> "$rc" ) 2>/dev/null; then
      warn "Squad is installed, but cannot update $rc. Check profile permissions. Add this line manually, then open a new terminal:"
      say "  $line"
      return 0
    fi
    local existing present=0
    while IFS= read -r existing || [ -n "$existing" ]; do
      if [ "$existing" = "$line" ]; then present=1; break; fi
    done < "$rc"
    if [ "$present" = 1 ]; then
      say "$rc already has the PATH line."
    else
      if ! printf '%s\n' "$line" >>"$rc"; then
        warn "Squad is installed, but could not append to $rc. Check free space and permissions; add this line manually:"
        say "  $line"
        return 0
      fi
      say "Added to $rc: $line"
    fi
    say "Open a new terminal (or run: $line) to use squad."
  else
    say ""
    say "${BOLD}$dir is not on your PATH.${RESET}"
    say "A — Add this line to $rc, then open a new terminal (recommended):"
    say ""
    say "  $line"
    say ""
    say "B — Repeat with SQUAD_MODIFY_PATH=1 to add it automatically."
    say "C — Leave PATH unchanged and run $quoted/squad directly."
  fi
}

# No external sorting tools or bounded integer arithmetic: Bash 3.2 / SemVer.
valid_version() {
  local pattern='^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?(\+[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$'
  local version="${1%%+*}" number pre
  local -a parts
  [[ $1 =~ $pattern ]] || return 1
  IFS=. read -r -a parts <<< "${version%%-*}"
  for number in "${parts[@]}"; do
    if [ "${#number}" -gt 1 ] && [[ $number == 0* ]]; then return 1; fi
  done
  if [[ $version == *-* ]]; then
    pre=${version#*-}; IFS=. read -r -a parts <<< "$pre"
    for number in "${parts[@]}"; do
      if [[ $number != *[!0-9]* && $number == 0* ]] && [ "${#number}" -gt 1 ]; then return 1; fi
    done
  fi
  return 0
}

numeric_newer() {
  [ "${#1}" -gt "${#2}" ] || { [ "${#1}" -eq "${#2}" ] && [[ $1 > $2 ]]; }
}

version_newer() {
  local a="${1%%+*}" b="${2%%+*}" ac bc ap="" bp="" i x y LC_ALL=C
  local -a aa bb
  ac=${a%%-*}; bc=${b%%-*}
  [[ $a != *-* ]] || ap=${a#*-}
  [[ $b != *-* ]] || bp=${b#*-}
  IFS=. read -r -a aa <<< "$ac"
  IFS=. read -r -a bb <<< "$bc"
  for i in 0 1 2; do
    if [ "${aa[$i]}" != "${bb[$i]}" ]; then numeric_newer "${aa[$i]}" "${bb[$i]}"; return; fi
  done
  [ "$ap" != "$bp" ] || return 1
  [ -n "$ap" ] || return 0
  [ -n "$bp" ] || return 1
  IFS=. read -r -a aa <<< "$ap"
  IFS=. read -r -a bb <<< "$bp"
  i=0
  while [ "$i" -lt "${#aa[@]}" ] && [ "$i" -lt "${#bb[@]}" ]; do
    x=${aa[$i]}; y=${bb[$i]}
    if [ "$x" != "$y" ]; then
      if [[ $x != *[!0-9]* && $y != *[!0-9]* ]]; then numeric_newer "$x" "$y"; return; fi
      [[ $x == *[!0-9]* ]] || return 1
      [[ $y == *[!0-9]* ]] || return 0
      [[ $x > $y ]]; return
    fi
    i=$((i + 1))
  done
  [ "${#aa[@]}" -gt "${#bb[@]}" ]
}

version_token() {
  local product version rest
  case "$1" in *$'\n'*) return 1 ;; esac
  read -r product version rest <<< "$1"
  [ "$product" = squad ] && valid_version "$version" || return 1
  printf '%s\n' "$version"
}

protect_package() {
  local target="$1" operation="$2" current="$1" link count=0 parent
  if [ -d "${target%/*}" ]; then
    parent=$(cd -P "${target%/*}" && pwd) || die "cannot inspect destination. A — Keep it (recommended). B — Cancel."
    current="$parent/${target##*/}"
  fi
  while :; do
    # A link target can itself have a symlinked parent directory.
    if [ -d "${current%/*}" ]; then
      parent=$(cd -P "${current%/*}" && pwd) || die "cannot resolve target parent. A — Inspect it (recommended). B — Cancel."
      current="$parent/${current##*/}"
    fi
    case "$current" in
      */Cellar/squad/*|*/opt/squad/*)
        if [ "$operation" = uninstall ]; then
          die "Homebrew owns $target. A — Use brew uninstall squad (recommended). B — Cancel; no files removed."
        fi
        die "Homebrew owns $target. A — Use brew upgrade squad (recommended). B — Install separately with --dir a-user-directory. C — Cancel; nothing changed."
        ;;
    esac
    [ -L "$current" ] || break
    have readlink || die "cannot inspect symlink $target without readlink. A — Keep it and restore readlink (recommended). B — Cancel."
    link=$(readlink "$current") || die "cannot inspect $target. A — Keep it (recommended). B — Cancel."
    case "$link" in /*) current="$link" ;; *) current="${current%/*}/$link" ;; esac
    count=$((count + 1))
    [ "$count" -lt 40 ] || die "symlink chain is too long. A — Keep it (recommended). B — Cancel."
  done
}

replacement_guard() {
  local installed="$1" requested="$2"
  [ -n "$installed" ] || return 0
  say "Installed version: $installed; requested version: $requested."
  if ! valid_version "$installed" || version_newer "$installed" "$requested"; then
    if [ "$ALLOW_DOWNGRADE" != 1 ]; then
      die "existing installation is newer or its version is unknown; nothing replaced.
A — Keep the existing copy (recommended).
B — Back up the complete data directory, then repeat with --allow-downgrade. Older versions may not open newer saved data.
C — Cancel this installation."
    fi
    warn "Explicit replacement override accepted. Older versions may not open newer saved data; keep your backup."
  fi
}

do_uninstall() {
  local dir target out probe_rc=0
  dir="${INSTALL_DIR:-$(default_dir)}"
  target="$dir/squad"
  protect_package "$target" uninstall
  if [ ! -e "$target" ] && [ ! -L "$target" ]; then
    if [ -z "$INSTALL_DIR" ]; then
      die "no Squad found at the default location $target; no files removed.
A — Locate your installed copy with command -v squad and inspect its origin (recommended).
B — For Homebrew, use brew uninstall squad; for an installer copy, repeat --uninstall --dir its-directory.
C — Cancel; keep all other copies."
    fi
    say "No squad found at $target. Nothing to remove."
    return 0
  fi
  [ -f "$target" ] && [ ! -L "$target" ] || die "refusing non-regular file $target. A — Inspect it (recommended). B — Cancel."
  out="version probe skipped by explicit removal override"
  if [ "$FORCE_UNINSTALL" != 1 ]; then
    out=$("$target" --version 2>&1) || probe_rc=$?
    if [ "$probe_rc" != 0 ]; then
      die "version probe failed for $target (exit $probe_rc): $out
A — Inspect and confirm this is your Squad file (recommended).
B — Remove only this confirmed file: repeat --uninstall --dir with --force-uninstall.
C — Cancel; no files removed."
    fi
    case "$out" in squad*) ;; *) die "$target does not look like Squad. A — Inspect it (recommended). B — For a confirmed Squad file, repeat --uninstall --dir with --force-uninstall. C — Cancel." ;; esac
  fi
  if [ "$DRY_RUN" = 1 ]; then
    say "[dry run] would remove $target ($out)"
    return 0
  fi
  protect_package "$target" uninstall
  [ -f "$target" ] && [ ! -L "$target" ] || die "destination changed; refusing removal. A — Inspect it (recommended). B — Cancel."
  rm -f "$target" || die "cannot remove $target. Check directory permissions, then retry --uninstall --dir $dir. No config or sessions were touched."
  ok "Removed $target ($out)."
  say "Your key, config and sessions were not touched:"
  say "  config: ~/.config/squad (Linux) or ~/Library/Application Support/squad (macOS)"
  say "  data:   ~/.local/share/squad (Linux) or ~/Library/Application Support/squad (macOS)"
  say "If you added a PATH line to a shell rc file, you can delete it."
}

main() {
  SQUAD_INSTALLER_ENTERED=1
  trap cleanup EXIT
  setup_colour
  parse_args "$@"
  if [ "$FORCE_UNINSTALL" = 1 ] && { [ "$UNINSTALL" != 1 ] || [ "$EXPLICIT_DIR" != 1 ] || [ -z "$INSTALL_DIR" ]; }; then
    die "--force-uninstall requires --uninstall and an explicit --dir. A — Inspect the exact file first (recommended). B — Cancel."
  fi

  if [ "$UNINSTALL" = 1 ]; then
    need rm
    do_uninstall
    return 0
  fi

  local target tag archive dir url display_url dest found installed_version="" installed_output="" new_output new_version
  if [ -n "${SQUAD_INSTALL_RECEIPT:-}" ]; then
    case "$SQUAD_INSTALL_RECEIPT" in
      /*) ;;
      *) die "SQUAD_INSTALL_RECEIPT requires an absolute file path." ;;
    esac
    if [ -e "$SQUAD_INSTALL_RECEIPT" ] || [ -L "$SQUAD_INSTALL_RECEIPT" ]; then
      die "SQUAD_INSTALL_RECEIPT already exists. Choose a new file path."
    fi
  fi
  target=$(detect_target)
  dir="${INSTALL_DIR:-$(default_dir)}"
  dir="${dir%/}"
  [ -n "$dir" ] || die "install directory resolves to /; choose another with --dir."
  dest="$dir/squad"
  protect_package "$dest" install
  if [ -f "$dest" ]; then
    installed_output=$("$dest" --version 2>&1) || true
    installed_version=$(version_token "$installed_output") || installed_version=unknown
  fi
  archive="squad-cli-$target.tar.xz"

  # Check every mandatory external command before creating staging or fetching.
  pick_fetcher
  preflight

  TMP=$(mktemp -d "${TMPDIR:-/tmp}/squad-install.XXXXXX") || die "could not create a temporary directory. Set TMPDIR to a writable directory and retry. Nothing was installed."

  if [ -n "$VERSION" ]; then
    case "$VERSION" in v*) tag="$VERSION" ;; *) tag="v$VERSION" ;; esac
  elif [ -n "$BASE_URL" ]; then
    tag="(mirror)"
  else
    tag=$(resolve_latest)
    say "Latest published stable release: $tag (development README features may be newer)."
  fi

  if valid_version "${tag#v}"; then replacement_guard "$installed_version" "${tag#v}"; fi

  if [ -n "$BASE_URL" ]; then
    url="${BASE_URL%/}"
  else
    url="https://github.com/$REPO/releases/download/$tag"
  fi

  display_url=$(safe_retry_arg "$url")
  if [ "$DRY_RUN" = 1 ]; then
    say "[dry run] platform:  $target"
    say "[dry run] release:   $tag"
    say "[dry run] download:  $display_url/$archive"
    say "[dry run] verify:    $display_url/$archive.sha256 (SHA-256, refuses to install on mismatch)"
    say "[dry run] install:   $dir/squad (mode 755, replaces an existing file atomically)"
    if on_path "$dir"; then
      say "[dry run] PATH:       $dir is already on PATH"
    else
      say "[dry run] PATH:       $dir is not on PATH; the line to add would be printed"
    fi
    say "[dry run] nothing was downloaded or changed."
    return 0
  fi

  sha256_of /dev/null >/dev/null

  say "Installing squad $tag for $target"
  download "$url/$archive" "$TMP/$archive" || die "download failed: $display_url/$archive. Check your connection/proxy and the release tag at https://github.com/$REPO/releases; retry with --version <tag>. Nothing was installed; any existing copy was kept."
  download "$url/$archive.sha256" "$TMP/$archive.sha256" || die "download failed: $display_url/$archive.sha256. Check your connection/proxy and release assets at https://github.com/$REPO/releases, then retry. Nothing was installed; any existing copy was kept."

  local want got
  want=$(checksum_from_file "$TMP/$archive.sha256")
  got=$(sha256_of "$TMP/$archive")
  if [ -z "$want" ] || [ "$want" != "$got" ]; then
    die "checksum mismatch for $archive (expected ${want:-nothing}, got $got). Nothing was installed. Retry with a trusted release source or choose another --version <tag>; do not bypass verification."
  fi
  if [ -n "${SQUAD_EXPECTED_ARCHIVE_SHA256:-}" ] && [ "$got" != "$SQUAD_EXPECTED_ARCHIVE_SHA256" ]; then
    die "archive differs from the independently pinned SHA-256. Nothing was installed.
A — Verify a trusted copy of $archive (recommended). In its directory run sha256sum $archive or shasum -a 256 $archive, compare the digest with your independent pin, then correct the mirror and retry with the same pin.
B — Choose another verified release and retry with its independently verified checksum.
C — Cancel; keep the existing installation."
  fi
  say "Checksum verified."

  tar -xJf "$TMP/$archive" -C "$TMP" || die "could not unpack $archive. Check free space and tar/xz support, then retry. Nothing was installed."
  [ -f "$TMP/squad-cli-$target/squad" ] || die "the archive did not contain squad-cli-$target/squad. Choose another --version <tag> and report the damaged release asset. Nothing was installed."

  mkdir -p "$dir" 2>/dev/null || die "cannot create $dir. Choose another directory with --dir <path>."
  [ -w "$dir" ] || die "$dir is not writable. Choose another directory with --dir <path>; the installer never uses sudo."

  dest="$dir/squad"
  [ ! -d "$dest" ] || die "$dest is a directory. Choose another --dir <path> or move that directory aside, then retry. Nothing was installed."
  STAGED=$(mktemp "$dir/.squad.new.XXXXXX") || die "cannot stage in $dir. Choose a writable --dir <path>, then retry. Any existing copy was kept."
  cp "$TMP/squad-cli-$target/squad" "$STAGED" || die "could not write to $dir. Check available space and permissions or choose --dir <path>, then retry. Any existing copy was kept."
  chmod 755 "$STAGED" || die "cannot make the staged binary executable. Check permissions on $dir, then retry. Any existing copy was kept."
  if [ "$(uname -s)" = Darwin ] && have xattr; then
    xattr -d com.apple.quarantine "$STAGED" 2>/dev/null || true
  fi
  new_output=$("$STAGED" --version 2>&1) || die "cannot run staged binary in $dir: $new_output. Any existing copy was kept.
A — Use a compatible executable filesystem/platform (recommended).
B — Retry with --dir a-compatible-directory.
C — Cancel."
  new_version=$(version_token "$new_output") || die "staged binary did not report a valid Squad version: $new_output. Any existing copy was kept. A — Choose a compatible release (recommended). B — Cancel."
  replacement_guard "$installed_version" "$new_version"
  protect_package "$dest" install
  mv -f "$STAGED" "$dest" || die "cannot replace $dest. Check directory permissions, then retry. Any existing copy was kept."
  STAGED=""
  if [ -n "${SQUAD_INSTALL_RECEIPT:-}" ]; then
    (set -o noclobber; printf '%s\n' "$got" > "$SQUAD_INSTALL_RECEIPT") ||
      die "Squad was installed, but the archive receipt could not be written. Set SQUAD_INSTALL_RECEIPT to a new file in a writable directory and rerun to record the checksum."
  fi

  ok "Installed $new_output to $dest"
  say "Run squad --version and squad --help for this version; read documentation at its release tag."

  if ! on_path "$dir"; then
    path_advice "$dir"
  fi

  found=$(command -v squad 2>/dev/null || true)
  if [ -n "$found" ] && [ "$found" != "$dest" ]; then
    warn "Note: another squad is on your PATH at $found ($("$found" --version 2>/dev/null || echo unknown version))."
    if on_path "$dir"; then
      warn "It comes earlier than $dest, so typing 'squad' runs that one.
A — Keep the other copy and inspect how it was installed (recommended).
B — If Homebrew owns it, use brew upgrade squad or brew uninstall squad.
C — For a manual/source copy, keep it or use its original removal instructions; run this copy by its full path."
    else
      warn "A — Keep the other copy and inspect how it was installed (recommended).
B — If Homebrew owns it, use brew upgrade squad or brew uninstall squad.
C — For a manual/source copy, keep it or use its original removal instructions; run this copy by its full path."
    fi
  fi

  say ""
  say "${BOLD}Next:${RESET}"
  say "  1. Put your OpenRouter key where Squad reads it (https://openrouter.ai/keys): OPENROUTER_API_KEY in"
  say "     ~/.config/squad/.env on Linux or ~/Library/Application Support/squad/.env on macOS."
  say "  2. Run: squad doctor     (it checks your setup and says what to fix)"
  say "  3. Run: squad            (opens the room)"
  say ""
  local removal quoted_dir quoted_version
  printf -v quoted_dir '%q' "$dir"
  if [ "$FETCH" = curl ]; then
    removal="curl -fsSL https://raw.githubusercontent.com/$REPO/main/install.sh"
  else
    removal="wget -qO- https://raw.githubusercontent.com/$REPO/main/install.sh"
  fi
  removal="$removal | bash -s -- --uninstall --dir $quoted_dir"
  if [ -n "$VERSION" ]; then
    printf -v quoted_version '%q' "$tag"
    removal="$removal --version $quoted_version"
  fi
  say "To remove this copy (your config and sessions are kept):"
  say "  $removal"
}

{ main "$@"; }
