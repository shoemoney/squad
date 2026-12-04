#!/usr/bin/env bash
set -euo pipefail
# Credentials must remain private even if the caller enables shell tracing.
set +x

usage() {
    cat <<'HELP'
Usage: ./setup.sh [--yes] [--runtime-only] [--dev-tools] [--config-dir] [--no-build] [--help]

Supported platforms: macOS arm64 (Homebrew), glibc Linux x64 (apt-get or dnf).
Ensures a C toolchain, pkg-config, git and curl; installs rustup and the
repository's pinned Rust toolchain with clippy and rustfmt; installs
optional dev tools with --dev-tools; creates a private .env only if absent;
reports credential presence; builds the locked release and runs squad doctor.

  --yes           Noninteractive; permits printed installer commands unattended
  --runtime-only  Skip cargo-nextest and cargo-insta (default)
  --dev-tools     Also install cargo-nextest and cargo-insta
  --config-dir    Create/use the OS config-directory squad/.env (works from any directory)
  --no-build      Skip release build and built-binary diagnostics
  --help          Show this help without making changes
HELP
}

yes=false
runtime_only=true
no_build=false
use_config_dir=false
for arg in "$@"; do
    case "$arg" in
        --yes) yes=true ;;
        --runtime-only) runtime_only=true ;;
        --dev-tools) runtime_only=false ;;
        --config-dir) use_config_dir=true ;;
        --no-build) no_build=true ;;
        --help) usage; exit 0 ;;
        *) printf 'Unknown option: %s\n' "$arg" >&2; usage >&2; exit 2 ;;
    esac
done

die() { printf 'Setup: %s\n' "$*" >&2; exit 1; }
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cd -- "$root"

privileged() {
    local command=()
    if [[ $(id -u) != 0 ]]; then
        command=(sudo)
        if "$yes"; then
            command+=(-n)
        elif [[ ! -t 0 ]]; then
            die 'Unattended sudo requires --yes. Re-run with --yes or use a terminal.'
        fi
    elif ! "$yes" && [[ ! -t 0 ]]; then
        die 'Unattended installation as root requires --yes. Re-run with --yes or use a terminal.'
    fi
    command+=("$@")
    printf 'Running:'
    printf ' %q' "${command[@]}"
    printf '\n'
    "${command[@]}"
}

unsupported_setup() {
    die "Unsupported platform: $os/$arch. There is no verified setup/build route here.
Linux ARM64 and musl builds are planned for 2.0. Intel Mac and Windows/Git Bash remain unverified.
A — Use macOS arm64 or a supported glibc Linux x64 distribution (recommended).
B — Advanced manual source compilation is unverified; read docs/install.md prerequisites. This setup helper cannot support this platform.
C — Cancel; nothing installed."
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

os=$(uname -s)
arch=$(uname -m)
case "$os/$arch" in
    Darwin/arm64)
        manager=brew
        command -v brew >/dev/null || die 'Install Homebrew (https://brew.sh), then re-run setup.'
        ;;
    Linux/x86_64)
        setup_libc=""; setup_libc_rc=0
        setup_libc=$(probe_linux_libc) || setup_libc_rc=$?
        if [[ $setup_libc_rc != 0 && $setup_libc_rc != 1 ]]; then setup_libc=""; fi
        case "$setup_libc" in
            ldd\ \(*"GNU libc"*|ldd\ \(*"GNU C Library"*|ldd\ \(*GLIBC*|ldd\ \(*glibc*)
                [[ $setup_libc_rc == 0 ]] || die "Cannot determine the running C library: ldd --version failed.
A — Restore the system ldd and coreutils timeout, then retry (recommended).
B — Use a supported glibc machine.
C — Cancel; nothing installed."
                ;;
            musl*|Musl*) unsupported_setup ;;
            *) die "Cannot determine the running C library from ldd --version.
A — Restore the system ldd and coreutils timeout, then retry (recommended).
B — Use a supported glibc machine.
C — Cancel; nothing installed." ;;
        esac
        if command -v apt-get >/dev/null; then
            manager=apt-get
        elif command -v dnf >/dev/null; then
            manager=dnf
        else
            unsupported_setup
        fi
        ;;
    *) unsupported_setup ;;
esac
printf 'Platform: %s/%s; package manager: %s\n' "$os" "$arch" "$manager"

