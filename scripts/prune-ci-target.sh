#!/usr/bin/env bash
# Bound persistent build storage before compiling on a self-hosted runner.
set -euo pipefail

if [[ ${RUNNER_ENVIRONMENT:-} != self-hosted ]]; then
  printf '%s\n' 'Target storage check: hosted runner; no cleanup needed.'
  exit 0
fi

target_dir=${CARGO_TARGET_DIR:-${GITHUB_WORKSPACE:-$PWD}/target}
if [[ ! -d "$target_dir" ]]; then
  printf 'Target storage check: %s does not exist; nothing to prune.\n' "$target_dir"
  exit 0
fi
target_dir=$(cd "$target_dir" && pwd -P)
case "$target_dir" in
  /|"$HOME"|"${GITHUB_WORKSPACE:-$PWD}")
    printf 'Refusing to prune unsafe target directory: %s\n' "$target_dir" >&2
    exit 1
    ;;
esac

# POSIX KiB output works on both GNU/Linux and macOS. Limits are decimal GB.
target_kib=$(du -sk "$target_dir" | awk '{print $1}')
free_kib=$(df -Pk "$target_dir" | awk 'END {print $4}')
printf 'Target storage check: %s uses %s KiB; filesystem has %s KiB free.\n' \
  "$target_dir" "$target_kib" "$free_kib"
if (( target_kib > 146484375 || free_kib < 97656250 )); then
  printf '%s\n' 'Pruning target contents: above 150 GB or below 100 GB free.'
  # Retain the directory itself: it may be the volume mount point.
  find "$target_dir" -mindepth 1 -maxdepth 1 -exec rm -rf -- {} +
  printf 'Target contents pruned; filesystem now has %s KiB free.\n' \
    "$(df -Pk "$target_dir" | awk 'END {print $4}')"
else
  printf '%s\n' 'Keeping target contents: within storage limits.'
fi
