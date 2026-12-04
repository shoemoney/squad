#!/usr/bin/env bash
# Exercise the updater without network access or changes to real repositories.
# Per-case environment changes are intentionally confined to subshells.
# shellcheck disable=SC2030,SC2031
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
export FIXTURE="$fixture"
mkdir -p "$fixture/bin" "$fixture/checksums" "$fixture/home"
# Keep fixture git operations independent of the caller's identity, hooks,
# signing settings, credentials and repository-related environment.
export HOME="$fixture/home"
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_OBJECT_DIRECTORY
unset GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_COMMON_DIR GIT_CONFIG GIT_CONFIG_COUNT
export PATH="$fixture/bin:$PATH"
export GH_TOKEN=fixture-only
export MOCK_MODE=stable
export MOCK_LATEST=v0.5.0
export MOCK_PR=''
python3 - "$fixture" <<'PY'
import json
from pathlib import Path
import sys
root = Path(sys.argv[1])
assets = []
for target, digest in (("aarch64-apple-darwin", "a" * 64), ("x86_64-unknown-linux-gnu", "b" * 64)):
    archive = f"squad-cli-{target}.tar.xz"
    (root / "checksums" / f"{archive}.sha256").write_text(f"{digest} *{archive}\n")
    for name in (archive, archive + ".sha256"):
        assets.append({"name": name, "url": f"https://github.com/shoemoney/squad/releases/download/v0.5.0/{name}"})
release = {"tagName": "v0.5.0", "isPrerelease": False, "isDraft": False, "assets": assets}
(root / "stable.json").write_text(json.dumps(release))
release["isPrerelease"] = True
(root / "prerelease.json").write_text(json.dumps(release))
release["isPrerelease"] = False
release["assets"].pop()
(root / "missing.json").write_text(json.dumps(release))
PY
cat > "$fixture/bin/gh" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "$FIXTURE/gh.log"
case "$1 $2" in
  'release view')
    if [[ $3 == --repo ]]; then
      echo "$MOCK_LATEST"
    else
      cat "$FIXTURE/$MOCK_MODE.json"
    fi ;;
  'repo clone') git clone --quiet "$FIXTURE/tap.git" "$4" ;;
  'repo view') echo main ;;
  'pr list') printf '%s\n' "$MOCK_PR" ;;
  'pr create') echo 'https://example.invalid/tap/pull/1' ;;
  *) echo "Unexpected gh call: $*" >&2; exit 1 ;;
