#!/usr/bin/env bash
# Ensure cargo-nextest at the pinned version is on the CARGO_HOME bin path.
# Warm runners that already have it return immediately. Otherwise download the
# official prebuilt binary; fall back to compiling it with cargo install.
set -euo pipefail

version="${NEXTEST_VERSION:-0.9.152}"
bin_dir="${CARGO_HOME:-$HOME/.cargo}/bin"
export PATH="$bin_dir:$PATH"

if cargo nextest --version 2>/dev/null | grep -q "cargo-nextest ${version}\b"; then
    printf 'cargo-nextest %s already installed.\n' "$version"
    exit 0
fi

case "$(uname -s)/$(uname -m)" in
    Linux/x86_64) platform=linux ;;
    Darwin/arm64) platform=mac ;;
    *) platform= ;;
esac

mkdir -p "$bin_dir"
if [[ -n $platform ]]; then
    url="https://get.nexte.st/${version}/${platform}"
    if curl --proto '=https' --tlsv1.2 -fsSL --retry 3 "$url" | tar -xzf - -C "$bin_dir" cargo-nextest; then
        printf 'Installed prebuilt cargo-nextest %s into %s.\n' "$version" "$bin_dir"
        exit 0
    fi
    printf 'Prebuilt download failed; compiling instead.\n' >&2
fi

cargo install --locked cargo-nextest --version "$version"
