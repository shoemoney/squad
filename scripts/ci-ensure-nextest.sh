#!/usr/bin/env bash
# Ensure cargo-nextest at the pinned version is on the CARGO_HOME bin path.
# Warm runners that already have it return immediately. Otherwise download the
# official verified prebuilt binary. Unsupported platforms use cargo install.
set -euo pipefail

if [[ ${1:-} == --help ]]; then
    echo 'Usage: scripts/ci-ensure-nextest.sh; needs the pinned Rust toolchain (run ./setup.sh first), curl, tar and shasum/sha256sum'
    exit 0
fi
version="${NEXTEST_VERSION:-0.9.152}"
if [[ "$version" != 0.9.152 ]]; then
    printf 'No verified checksum for nextest %s; update the pins first.\n' "$version" >&2
    exit 1
fi
bin_dir="${CARGO_HOME:-$HOME/.cargo}/bin"
export PATH="$bin_dir:$PATH"
command -v cargo >/dev/null 2>&1 || { echo 'Missing cargo. Run ./setup.sh and put ~/.cargo/bin on PATH, then retry.' >&2; exit 2; }

if installed_version=$(cargo nextest --version 2>/dev/null) &&
    grep -q "cargo-nextest ${version}\b" <<< "$installed_version"; then
    printf 'cargo-nextest %s already installed.\n' "$version"
    exit 0
fi

# To update: download both release archives and their .sha256 files from the
# nextest-rs/nextest GitHub release; independently hash each archive, compare
# against its published checksum, then update version, asset names and pins here.
case "$(uname -s)/$(uname -m)" in
    Linux/x86_64)
        target=x86_64-unknown-linux-gnu
        expected=d039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a ;;
    Darwin/arm64)
        target=universal-apple-darwin
        expected=2fadf57df4243e691f088ee3bff4f4ab9af16da0c95a1db84b5cb1685e098a76 ;;
    *) target= ;;
esac

mkdir -p "$bin_dir"
if [[ -n $target ]]; then
    temp_dir=$(mktemp -d)
    trap 'rm -rf "$temp_dir"' EXIT
    archive="$temp_dir/nextest.tar.gz"
    url="https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${version}/cargo-nextest-${version}-${target}.tar.gz"
    curl --proto '=https' --tlsv1.2 -fsSL --retry 3 "$url" -o "$archive"
    if command -v sha256sum >/dev/null 2>&1; then
        actual=$(sha256sum "$archive")
    else
        actual=$(shasum -a 256 "$archive")
    fi
    if [[ ${actual%% *} != "$expected" ]]; then
        printf 'SHA-256 mismatch for cargo-nextest %s (%s); refusing installation.\n' "$version" "$target" >&2
        exit 1
    fi
    tar -xzf "$archive" -C "$bin_dir" cargo-nextest
    printf 'Installed verified cargo-nextest %s into %s.\n' "$version" "$bin_dir"
    exit 0
fi

cargo install --locked cargo-nextest --version "$version"
