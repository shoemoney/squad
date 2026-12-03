#!/usr/bin/env bash
# Squad installer: downloads the latest release for this machine, verifies its
# SHA-256 checksum and puts one binary, `squad`, in ~/.local/bin. No sudo.
#
#   curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
#   wget -qO- https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
#
# Everything lives inside main(), which is called on the last line, so a
# truncated download cannot run half a script.

set -euo pipefail

REPO="shoemoney/squad"
MIN_GLIBC_X86_64="2.35"
MIN_GLIBC_AARCH64="2.28"

DRY_RUN=0
UNINSTALL=0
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
ok() { printf '%s%s%s\n' "$GREEN" "$*" "$RESET"; }
warn() { printf '%s%s%s\n' "$YELLOW" "$*" "$RESET" >&2; }
die() {
  printf '%serror:%s %s\n' "$RED" "$RESET" "$*" >&2
  exit 1
}

cleanup() {
  [ -n "$STAGED" ] && rm -f "$STAGED"
  [ -n "$TMP" ] && rm -rf "$TMP"
  return 0
}

usage() {
  cat <<'EOF'
Squad installer

Usage: install.sh [options]

  --version <tag>   Install a specific release, for example TAG
                    (same as SQUAD_VERSION=TAG). Default: the latest release.
  --dir <path>      Install into this directory
                    (same as SQUAD_INSTALL_DIR). Default: ~/.local/bin
  --dry-run         Print what would happen. Downloads and changes nothing.
  --uninstall       Remove the squad binary from the install directory.
                    Your config, key and data are left alone.
  --help            Show this help.

Environment:
  SQUAD_VERSION       Release tag to install.
  SQUAD_INSTALL_DIR   Install directory.
  SQUAD_MODIFY_PATH=1 Add the install directory to your shell's rc file when it
                      is not on PATH. Without it, the exact line is printed.
  SQUAD_BASE_URL      Directory URL that holds the release assets (a mirror).
  NO_COLOR            Turn off colour.

Supported: macOS on Apple silicon (arm64); Linux x86_64 and ARM64 (aarch64).
Linux uses GNU builds on glibc 2.35+ (x86_64) or 2.28+ (ARM64), and static musl
builds on older glibc or musl (including Alpine). ARM64 and musl assets first
appear in a release after 1.0.0; older tags may not provide them.
Anywhere else, build from source:
  https://github.com/shoemoney/squad#other-ways-to-install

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
        INSTALL_DIR="$2"
        shift
        ;;
      --dir=*) INSTALL_DIR="${1#--dir=}" ;;
      --dry-run) DRY_RUN=1 ;;
      --uninstall) UNINSTALL=1 ;;
      *) die "unknown option: $1 (try --help)" ;;
    esac
    shift
  done
}

have() { command -v "$1" >/dev/null 2>&1; }

pick_fetcher() {
  if have curl; then
    FETCH=curl
  elif have wget; then
    FETCH=wget
  else
    die "need curl or wget to download Squad, and found neither. Install one with your package manager and run this again."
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
  os=$(uname -s 2>/dev/null || echo unknown)
  arch=$(uname -m 2>/dev/null || echo unknown)

  case "$os" in
    Darwin)
      # An x86_64 shell on Apple silicon is Rosetta: the machine is still arm64.
      if [ "$arch" = x86_64 ] && [ "$(sysctl -in hw.optional.arm64 2>/dev/null || true)" = 1 ]; then
        arch=arm64
      fi
      case "$arch" in
        arm64 | aarch64) echo "aarch64-apple-darwin"; return 0 ;;
      esac
      ;;
    Linux)
      case "$arch" in
        x86_64 | amd64) arch=x86_64 ;;
        aarch64 | arm64) arch=aarch64 ;;
        *) unsupported "$os" "$arch" ;;
      esac
      local libc
      libc=$(linux_libc "$arch") || return 1
      echo "$arch-unknown-linux-$libc"
      return 0
      ;;
  esac
  unsupported "$os" "$arch"
}

unsupported() {
  cat >&2 <<EOF
Squad has no prebuilt release for $1 on $2.

Prebuilt releases exist for:
  - macOS on Apple silicon (arm64)
  - Linux x86_64 or ARM64 (aarch64), with glibc or musl
    (ARM64 and musl assets require a release after 1.0.0)

To run it anywhere else, build from source:
  git clone https://github.com/$REPO && cd squad && ./setup.sh
EOF
  exit 1
}