if [[ $manager == brew ]]; then
    if ! xcode-select -p >/dev/null 2>&1; then
        xcode-select --install
        die 'Complete the Xcode Command Line Tools installation, then re-run setup.'
    fi
    missing=()
    for tool in pkg-config git curl; do
        command -v "$tool" >/dev/null || missing+=("$tool")
    done
    if ((${#missing[@]})); then
        printf 'Running: brew install'
        printf ' %q' "${missing[@]}"
        printf '\n'
        HOMEBREW_NO_AUTO_UPDATE=1 brew install "${missing[@]}"
    fi
else
    missing=()
    if ! command -v cc >/dev/null || ! command -v make >/dev/null; then
        if [[ $manager == apt-get ]]; then
            missing+=(build-essential)
        else
            missing+=(gcc gcc-c++ make)
        fi
    fi
    for tool in pkg-config git curl; do
        command -v "$tool" >/dev/null || missing+=("$tool")
    done
    if ((${#missing[@]})); then
        if [[ $manager == apt-get ]]; then
            privileged apt-get update
        fi
        if "$yes"; then
            privileged "$manager" install -y "${missing[@]}"
        else
            privileged "$manager" install "${missing[@]}"
        fi
    fi
fi
for tool in cc make pkg-config git curl; do
    command -v "$tool" >/dev/null || die "Build prerequisite unavailable: $tool"
done
printf 'Build prerequisites ready.\n'

export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v rustup >/dev/null; then
    installer=$(mktemp)
    trap 'rm -f -- "$installer"' EXIT
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$installer"
    rustup_options=(--profile minimal --default-toolchain none)
    "$yes" && rustup_options+=(-y)
    sh "$installer" "${rustup_options[@]}"
    rm -f -- "$installer"
    trap - EXIT
fi
toolchain=$(sed -nE 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' rust-toolchain.toml)
[[ -n $toolchain && $toolchain != *$'\n'* ]] || die 'Expected one channel in rust-toolchain.toml.'
rustup toolchain install "$toolchain" --profile minimal --component clippy --component rustfmt
cargo_version=$(rustup run "$toolchain" cargo --version)
[[ $cargo_version == "cargo $toolchain "* ]] || die "Pinned cargo version mismatch: expected $toolchain."
printf 'Rust toolchain ready: %s (clippy, rustfmt).\n' "$toolchain"
if "$runtime_only"; then
    printf 'Skipping development tools (--runtime-only).\n'
else
    for tool in nextest insta; do
        if rustup run "$toolchain" cargo "$tool" --version >/dev/null 2>&1; then
            printf 'cargo-%s already installed.\n' "$tool"
        else
            rustup run "$toolchain" cargo install --locked "cargo-$tool"
        fi
    done
fi

# The OS config location is useful when launching outside this checkout.
if [[ $os == Darwin ]]; then
    config_file="$HOME/Library/Application Support/squad/.env"
else
    config_file="${XDG_CONFIG_HOME:-$HOME/.config}/squad/.env"
fi
printf 'OS config file: %s (select with --config-dir).\n' "$config_file"
env_file=.env
if "$use_config_dir"; then
    env_file=$config_file
    mkdir -p -- "$(dirname -- "$env_file")"
fi
# noclobber also protects dangling symlinks and concurrent setup runs.
if [[ -e $env_file || -L $env_file ]]; then
    printf 'Preserving existing %s.\n' "$env_file"
    if [[ -n $(find -L "$env_file" -prune \( -perm -0040 -o -perm -0004 \) -print) ]]; then
        printf 'Warning: existing %s is readable by group or others; consider chmod 600 %q.\n' "$env_file" "$env_file" >&2
    fi
else
    [[ -f .env.example ]] || die 'Missing .env.example; restore it from the checkout before creating configuration.'
    if (umask 077; set -o noclobber; cat .env.example > "$env_file"); then
        chmod 600 "$env_file"
        printf 'Created %s with mode 0600.\n' "$env_file"
    else
        die "Could not create $env_file; existing configuration has been preserved."
    fi
fi

# Inspect only presence; never execute dotenv contents or emit their values.
key_present=false
if [[ ${OPENROUTER_API_KEY+x} ]]; then
    [[ -z $OPENROUTER_API_KEY ]] || key_present=true
elif awk '
    /^[[:space:]]*(export[[:space:]]+)?OPENROUTER_API_KEY[[:space:]]*=/ {
        sub(/^[^=]*=[[:space:]]*/, "")
        sub(/[[:space:]]+#.*$/, "")
        sub(/[[:space:]]*$/, "")
        present = ($0 != "" && $0 != "\"\"" && $0 != "\047\047" && $0 !~ /^#/)
    }
    END { exit !present }
' "$env_file"; then
    key_present=true
fi
if "$key_present"; then
    printf 'OPENROUTER_API_KEY is set.\n'
else
    printf 'OPENROUTER_API_KEY is required. Add it to %s or the process environment.\n' "$env_file"
fi

binary="${CARGO_TARGET_DIR:-target}/release/squad"
[[ $binary == /* ]] || binary="$root/$binary"
status=0
if "$no_build"; then
    printf 'Skipping release build and built-binary diagnostics (--no-build).\n'
else
    rustup run "$toolchain" cargo build --release --locked
    [[ -x $binary ]] || die "Built binary not found: $binary"
    help=$("$binary" --help)
    if [[ $help =~ (^|[[:space:]])doctor([[:space:]]|$) ]]; then
        selected_env=$env_file
        [[ $selected_env == /* ]] || selected_env="$root/$selected_env"
        doctor_report=$(mktemp)
        if "$binary" --env-file "$selected_env" doctor --setup-status > "$doctor_report" 2>&1; then
            printf 'squad doctor succeeded (exit 0).\n'
        else
            status=$?
            # Stable status is derived from typed checks, never diagnostic prose.
            if [[ $status == 1 ]] && grep -qx 'SQUAD_DOCTOR_STATUS=missing_api_key' "$doctor_report"; then
                status=0
                printf 'Install complete: set your key, then run squad doctor.\n'
            else
                printf 'squad doctor failed (exit %s).\n' "$status" >&2
            fi
        fi
        cat "$doctor_report"
        rm -f -- "$doctor_report"
    else
        printf 'Skipping doctor: this binary does not support it yet.\n'
    fi
fi
printf 'Next command: %q\n' "$binary"
exit "$status"
