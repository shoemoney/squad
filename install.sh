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
MIN_GLIBC="2.35"

DRY_RUN=0
UNINSTALL=0
VERSION="${SQUAD_VERSION:-}"
INSTALL_DIR="${SQUAD_INSTALL_DIR:-}"
BASE_URL="${SQUAD_BASE_URL:-}"
ALLOW_INSECURE="${SQUAD_INSTALL_ALLOW_INSECURE:-0}"
# A transfer under 100 bytes a second for 30 seconds is stalled.
CURL_OPTIONS=(-q --speed-limit 100 --speed-time 30)
if [ "$ALLOW_INSECURE" != 1 ]; then CURL_OPTIONS+=(--proto '=https' --proto-redir '=https'); fi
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
  --help            Show this help.

Environment:
  SQUAD_VERSION       Release tag to install.
  SQUAD_INSTALL_DIR   Install directory.
  SQUAD_MODIFY_PATH=1 Add the install directory to your shell's rc file when it
                      is not on PATH. Without it, the exact line is printed.
  SQUAD_BASE_URL      Directory URL that holds the release assets (a mirror).
  SQUAD_INSTALL_ALLOW_INSECURE=1 permits non-HTTPS downloads and redirects.
  NO_COLOR            Turn off colour.

Supported: macOS on Apple silicon (arm64) and Linux x86_64 with glibc 2.35 or
newer. Anywhere else, build from source:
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

require_download_url() {
  case "$1" in
    [Hh][Tt][Tt][Pp][Ss]://*) ;;
    *) [ "$ALLOW_INSECURE" = 1 ] ||
      die "HTTPS is required for installer downloads. Set SQUAD_INSTALL_ALLOW_INSECURE=1 to permit insecure URLs." ;;
  esac
}