# Select only positively identified libc implementations. A version number in an
# arbitrary ldd banner is not evidence that the host uses glibc.
linux_libc() {
  local arch="$1" out conf ver major minor minimum
  out=$(ldd --version 2>&1 || true)
  conf=$(getconf GNU_LIBC_VERSION 2>/dev/null || true)
  if grep -qi musl <<< "$out"; then
    echo musl
    return 0
  fi
  ver=""
  if [[ $conf =~ ^glibc[[:space:]]+([0-9]+\.[0-9]+)$ ]]; then
    ver=${BASH_REMATCH[1]}
  elif grep -Eqi 'GNU libc|GNU C Library|GLIBC' <<< "$out"; then
    ver=$(printf '%s\n' "$out" | head -n 1 | grep -Eo '[0-9]+\.[0-9]+' | tail -n 1 || true)
  fi
  if [ -z "$ver" ]; then
    cat >&2 <<EOF
Could not identify this Linux system's libc. Nothing was installed.

Choose a path:
  1. Recommended: install ldd or getconf with your distribution's libc tools,
     then run this installer again.
  2. Download the matching static musl archive for $arch from:
     https://github.com/$REPO/releases (requires a release after 1.0.0).
  3. Build from source: git clone https://github.com/$REPO && cd squad && ./setup.sh
EOF
    return 1
  fi
  case "$arch" in
    aarch64) minimum=$MIN_GLIBC_AARCH64 ;;
    *) minimum=$MIN_GLIBC_X86_64 ;;
  esac
  major=${ver%%.*}
  minor=${ver#*.}
  if [ "$major" -lt "${minimum%%.*}" ] ||
    { [ "$major" -eq "${minimum%%.*}" ] && [ "$minor" -lt "${minimum#*.}" ]; }; then
    echo musl
  else
    echo gnu
  fi
}

# Prints the latest release tag, without jq.
resolve_latest() {
  local url tag=""
  url="https://github.com/$REPO/releases/latest"
  if [ "$FETCH" = curl ]; then
    tag=$(curl -fsSLI --retry 2 --connect-timeout 20 -o /dev/null -w '%{url_effective}' "$url" 2>/dev/null || true)
    tag=${tag##*/}
  else
    tag=$(wget -S --spider --max-redirect=0 "$url" 2>&1 | sed -n 's/^ *[Ll]ocation: *//p' | head -n 1 | tr -d '\r' || true)
    tag=${tag##*/}
  fi
  case "$tag" in
    v[0-9]*) ;;
    *)
      # Fallback: the API, parsed with sed.
      local json
      json=$(mktemp "$TMP/api.XXXXXX")
      download "https://api.github.com/repos/$REPO/releases/latest" "$json" 2>/dev/null || true
      tag=$(sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$json" | head -n 1)
      ;;
  esac
  case "$tag" in
    v[0-9]*) echo "$tag" ;;
    *) die "could not work out the latest release. Pin one with SQUAD_VERSION=TAG or --version TAG." ;;
  esac
}

sha256_of() {
  if have sha256sum; then
    sha256sum "$1" | cut -d' ' -f1
  elif have shasum; then
    shasum -a 256 "$1" | cut -d' ' -f1
  else
    die "no sha256sum or shasum found, so the download cannot be verified. Nothing was installed."
  fi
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
  local dir="$1" shell_name rc line
  shell_name=$(basename "${SHELL:-bash}")
  case "$shell_name" in
    zsh)
      rc="${ZDOTDIR:-${HOME:-~}}/.zshrc"
      line="export PATH=\"$dir:\$PATH\""
      ;;
    fish)
      rc="${HOME:-~}/.config/fish/config.fish"
      line="fish_add_path \"$dir\""
      ;;
    *)
      if [ "$(uname -s)" = Darwin ]; then rc="${HOME:-~}/.bash_profile"; else rc="${HOME:-~}/.bashrc"; fi
      line="export PATH=\"$dir:\$PATH\""
      ;;
  esac

  if [ "${SQUAD_MODIFY_PATH:-0}" = 1 ]; then
    mkdir -p "$(dirname "$rc")"
    touch "$rc"
    if grep -qxF "$line" "$rc"; then
      say "$rc already has the PATH line."
    else
      printf '%s\n' "$line" >>"$rc"
      say "Added to $rc: $line"
    fi
    say "Open a new terminal (or run: $line) to use squad."
  else
    say ""
    say "${BOLD}$dir is not on your PATH.${RESET} Add this line to $rc, then open a new terminal:"
    say ""
    say "  $line"
    say ""
    say "Or run the installer again with SQUAD_MODIFY_PATH=1 and it will add it for you."
  fi
}

do_uninstall() {
  local dir target out
  dir="${INSTALL_DIR:-$(default_dir)}"
  target="$dir/squad"
  if [ ! -e "$target" ]; then
    say "No squad found at $target. Nothing to remove."
    return 0
  fi
  out=$("$target" --version 2>/dev/null || true)
  case "$out" in
    squad*) ;;
    *) die "$target does not look like Squad ('squad --version' printed '${out:-nothing}'). Left it alone." ;;
  esac
  if [ "$DRY_RUN" = 1 ]; then
    say "[dry run] would remove $target ($out)"
    return 0
  fi
  rm -f "$target"
  ok "Removed $target ($out)."
  say "Your key, config and sessions were not touched:"
  say "  config: ~/.config/squad (Linux) or ~/Library/Application Support/squad (macOS)"
  say "  data:   ~/.local/share/squad (Linux) or ~/Library/Application Support/squad (macOS)"
  say "If you added a PATH line to a shell rc file, you can delete it."
}

