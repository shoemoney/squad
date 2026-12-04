#!/usr/bin/env bash
# Pin every CI job to one ShellCheck version without changing system tools.
# Current step: shellcheck_bin=$(./scripts/ci-ensure-shellcheck.sh)
#               "$shellcheck_bin" scripts/example.sh
# Following Actions steps also receive the binary directory through GITHUB_PATH.
set -euo pipefail

fail() {
    printf '%s\n' "$1" 'Next steps:' \
        '  1 (default) Repair the reported download, platform or version problem, then rerun this step.' \
        '  2 Update the verified platform pins in ci-ensure-shellcheck.sh before using another release.' \
        '  3 Exit: retain the failed CI result.' >&2
    exit 1
}

version=${SHELLCHECK_VERSION:-0.12.0}
[[ $version == 0.12.0 ]] || fail "No verified ShellCheck checksum for version $version."
[[ -n ${RUNNER_TEMP:-} ]] || fail 'RUNNER_TEMP is required for a job-local ShellCheck installation.'

# Pins are the official GitHub release asset SHA-256 digests, independently
# checked against downloaded archives. Recheck both when updating the version:
# https://api.github.com/repos/koalaman/shellcheck/releases/tags/v0.12.0
case "$(uname -s)/$(uname -m)" in
    Linux/x86_64)
        target=linux.x86_64
        expected=11b3672390576d2dc9d7172d52d51a90f917100b07e0f840a1a96bcc6bc9294e ;;
    Darwin/arm64)
        target=darwin.aarch64
        expected=c014f7e5f766d68c9ce6f2cd322f8c2b7e531dc7ad7f008b30ec76b6d606a307 ;;
    *) fail 'Unsupported ShellCheck CI platform; verified builds cover Linux x86_64 and macOS arm64.' ;;
esac

bin_dir="$RUNNER_TEMP/squad-ci-tools/bin"
binary="$bin_dir/shellcheck"
mkdir -p "$bin_dir"
matches_version() {
    local reported
    [[ -x $1 ]] && reported=$("$1" --version 2>/dev/null) &&
        grep -Fxq "version: $version" <<< "$reported"
}

if ! matches_version "$binary"; then
    existing=$(type -P shellcheck || true)
    if [[ -n $existing ]] && matches_version "$existing"; then
        install -m 755 "$existing" "$binary"
        printf 'Copied existing ShellCheck %s into the job-local tools directory.\n' "$version" >&2
    else
        temp_dir=$(mktemp -d "$RUNNER_TEMP/squad-shellcheck.XXXXXX")
        trap 'rm -rf -- "$temp_dir"' EXIT
        archive="$temp_dir/shellcheck.tar.gz"
        url="https://github.com/koalaman/shellcheck/releases/download/v${version}/shellcheck-v${version}.${target}.tar.gz"
        curl --proto '=https' --tlsv1.2 -fsSL --retry 3 "$url" -o "$archive" ||
            fail "Could not download official ShellCheck $version for $target."
        if command -v sha256sum >/dev/null 2>&1; then
            actual=$(sha256sum "$archive")
        else
            actual=$(shasum -a 256 "$archive")
        fi
        [[ ${actual%% *} == "$expected" ]] || fail "ShellCheck $version archive checksum mismatch; refusing installation."
        tar -xzf "$archive" -C "$temp_dir" "shellcheck-v${version}/shellcheck"
        install -m 755 "$temp_dir/shellcheck-v${version}/shellcheck" "$binary"
        printf 'Installed verified ShellCheck %s for %s.\n' "$version" "$target" >&2
    fi
fi
matches_version "$binary" || fail "Installed ShellCheck does not report the pinned version $version."
printf 'Verified ShellCheck %s.\n' "$version" >&2
export PATH="$bin_dir:$PATH"
if [[ -n ${GITHUB_PATH:-} ]]; then
    printf '%s\n' "$bin_dir" >> "$GITHUB_PATH"
fi
printf '%s\n' "$binary"