# download <url> <dest>
download() {
  local url="$1" headers line status location base authority origin
  require_download_url "$url"
  if [ "$FETCH" = curl ]; then
    # The curl in some macOS releases exits 0 when a download with --retry fails,
    # so the file has to be there too.
    curl "${CURL_OPTIONS[@]}" -fsSL --retry 3 --connect-timeout 20 -o "$2" -- "$url" && [ -s "$2" ]
  elif [ "$ALLOW_INSECURE" = 1 ]; then
    wget --no-config -q --tries=3 --timeout=30 -O "$2" -- "$url"
  else
    # Wget's HTTPS-only option applies to recursive downloads. Check each
    # redirect before making another request during this single-file download.
    local redirects=0
    while [ "$redirects" -le 20 ]; do
      require_download_url "$url"
      if headers=$(wget --no-config -nv -S --max-redirect=0 --tries=3 --timeout=30 -O "$2" -- "$url" 2>&1); then
        return 0
      fi
      status="" location=""
      while read -r line; do
        case "$line" in
          HTTP/*) status="${line#* }"; location= ;;
          [Ll][Oo][Cc][Aa][Tt][Ii][Oo][Nn]:*)
            IFS=$' \t' read -r location <<< "${line#*:}"
            location=${location%$'\r'}
            ;;
        esac
      done <<< "$headers"
      case "${status%% *}" in 301|302|303|307|308) ;; *) return 1 ;; esac
      [ -n "$location" ] || return 1
      base=${url%%[?#]*}
      authority=${base#*://}
      origin=${base%%://*}://${authority%%/*}
      case "$location" in
        //*) url="${base%%:*}:$location" ;;
        /*) url="$origin$location" ;;
        \?*) url="$base$location" ;;
        \#*) url="${url%%#*}$location" ;;
        *)
          if [[ "$location" =~ ^[A-Za-z][A-Za-z0-9+.-]*: ]]; then
            url="$location"
          else
            if [ "$base" = "$origin" ]; then base="$origin/"; fi
            url="${base%/*}/$location"
          fi ;;
      esac
      redirects=$((redirects + 1))
    done
    return 1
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

# refuse <why> <recommended choice>: no release runs here. Says what to do and exits.
refuse() {
  lines >&2 <<EOF
$1

Prebuilt releases exist for:
  - macOS on Apple silicon (arm64)
  - Linux x86_64 with glibc $MIN_GLIBC or newer

Nothing was installed. What you can do:
1. (recommended) $2
2. Build from source. This needs Rust (https://rustup.rs) and is not tested here:
     git clone https://github.com/$REPO && cd squad
     cargo install --locked --path crates/squad-cli
3. Stop here.
This installer made no model call and created no model charge.
EOF
  exit 1
}

unsupported() {
  refuse "Squad has no prebuilt release for $1 on $2." "Use a supported machine and run this installer again."
}

check_linux_libc() {
  local out="" line glibc="" ver="" major minor loader musl=0 rest version_pattern='[0-9]+\.[0-9]+'
  # ldd belongs to the C library in use. Warnings can come before its answer, and
  # only glibc's answer is a line that starts with "ldd ".
  if have ldd; then
    out=$(ldd --version 2>&1 || true)
    while IFS= read -r line; do
      case "$line" in "ldd "*) glibc=$line; break ;; esac
    done <<<"$out"
    if [ -z "$glibc" ]; then
      case "$out" in *musl*|*Musl*) musl=1 ;; esac
    fi
  fi
  rest=$glibc
  while [[ $rest =~ $version_pattern ]]; do
    ver=${BASH_REMATCH[0]}
    rest=${rest#*"$ver"}
  done
  # A musl loader on its own only means musl tools are installed, so it counts
  # only when there is no glibc version to go by.
  if [ -z "$ver" ]; then
    for loader in /lib/ld-musl-*; do [ ! -e "$loader" ] || musl=1; done
    [ "$musl" = 1 ] || have ldd || need ldd
  fi
  if [ "$musl" = 1 ]; then
    refuse "This looks like a musl system (for example Alpine). The Squad release is built
for glibc and will not run here." "Use a glibc system (Debian, Ubuntu, Fedora) and run this installer again."
  fi
  if [ -z "$ver" ]; then
    warn "could not read the glibc version; continuing (Squad needs glibc $MIN_GLIBC or newer)."
    return 0
  fi
  major=${ver%%.*}
  minor=${ver#*.}
  if [ "$major" -lt "${MIN_GLIBC%%.*}" ] ||
    { [ "$major" -eq "${MIN_GLIBC%%.*}" ] && [ "$minor" -lt "${MIN_GLIBC#*.}" ]; }; then
    refuse "This system has glibc $ver, and the Squad release needs glibc $MIN_GLIBC or newer." \
      "Upgrade to Ubuntu 22.04, Debian 12, Fedora 36 or later and run this installer again."
  fi
}

# Prints the latest release tag, without jq.
resolve_latest() {
  local url tag="" headers header value _rest line
  url="https://github.com/$REPO/releases/latest"
  if [ "$FETCH" = curl ]; then
    tag=$(curl "${CURL_OPTIONS[@]}" -fsSLI --retry 2 --connect-timeout 20 -o /dev/null -w '%{url_effective}' "$url" 2>/dev/null || true)
    tag=${tag##*/}
  else
    headers=$(wget --no-config -S --spider --max-redirect=0 --tries=3 --timeout=30 "$url" 2>&1 || true)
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
  local digest="" _rest name archive="${2:-}"
  # Release tooling includes comments. Do not pass the sidecar to shasum -c.
  while IFS=$' \t\r' read -r digest _rest || [ -n "$digest" ]; do
    case "$digest" in ''|\#*) continue ;; esac
    # A line that names another file is not ours. A bare hash is accepted.
    name=${_rest#"${_rest%%[! ]*}"}; name=${name#\*}; name=${name##*/}
    if [ -n "$archive" ] && [ -n "$name" ] && [ "$name" != "$archive" ]; then continue; fi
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

# Prints the folder as a full path: a relative one on PATH would take commands
# from whatever folder you happen to be in.
full_dir() {
  case "$1" in
    "~"*) die "'$1' starts with a ~ that your shell did not expand. Nothing was changed.
1. (recommended) Use --dir \"\$HOME/...\" instead.
2. Type the full path, starting with /." ;;
    /*) printf '%s\n' "$1" ;;
    .) printf '%s\n' "$PWD" ;;
    *) printf '%s\n' "${PWD%/}/${1#./}" ;;
  esac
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
    say "HOME is not set; no shell profile was changed. Run $quoted/squad directly, or set HOME and rerun with SQUAD_MODIFY_PATH=1."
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
    local existing present=0 ending=""
    # The second test is true only for a last line that has no new line.
    while IFS= read -r existing || { [ -n "$existing" ] && ending=$'\n'; }; do
      if [ "$existing" = "$line" ]; then present=1; break; fi
    done < "$rc"
    if [ "$present" = 1 ]; then
      say "$rc already has the PATH line."
    else
      if ! printf '%s%s\n' "$ending" "$line" >>"$rc"; then
        warn "Squad is installed, but could not append to $rc. Check free space and permissions; add this line manually:"
        say "  $line"
        return 0
      fi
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
    if [ -z "$INSTALL_DIR" ]; then
      die "no Squad found at the default location $target. If you installed with --dir, repeat --uninstall --dir <that-directory>. To inspect installer options, use --help. No files were removed."
    fi
    say "No squad found at $target. Nothing to remove."
    return 0
  fi
  out=$("$target" --version 2>/dev/null || true)
  case "$out" in
    squad*) ;;
    *) die "$target does not look like Squad ('squad --version' printed '${out:-nothing}'). Left it alone.
1. (recommended) If it is a broken Squad, run this installer again to replace it, then --uninstall.
2. If you are sure you do not need the file, delete it yourself: rm -- $(printf '%q' "$target")
3. Stop here and keep it." ;;
  esac
  if [ "$DRY_RUN" = 1 ]; then
    say "[dry run] would remove $target ($out)"
    return 0
  fi
  rm -f "$target" || die "cannot remove $target. Check directory permissions, then retry --uninstall --dir $dir. No config or data was touched."
  ok "Removed $target ($out)."
  say "Your key, config and data were not touched:"
  say "  config: ~/.config/squad (Linux) or ~/Library/Application Support/squad (macOS)"
  say "  data:   ~/.local/share/squad (Linux) or ~/Library/Application Support/squad (macOS)"
  say "If you added a PATH line to a shell rc file, you can delete it."
}

main() {
  trap cleanup EXIT
  setup_colour
  parse_args "$@"
  if [ -n "$INSTALL_DIR" ]; then INSTALL_DIR=$(full_dir "$INSTALL_DIR"); fi

  if [ "$UNINSTALL" = 1 ]; then
    need rm
    do_uninstall
    return 0
  fi

  if [ -n "$BASE_URL" ]; then require_download_url "$BASE_URL"; fi

  local target tag archive dir url dest found
  target=$(detect_target)
  dir="${INSTALL_DIR:-$(default_dir)}"
  dir="${dir%/}"
  [ -n "$dir" ] || die "install directory resolves to /; choose another with --dir."
  archive="squad-cli-$target.tar.xz"

  # Check every mandatory external command before creating staging or fetching.
  pick_fetcher
  preflight

  TMP=$(mktemp -d "${TMPDIR:-/tmp}/squad-install.XXXXXX") || die "could not create a temporary directory. Set TMPDIR to a writable directory and retry. Nothing was installed."

  if [ -n "$VERSION" ]; then
    case "$VERSION" in v*) tag="$VERSION" ;; *) tag="v$VERSION" ;; esac
  elif [ -n "$BASE_URL" ]; then
    tag="(mirror)"
  elif [ "$DRY_RUN" = 1 ]; then
    tag="latest release"
  else
    tag=$(resolve_latest)
    say "Latest published stable release: $tag (development README features may be newer)."
  fi

  if [ -n "$BASE_URL" ]; then
    url="${BASE_URL%/}"
  elif [ "$tag" = "latest release" ]; then
    url="https://github.com/$REPO/releases/latest/download"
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

  sha256_of /dev/null >/dev/null

  say "Installing squad $tag for $target"
  download "$url/$archive" "$TMP/$archive" || die "download failed: $url/$archive. Check your connection/proxy and the release tag at https://github.com/$REPO/releases; retry with --version <tag>. Nothing was installed; any existing copy was kept."
  download "$url/$archive.sha256" "$TMP/$archive.sha256" || die "download failed: $url/$archive.sha256. Check your connection/proxy and release assets at https://github.com/$REPO/releases, then retry. Nothing was installed; any existing copy was kept."

  local want got
  want=$(checksum_from_file "$TMP/$archive.sha256" "$archive")
  got=$(sha256_of "$TMP/$archive")
  if [ -z "$want" ] || [ "$want" != "$got" ]; then
    die "checksum mismatch for $archive (expected ${want:-nothing}, got $got). Nothing was installed. Retry with a trusted release source or choose another --version <tag>; do not bypass verification."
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
  local started why=""
  if ! started=$("$STAGED" --version 2>"$TMP/version.err") || [[ $started != "squad "* ]]; then
    IFS= read -r why <"$TMP/version.err" || true
    die "the downloaded squad did not start on this machine${why:+ ($why)}. Nothing was replaced; any existing copy was kept.
1. (recommended) Install an earlier release: run again with --version <tag> from https://github.com/$REPO/releases
2. If $dir does not allow programs to run, choose another with --dir <path>.
3. Stop here."
  fi
  if [ -n "$VERSION" ]; then
    local offered=${started#squad }
    offered=${offered%% *}
    local advice="1. (recommended) Choose another release: run again with --version <tag> from https://github.com/$REPO/releases
2. Report the wrong release file at https://github.com/$REPO/issues
3. Stop here."
    if [ -n "$BASE_URL" ]; then
      advice="1. (recommended) Point SQUAD_BASE_URL at a folder that holds ${tag#v}, or unset it to download from GitHub.
2. To take what the mirror has, run again with --version $offered.
3. Stop here."
    fi
    [ "$offered" = "${tag#v}" ] || die "you asked for squad ${tag#v}, but the download is squad $offered. Nothing was replaced; any existing copy was kept.
$advice"
  fi
  mv -f "$STAGED" "$dest" || die "cannot replace $dest. Check directory permissions, then retry. Any existing copy was kept."
  STAGED=""

  ok "Installed $started to $dest"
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
  say "  1. Get an OpenRouter key (https://openrouter.ai/keys), then run: squad setup   (it saves the key privately)"
  say "  2. Run: squad doctor     (it checks your setup and says what to fix)"
  say "  3. Run: squad            (opens the start menu)"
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
  say "To remove this copy (your config and data are kept):"
  say "  $removal"
}

main "$@"