main() {
  trap cleanup EXIT
  setup_colour
  parse_args "$@"
  pick_fetcher

  if [ "$UNINSTALL" = 1 ]; then
    do_uninstall
    return 0
  fi

  local target tag archive dir url dest found
  target=$(detect_target)
  dir="${INSTALL_DIR:-$(default_dir)}"
  dir="${dir%/}"
  [ -n "$dir" ] || die "install directory resolves to /; choose another with --dir."
  archive="squad-cli-$target.tar.xz"

  TMP=$(mktemp -d "${TMPDIR:-/tmp}/squad-install.XXXXXX") || die "could not create a temporary directory."

  if [ -n "$VERSION" ]; then
    case "$VERSION" in v*) tag="$VERSION" ;; *) tag="v$VERSION" ;; esac
  elif [ -n "$BASE_URL" ]; then
    tag="(mirror)"
  else
    tag=$(resolve_latest)
    say "Latest published stable release: $tag (development README features may be newer)."
  fi

  if [ -n "$BASE_URL" ]; then
    url="${BASE_URL%/}"
  else
    url="https://github.com/$REPO/releases/download/$tag"
  fi

  if [ "$DRY_RUN" = 1 ]; then
    say "[dry run] platform:  $target"
    say "[dry run] release:   $tag"
    say "[dry run] download:  $url/$archive"
    say "[dry run] verify:    $url/$archive.sha256 (SHA-256, refuses to install on mismatch)"
    say "[dry run] install:   $dir/squad (mode 755, replaces an existing file atomically)"
    if on_path "$dir"; then
      say "[dry run] PATH:       $dir is already on PATH"
    else
      say "[dry run] PATH:       $dir is not on PATH; the line to add would be printed"
    fi
    say "[dry run] nothing was downloaded or changed."
    return 0
  fi

  have tar || die "need tar to unpack the release."
  have xz || die "need xz to unpack the release. Install it (Debian and Ubuntu: sudo apt-get install -y xz-utils) and run this again."
  sha256_of /dev/null >/dev/null

  say "Installing squad $tag for $target"
  download "$url/$archive" "$TMP/$archive" || die "download failed: $url/$archive. This tag may not provide $target; choose a newer release, check https://github.com/$REPO/releases, or build with ./setup.sh."
  download "$url/$archive.sha256" "$TMP/$archive.sha256" || die "download failed: $url/$archive.sha256"

  local want got
  want=$(awk 'NF { print $1; exit }' "$TMP/$archive.sha256")
  got=$(sha256_of "$TMP/$archive")
  if [ -z "$want" ] || [ "$want" != "$got" ]; then
    die "checksum mismatch for $archive (expected ${want:-nothing}, got $got). Nothing was installed."
  fi
  say "Checksum verified."

  tar -xJf "$TMP/$archive" -C "$TMP" || die "could not unpack $archive."
  [ -f "$TMP/squad-cli-$target/squad" ] || die "the archive did not contain squad-cli-$target/squad."

  mkdir -p "$dir" 2>/dev/null || die "cannot create $dir. Choose another directory with --dir <path>."
  [ -w "$dir" ] || die "$dir is not writable. Choose another directory with --dir <path>; the installer never uses sudo."

  dest="$dir/squad"
  STAGED="$dir/.squad.new.$$"
  cp "$TMP/squad-cli-$target/squad" "$STAGED" || die "could not write to $dir."
  chmod 755 "$STAGED"
  if [ "$(uname -s)" = Darwin ] && have xattr; then
    xattr -d com.apple.quarantine "$STAGED" 2>/dev/null || true
  fi
  local staged_version
  staged_version=$("$STAGED" --version 2>/dev/null) || die "downloaded binary cannot run on this system. Existing installation preserved. Try a static musl archive, build with ./setup.sh, or exit and keep your current version."
  case "$staged_version" in
    squad*) ;;
    *) die "downloaded binary did not identify itself as Squad. Existing installation preserved." ;;
  esac
  mv -f "$STAGED" "$dest"
  STAGED=""

  ok "Installed $staged_version to $dest"
  say "Run squad --version and squad --help for this version; read documentation at its release tag."

  if ! on_path "$dir"; then
    path_advice "$dir"
  fi

  found=$(command -v squad 2>/dev/null || true)
  if [ -n "$found" ] && [ "$found" != "$dest" ]; then
    warn "Note: another squad is on your PATH at $found ($("$found" --version 2>/dev/null || echo unknown version))."
    if on_path "$dir"; then
      warn "It comes earlier than $dest, so typing 'squad' runs that one. Remove it, or put $dir first on PATH."
    else
      warn "Typing 'squad' runs that one until $dir is on your PATH ahead of it."
    fi
  fi

  say ""
  say "${BOLD}Next:${RESET}"
  say "  1. Put your OpenRouter key where Squad reads it (https://openrouter.ai/keys): OPENROUTER_API_KEY in"
  say "     ~/.config/squad/.env on Linux or ~/Library/Application Support/squad/.env on macOS."
  say "  2. Run: squad doctor     (it checks your setup and says what to fix)"
  say "  3. Run: squad            (opens the room)"
  say ""
  say "To remove it later, run this installer again with --uninstall."
}

main "$@"
