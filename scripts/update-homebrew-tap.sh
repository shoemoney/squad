#!/usr/bin/env bash
# Render a published stable release; optionally propose it to the Homebrew tap.
set -euo pipefail

usage() { echo "Usage: $0 <tag> [--dry-run]" >&2; exit 2; }
if [[ ${1:-} == --help ]]; then
  echo 'Usage: scripts/update-homebrew-tap.sh <tag> [--dry-run]; needs gh (authenticated), jq, python3, curl and git'
  exit 0
fi
[[ $# -ge 1 && $# -le 2 ]] || usage
tag=$1
dry_run=false
if [[ $# -eq 2 ]]; then
  [[ $2 == --dry-run ]] || usage
  dry_run=true
fi
[[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]] || usage
if [[ ${tag%%+*} == *-* ]]; then
  echo "Skipping prerelease $tag; the tap's squad formula tracks stable releases." >&2
  exit 0
fi
for tool in gh jq python3 curl git; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Missing $tool. Install gh (authenticated), jq, python3, curl and git, then retry; no tap changes were made." >&2; exit 2; }
done
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
repo=shoemoney/squad
tap=shoemoney/homebrew-tap
base_url="https://github.com/$repo/releases/download/$tag"
gh release view "$tag" --repo "$repo" --json tagName,isPrerelease,isDraft,assets > "$work/release.json"
if jq -e '.isPrerelease or .isDraft' "$work/release.json" >/dev/null; then
  echo "Skipping unpublished or prerelease $tag." >&2
  exit 0
fi
[[ $(jq -r '.tagName' "$work/release.json") == "$tag" ]] || exit 1
for target in aarch64-apple-darwin x86_64-unknown-linux-gnu; do
  archive="squad-cli-$target.tar.xz"
  for name in "$archive" "$archive.sha256"; do
    url=$(jq -er --arg name "$name" '.assets | map(select(.name == $name)) | if length == 1 then .[0].url else error("Missing or duplicate release asset: " + $name) end' "$work/release.json")
    [[ $url == "$base_url/$name" ]] || { echo "Unexpected asset URL for $name" >&2; exit 1; }
  done
  curl --fail --silent --show-error --location --retry 3 "$base_url/$archive.sha256" -o "$work/$archive.sha256"
done
python3 - "$root/dist/homebrew/squad.rb" "$work" "$tag" <<'PY'
from pathlib import Path
import re
import sys

template, directory, tag = sys.argv[1:]
values = {"VERSION": tag[1:], "TAG": tag}
for target, key in (("aarch64-apple-darwin", "SHA256_MACOS_ARM64"),
                    ("x86_64-unknown-linux-gnu", "SHA256_LINUX_X64")):
    archive = f"squad-cli-{target}.tar.xz"
    checksum = (Path(directory) / f"{archive}.sha256").read_text().strip()
    match = re.fullmatch(r"([0-9a-fA-F]{64})\s+\*?" + re.escape(archive), checksum)
    if not match:
        raise SystemExit(f"Malformed checksum or wrong filename: {archive}.sha256")
    values[key] = match[1].lower()
formula = Path(template).read_text()
for key, value in values.items():
    formula = formula.replace(f"@{key}@", value)
if re.search(r"@[A-Z0-9_]+@", formula):
    raise SystemExit("Unfilled formula placeholder")
(Path(directory) / "squad.rb").write_text(formula)
PY
if "$dry_run"; then
  cat "$work/squad.rb"
  exit 0
fi
# A delayed/retried old release must not propose a downgrade.
latest=$(gh release view --repo "$repo" --json tagName --jq .tagName)
if [[ $latest != "$tag" ]]; then
  echo "Skipping $tag: latest stable release is $latest." >&2
  exit 0
fi
# Bash 3.2 can report success after a fatal parameter expansion when an EXIT
# cleanup trap runs under nounset. Preserve the failure with an explicit exit.
if [[ -z ${GH_TOKEN:-} ]]; then
  echo "Set GH_TOKEN to a token with Contents and Pull requests write access to $tap" >&2
  exit 1
fi
gh repo clone "$tap" "$work/tap" -- --quiet
cd "$work/tap"
default_branch=$(gh repo view "$tap" --json defaultBranchRef --jq .defaultBranchRef.name)
branch="chore/squad-$tag"
# Reuse the branch on retries, without force-pushing or changing the default branch.
if git ls-remote --exit-code --heads origin "$branch" >/dev/null; then
  git fetch origin "$branch"
  git checkout -B "$branch" FETCH_HEAD
else
  git checkout -b "$branch" "origin/$default_branch"
fi
cp "$work/squad.rb" Formula/squad.rb
if ! git diff --quiet -- Formula/squad.rb; then
  git add Formula/squad.rb
  git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
    commit -m "chore: 🍺 update Squad to $tag"
  # gh supplies credentials through its helper; never embed the token in a URL.
  git -c credential.helper= -c 'credential.helper=!gh auth git-credential' push origin "$branch"
fi
if git diff --quiet "origin/$default_branch" -- Formula/squad.rb; then
  echo "Tap already has $tag."
  exit 0
fi
existing=$(gh pr list --repo "$tap" --head "$branch" --base "$default_branch" --state open --json url --jq '.[0].url // empty')
if [[ -n $existing ]]; then
  echo "$existing"
else
  cat > "$work/body.md" <<BODY
Update Squad to [$tag](https://github.com/$repo/releases/tag/$tag).

Archive URLs and SHA-256 values come from the published release and its per-archive checksum files. Stable releases only; retain the tap's existing installation and test conventions.
BODY
  gh pr create --repo "$tap" --base "$default_branch" --head "$branch" \
    --title "chore: 🍺 update Squad to $tag" --body-file "$work/body.md"
fi
