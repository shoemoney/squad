#!/usr/bin/env bash
# Disposable git repository; no provider calls or edits to the caller's tree.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
fixture=$(mktemp -d)
trap 'rm -rf -- "$fixture"' EXIT
# Only the small version inventory is needed for these behavioral fixtures.
mkdir -p "$fixture/repo/scripts/release" "$fixture/repo/crates/example/src" "$fixture/repo/docs" "$fixture/repo/dist/cli"
cp "$root/scripts/release/"bump-version.* "$fixture/repo/scripts/release/"
cd "$fixture/repo"
git init --quiet
cat > Cargo.toml <<'TOML'
[workspace.package]
version = "0.9.0-beta.1"
[workspace.dependencies]
squad-example = { path = "crates/example", version = "0.9.0-beta.1" }
TOML
cat > Cargo.lock <<'LOCK'
[[package]]
name = "squad-example"
version = "0.9.0-beta.1"
[[package]]
name = "third-party"
version = "0.9.0-beta.1"
LOCK
printf 'version.workspace = true\n' > crates/example/Cargo.toml
printf '## [Unreleased]\n\n- Something useful.\n\n## [0.8.0] - 2026-12-01\n\n- History.\n' > CHANGELOG.md
printf 'This branch reports 0.9.0-beta.1. [Evidence](reports/v0.9.0-beta.1/report.md)\n' > docs/current.md
printf 'Current version: 0.9.0-beta.1\nbash install.sh --version v0.8.0\ncurl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-aarch64-apple-darwin.tar.xz\nbash install.sh --version v0.9.0-beta.1 --dir /tmp/beta\n' > docs/install.md
printf 'squad 0.9.0-beta.1\n' > crates/example/output.snap
printf '![Version](https://img.shields.io/badge/version-0.9.0--beta.1-blue)\n' > README.md
commit() { git add .; git -c user.name=Fixture -c user.email=fixture@example.invalid commit --quiet -m fixture; }
fail() {
  if scripts/release/bump-version.sh "$@" > "$fixture/out" 2>&1; then
    echo "Expected failure: $*" >&2
    exit 1
  fi
}
printf '.TH squad 1 "squad 0.9.0-beta.1"\n.SH VERSION\nv0.9.0\\-beta.1\n' > dist/cli/squad.1
commit
for value in 0.8.0 0.9.0-beta.0 0.9.0-beta.1 0.9.0-beta.1+build 0.9.0-beta.01 1.0 01.0.0 '1.0.0;false'; do fail "$value"; done
touch untracked
fail 1.0.0 --dry-run
rm untracked
echo dirty >> README.md
fail 1.0.0
git restore README.md
scripts/release/bump-version.sh 1.0.0 --dry-run > "$fixture/dry"
test -z "$(git status --porcelain)"
scripts/release/bump-version.sh 1.0.0 > "$fixture/changed"
cmp "$fixture/dry" "$fixture/changed"
grep -q 'This branch reports 1.0.0. \[Evidence\](reports/v0.9.0-beta.1/report.md)' docs/current.md
grep -q '^bash install.sh --version v1.0.0$' docs/install.md
grep -q '/download/v1.0.0/' docs/install.md
grep -q 'v0.9.0-beta.1 --dir /tmp/beta' docs/install.md
grep -q 'crates/example/output.snap' "$fixture/changed"
grep -q '0.9.0-beta.1' < <(grep -A1 'name = "third-party"' Cargo.lock)
grep -q '## \[0.8.0\]' CHANGELOG.md
scripts/release/bump-version.sh 1.0.0 --check
git diff > "$fixture/before"
fail 1.0.0
git diff > "$fixture/after"
cmp "$fixture/before" "$fixture/after"
commit
fail 1.0.0
for claim in 'This branch reports 0.6.0' 'Squad 0.6.0 is out'; do
  printf '%s\n' "$claim" > docs/current.md
  fail 1.0.0 --check
done
git restore docs/current.md
printf 'let notice = "Squad 0.6.0 added a default";\n' > crates/example/src/notice.rs
git add crates/example/src/notice.rs
fail 1.0.0 --check
git rm --quiet -f crates/example/src/notice.rs
scripts/release/bump-version.sh 1.0.0 --check
printf 'squad 0.6.0\n' > crates/example/output.snap
fail 1.0.0 --check
git restore crates/example/output.snap
printf '![Version](https://img.shields.io/badge/version-0.6.0-blue)\n' > README.md
fail 1.0.0 --check
git restore README.md
printf 'v0.6.0 is out\n' >> README.md
fail 1.0.0 --check
git restore README.md
printf '## Next release\n\n- Kept content.\n' > CHANGELOG.md
commit
scripts/release/bump-version.sh 1.0.1
grep -q '## \[1.0.1\] - ' CHANGELOG.md
grep -q 'Kept content.' CHANGELOG.md
commit
fail 1.1.0-beta.2
printf '## Unreleased\n\n- Next.\n' > CHANGELOG.md
commit
scripts/release/bump-version.sh 1.1.0-beta.2
scripts/release/bump-version.sh 1.1.0-beta.2 --check
echo 'Bump fixtures passed: SemVer, dirty/untracked, dry-run, edits, history, repeat safety and stale current notices.'