esac
MOCK
cat > "$fixture/bin/curl" <<'MOCK'
#!/usr/bin/env bash
set -euo pipefail
url=''
output=''
while [[ $# -gt 0 ]]; do
  case "$1" in
    https://*) url=$1 ;;
    -o) shift; output=$1 ;;
  esac
  shift
done
cp "$FIXTURE/checksums/${url##*/}" "$output"
MOCK
chmod +x "$fixture/bin/gh" "$fixture/bin/curl"
update() { "$BASH" "$root/scripts/update-homebrew-tap.sh" "$@"; }
expect_failure() {
  if update "$@" > "$fixture/out" 2> "$fixture/error"; then
    echo "Expected failure: $*" >&2
    exit 1
  else
    failure_status=$?
  fi
}
update v0.5.0 --dry-run > "$fixture/formula.rb"
# Ruby is not installed on every CI runner. Check syntax with it when present;
# the structural checks below hold either way.
if command -v ruby > /dev/null; then
  ruby -c "$fixture/formula.rb"
fi
grep -q '^class Squad < Formula$' "$fixture/formula.rb"
[[ $(grep -c '^end$' "$fixture/formula.rb") -ge 1 ]]
grep -q 'version "0.5.0"' "$fixture/formula.rb"
grep -q "$(printf 'a%.0s' {1..64})" "$fixture/formula.rb"
grep -q "$(printf 'b%.0s' {1..64})" "$fixture/formula.rb"
if grep -Eq 'repo clone|pr |@VERSION@' "$fixture/gh.log" "$fixture/formula.rb"; then exit 1; fi
: > "$fixture/gh.log"
update v0.9.0-beta.1 --dry-run > "$fixture/out"
[[ ! -s $fixture/out && ! -s $fixture/gh.log ]]
# Export case settings explicitly across nested functions and child processes.
# Subshells prevent one case from leaking state into the next on older Bash.
(export MOCK_MODE=prerelease; update v0.5.0 --dry-run) > "$fixture/out"
[[ ! -s $fixture/out ]]
(export MOCK_MODE=missing; expect_failure v0.5.0 --dry-run)
grep -q 'Missing or duplicate release asset' "$fixture/error"
checksum="$fixture/checksums/squad-cli-aarch64-apple-darwin.tar.xz.sha256"
cp "$checksum" "$fixture/original"
echo 'bad checksum' > "$checksum"
expect_failure v0.5.0 --dry-run
sed 's/squad-cli/wrong-cli/' "$fixture/original" > "$checksum"
expect_failure v0.5.0 --dry-run
cp "$fixture/original" "$checksum"
expect_failure 'v0.5.0/../../bad' --dry-run
expect_failure v0.5.0 --unknown
# Missing token and an older release must not reach a tap clone or PR operation.
: > "$fixture/gh.log"
(
  export GH_TOKEN=''
  expect_failure v0.5.0
  [[ $failure_status == 1 ]]
  grep -q 'Set GH_TOKEN to a token' "$fixture/error"
)
(
  unset GH_TOKEN
  expect_failure v0.5.0
  [[ $failure_status == 1 ]]
  grep -q 'Set GH_TOKEN to a token' "$fixture/error"
)
(export MOCK_LATEST=v0.6.0; update v0.5.0)
if grep -Eq 'repo clone|pr ' "$fixture/gh.log"; then exit 1; fi
# Exercise real branch/commit/push behavior against a disposable local tap.
git init --quiet --bare --initial-branch=main "$fixture/tap.git"
git clone --quiet "$fixture/tap.git" "$fixture/seed" 2>/dev/null
mkdir -p "$fixture/seed/Formula"
echo 'old formula' > "$fixture/seed/Formula/squad.rb"
git -C "$fixture/seed" add Formula/squad.rb
git -C "$fixture/seed" -c user.name=Fixture -c user.email=fixture@example.invalid commit --quiet -m fixture
git -C "$fixture/seed" push --quiet origin main
main_before=$(git --git-dir="$fixture/tap.git" rev-parse main)
update v0.5.0 > "$fixture/result"
git --git-dir="$fixture/tap.git" show chore/squad-v0.5.0:Formula/squad.rb > "$fixture/pushed.rb"
cmp "$fixture/formula.rb" "$fixture/pushed.rb"
[[ $(git --git-dir="$fixture/tap.git" rev-parse main) == "$main_before" ]]
[[ $(grep -c '^pr create ' "$fixture/gh.log") == 1 ]]
head_before=$(git --git-dir="$fixture/tap.git" rev-parse chore/squad-v0.5.0)
(export MOCK_PR=https://example.invalid/tap/pull/1; update v0.5.0) > "$fixture/result"
[[ $(git --git-dir="$fixture/tap.git" rev-parse chore/squad-v0.5.0) == "$head_before" ]]
[[ $(grep -c '^pr create ' "$fixture/gh.log") == 1 ]]
git -C "$fixture/seed" fetch --quiet origin chore/squad-v0.5.0
git -C "$fixture/seed" merge --quiet --ff-only FETCH_HEAD
git -C "$fixture/seed" push --quiet origin main
update v0.5.0 > "$fixture/result"
grep -q 'Tap already has v0.5.0' "$fixture/result"
[[ $(grep -c '^pr create ' "$fixture/gh.log") == 1 ]]
echo 'Homebrew updater fixtures passed: dry run, prereleases, missing/malformed checksums, arguments, token, stale release, PR creation, retry, and already-current tap.'
