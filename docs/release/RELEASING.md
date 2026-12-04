# Releasing Squad

After publication, run [post-release artifact verification](POST-RELEASE-VERIFICATION.md) on macOS and Linux.

Release tags publish immediately. Run these commands as the owner only after the
exact commit has passed the Linux and macOS gates. Release mechanics were rehearsed locally on
2026-12-03; the dry run pushed no tag, created no release and changed no tap.

## Choose a path

1. **After beta acceptance: stable** — use the rehearsed bump tool and the
   1.0.0 tag-day checklist below. The beta is already published.
2. **Defer** — leave the branch untagged until blocking checks and product
   acceptance items are resolved.

## Tooling and shared-runner precautions

Use Rust from `rust-toolchain.toml` and **cargo-dist 0.34.0**, pinned in
`dist-workspace.toml`. Install its prebuilt Linux binary under your home if absent:

```bash
mkdir -p "$HOME/.local/bin"
tools_dir=$(mktemp -d)
cd "$tools_dir"
base=https://github.com/axodotdev/cargo-dist/releases/download/v0.34.0
curl -qfsSLO "$base/cargo-dist-x86_64-unknown-linux-gnu.tar.xz"
curl -qfsSLO "$base/cargo-dist-x86_64-unknown-linux-gnu.tar.xz.sha256"
sha256sum -c cargo-dist-x86_64-unknown-linux-gnu.tar.xz.sha256
tar -xJf cargo-dist-x86_64-unknown-linux-gnu.tar.xz
install cargo-dist-x86_64-unknown-linux-gnu/dist "$HOME/.local/bin/dist"
cd -
rm -rf "$tools_dir"
export PATH="$HOME/.local/bin:$PATH"
dist --version
```

Do not run workspace builds/tests on the Linux CI runner. Use the existing CI
results. For a local smoke build only when capacity is available:

```bash
CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=/data/cache/targets/release-dry \
  cargo build --locked --release -p squad-cli
/data/cache/targets/release-dry/release/squad --version
# After all binary inspection is complete:
rm -rf /data/cache/targets/release-dry
```

That native dev2 build is **not** the distributed Linux artifact: dev2 has newer
glibc. The dist Linux matrix must remain `ubuntu-22.04` for the documented 2.35
floor for x86-64 GNU. Starting with the planned **2.0** release, ARM64
GNU and ARM64/x86-64 static musl are added on the same x86-64 runner. ARM64
cross-builds use pinned cargo-zigbuild/Zig, with a GNU glibc 2.28 floor. The
macOS release runner is `squad-mac-release` (Apple Silicon). See
[the current ARM64/musl report](../reports/linux-arm64-musl.md) for the exact refreshed build/board proof and limitations. The [earlier lane report](../reports/v1.0.x-linux-arm64.md) is historical evidence for its own source checkpoint.

`release.yml` is intentionally hand-maintained under `allow-dirty = ["ci"]`.
After `dist generate`, restore/review the `./update-homebrew-tap` path, download
retries, changelog validation/notes, release concurrency and prerelease latest
policy. Do not accept the generated file blindly.

## Beta publication procedure (historical reference)

First integrate this branch into `integration/v0.9.0-rc1` using the normal review
process. Tag the tested integration commit containing these fixes, not an older
branch tip. The following commands assume that integration has happened:

```bash
git fetch origin
git switch integration/v0.9.0-rc1
git pull --ff-only origin integration/v0.9.0-rc1
test -z "$(git status --porcelain)"
TAG=v0.9.0-beta.1
python3 scripts/release-notes.py "$TAG" > /tmp/squad-release-notes.md
cat /tmp/squad-release-notes.md
dist plan --tag "$TAG" --output-format=json > /tmp/squad-release-plan.json
jq -e '.announcement_tag == "v0.9.0-beta.1" and .announcement_is_prerelease == true and (.releases | length == 1)' /tmp/squad-release-plan.json
actionlint .github/workflows/*.yml
shellcheck install.sh scripts/update-homebrew-tap.sh scripts/test-update-homebrew-tap.sh
bash scripts/test-update-homebrew-tap.sh
git rev-parse HEAD
gh run list --workflow ci.yml --commit "$(git rev-parse HEAD)" --limit 10
```

Verify all CI jobs on that exact SHA are green; a plan does not prove tests.
The changelog's beta section is dated 2026-12-02; update the date if publication
moves. Review the extracted section, including its size and user-facing wording.
Do not include private reports or credentials in release notes.

Before tagging, inspect the Actions queue and runner availability. CI no longer
runs on tag pushes, but already queued branch/main runs still exist. Let needed
exact-SHA tests finish. Cancel only obsolete runs explicitly by ID:

```bash
gh run list --status queued --limit 30
gh run list --status in_progress --limit 30
# Only after identifying an obsolete run:
# gh run cancel RUN_ID
```

If a runner is offline: **recommended** restore it and wait; alternatively defer
the tag; or stop. Do not retag to try to obtain runner priority.

Owner publication commands, after the checks above:

```bash
git tag -a "$TAG" -m "Squad $TAG"
git push origin "refs/tags/$TAG"
gh run list --workflow release.yml --branch "$TAG" --limit 5
```

Watch `plan`, all `build-local-artifacts` platforms, `build-global-artifacts`,
`host`, `announce`, and the custom tap job. Beta tap update must be **skipped**.
Host downloads retry once on failure, and a second failure is fatal. Release
creation is not blindly retried: if a release already exists, inspect it before
rerunning. Use the run URL in GitHub, or `gh run view RUN_ID --log-failed`.

The beta is created with `--prerelease --latest=false`. The normal install script
and tap stay stable; beta users explicitly opt in:

```bash
curl -qfsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh \
  | bash -s -- --version v0.9.0-beta.1 --dir "$HOME/.local/bin/squad-beta"
"$HOME/.local/bin/squad-beta/squad" --version
```

## Prepare a version

Use `scripts/release/bump-version.sh NEW_VERSION` from a clean tree. It refuses
non-increasing SemVer versions, including an equal-version rerun; `--dry-run`
prints the planned file list without editing. `--check NEW_VERSION` checks a
candidate even while its bump is uncommitted. It checks all seven crate manifests
(inheritance counts), internal requirements and lock entries, dated changelog,
current documentation claims and literal shipping notices. Historical reports,
media captions, migration markers and semantic-version comparison fixtures stay
at their recorded versions. Add new current-version claim formats to the tool
and fixtures when adding documentation. Do not blanket-replace old evidence.

The tool requires Python 3.10 or newer. Without Unreleased it dates an undated
top section; it refuses to overwrite an existing versioned release section.
Its date is the UTC invocation date; run
it again from the unbumped clean base if tag day changes. Review the diff and
curate the new changelog section before committing; the tool does not invent
release claims. Follow the checklist below for stable publication.

## 1.0.0 tag day

See the [mechanics rehearsal report](../reports/v1.0.0-release-mechanics.md) for
retained checks and the unresolved full-gate timeouts. Do not treat the local
mechanics rehearsal as a green publication gate.

These commands publish only after the reviewed preparation commit has passed CI
on Linux and macOS. Run from the accepted integration commit in a clean checkout.
The owner must resolve or explicitly accept the open product acceptance items in
[the notes draft](notes-1.0.0-draft.md) before tagging.

1. Prepare and inspect the bump:

   ```bash
   git switch -c release-1.0.0
   scripts/release/bump-version.sh 1.0.0 --dry-run
   scripts/release/bump-version.sh 1.0.0
   scripts/release/bump-version.sh 1.0.0 --check
   git diff --check
   git diff
   ```

   Check every printed file; preserve beta history and media provenance. Curate
   the dated changelog and reconcile the notes draft with accepted work.

2. Validate the stable plan and run the gate:

   ```bash
   dist --version # must be cargo-dist 0.34.0
   dist plan --tag v1.0.0 --output-format=json > /tmp/squad-1.0.0-plan.json
   jq -e '.announcement_tag == "v1.0.0" and .announcement_is_prerelease == false and .releases[0].app_version == "1.0.0"' /tmp/squad-1.0.0-plan.json
   python3 scripts/release-notes.py v1.0.0 > /tmp/squad-1.0.0-notes.md
   cat /tmp/squad-1.0.0-notes.md
   bash scripts/test-bump-version.sh
   bash scripts/test-update-homebrew-tap.sh
   shellcheck scripts/release/bump-version.sh scripts/test-bump-version.sh scripts/update-homebrew-tap.sh scripts/test-update-homebrew-tap.sh install.sh
   actionlint .github/workflows/*.yml
   export CARGO_TARGET_DIR="$HOME/squad-targets/release-mech" CARGO_BUILD_JOBS=10
   env -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
   rm -rf -- "$CARGO_TARGET_DIR"
   unset CARGO_TARGET_DIR CARGO_BUILD_JOBS
   ```

   Check every exit status. Review generated notes; no provider calls are needed.

3. Commit preparation and integrate through review, then verify the exact
   integrated SHA, not just the preparation branch:

   ```bash
   git add -u
   git commit -m 'chore(release): 🚀 prepare 1.0.0'
   # Submit/integrate through the repository review process, then fetch accepted main.
   git fetch origin
   git switch --detach origin/main
   git rev-parse HEAD
   test -z "$(git status --porcelain)"
   scripts/release/bump-version.sh 1.0.0 --check
   gh run list --repo shoemoney/squad --workflow ci.yml --commit "$(git rev-parse HEAD)" --limit 10
   gh secret list --repo shoemoney/squad
   gh api repos/shoemoney/squad/actions/runners --jq '.runners[] | {name,status,busy,labels:[.labels[].name]}'
   ```

   Check Linux/macOS CI is green on this SHA, release runners are available and
   `HOMEBREW_TAP_TOKEN` exists with tap Contents and Pull requests write. Secret
   names alone do not prove scopes. Do not stop services to free a runner.

4. Publish the tested commit, once:

   ```bash
   TAG=v1.0.0
   git tag -a "$TAG" -m "Squad $TAG"
   git push origin "refs/tags/$TAG"
   gh run list --repo shoemoney/squad --workflow release.yml --branch "$TAG" --limit 5
   # Set RUN_ID from the output; inspect completion and any failed logs:
   gh run view "$RUN_ID" --repo shoemoney/squad
   gh release view "$TAG" --repo shoemoney/squad --json tagName,isDraft,isPrerelease,assets
   curl -qfsSL https://api.github.com/repos/shoemoney/squad/releases/latest | jq -e '.tag_name == "v1.0.0"'
   ```

   Check all build/host/announce jobs pass and the stable tap job actually runs.
   Stable publication uses GitHub automatic latest selection, not `--latest=true`.
   Inspect a tap failure even if the release workflow is green.

5. Verify public installs on clean macOS arm64 and Linux x64 machines. First use
   the anonymous checksum/archive checks below, then the installer:

   ```bash
   verify_dir=$(mktemp -d)
   curl -qfsSL https://raw.githubusercontent.com/shoemoney/squad/v1.0.0/install.sh -o "$verify_dir/install.sh"
   bash "$verify_dir/install.sh" --dir "$verify_dir/bin"
   "$verify_dir/bin/squad" --version | grep '^squad 1.0.0 '
   "$verify_dir/bin/squad" --help
   rm -rf -- "$verify_dir"
   ```

   Check the candidate tap PR on both platforms using the Homebrew procedure
   below; review its hashes, merge it through review, then verify tap main from a
   clean installation:

   ```bash
   brew update
   brew install shoemoney/tap/squad
   squad --version | grep '^squad 1.0.0 '
   brew test shoemoney/tap/squad
   brew audit --strict shoemoney/tap/squad
   brew linkage --test squad
   ```

   Check default latest selection, version, tests, audit and linkage. Record exact tag/SHA and installation
   receipts before declaring public release acceptance. The local mechanics
   rehearsal does not replace these public checks.

## Anonymous assets and checksum verification

No new assets exist until publication. Run this from a fresh directory for each
tag, with no authentication. `curl -q` ignores local curl configuration.

```bash
TAG=v0.9.0-beta.1 # repeat with v1.0.0
verify_dir=$(mktemp -d)
cd "$verify_dir"
curl -qfsSL "https://api.github.com/repos/shoemoney/squad/releases/tags/$TAG" > release.json
jq '{tag_name,draft,prerelease,assets:[.assets[].name]}' release.json
curl -qfsSL https://api.github.com/repos/shoemoney/squad/releases/latest | jq .tag_name
for target in aarch64-apple-darwin x86_64-unknown-linux-gnu; do
  archive="squad-cli-$target.tar.xz"
  base="https://github.com/shoemoney/squad/releases/download/$TAG"
  curl -qfSLO "$base/$archive"
  curl -qfSLO "$base/$archive.sha256"
  sha256sum -c "$archive.sha256" # macOS: shasum -a 256 -c "$archive.sha256"
  tar -tJf "$archive"
done
curl -qfSLO "$base/sha256.sum"
curl -qfSLO "$base/source.tar.gz"
curl -qfSLO "$base/source.tar.gz.sha256"
curl -qfSLO "$base/squad.rb"
sha256sum -c source.tar.gz.sha256
# Extract and execute only the matching host platform:
tar -xJf squad-cli-x86_64-unknown-linux-gnu.tar.xz
./squad-cli-x86_64-unknown-linux-gnu/squad --version
objdump -T ./squad-cli-x86_64-unknown-linux-gnu/squad \
  | sed -n 's/.*(GLIBC_\([0-9.]*\)).*/\1/p' | sort -Vu | tail -1
ldd ./squad-cli-x86_64-unknown-linux-gnu/squad
```

Through 1.0.0, expect two platform archives. For the planned 2.0 release,
expect five: macOS ARM64, Linux GNU ARM64/x86-64, and static musl ARM64/x86-64.
Extend the verification loop above with `aarch64-unknown-linux-gnu`,
`aarch64-unknown-linux-musl` and `x86_64-unknown-linux-musl` for those releases.
Also expect each archive's checksum, `source.tar.gz` and its checksum,
`sha256.sum`, rendered `squad.rb`, and `dist-manifest.json`. No cargo-dist shell
or PowerShell installers are configured: `install.sh` is repository-maintained.
The archive root is `squad-cli-TARGET/` with executable `squad`. Verify every
unified-checksum entry whose file is present; do not assume the generated formula
artifact is an approved stable tap update. For beta, latest remains the prior
stable and the release has `prerelease=true`, `draft=false`.

The distributed x86-64 GNU floor is GLIBC_2.35; ARM64 GNU is GLIBC_2.28.
Before upload, `scripts/check-linux-artifacts.py` checks ELF architecture and
rejects newer glibc symbol requirements or dynamic musl executables. After
1.0.0, Alpine and older glibc use the matching static musl archive. These are
ABI checks, not full distribution tests; 32-bit ARM userlands remain source-only.
The installer maps `uname -m` aliases to x86-64 or ARM64, selects GNU only on
positively identified glibc meeting that target's floor, and selects static musl
on older glibc or musl. Unknown libc stops before download; `--musl` is an explicit
Linux override. Checksum verification and staged `--version` execution must pass
before replacing an existing binary. Keep ARM64/musl off the 1.0.0 release and
do not integrate this lane until 1.0.0 is tagged.

## Homebrew: beta skips, stable needs a reviewed merge

The stable formula remains v0.8.0 throughout beta. Both the reusable workflow and
updater reject prereleases. The generated beta `squad.rb` is an artifact only;
there is no beta formula. Use the explicit installer command above.

For 1.0.0, `HOMEBREW_TAP_TOKEN` needs tap Contents and Pull requests write.
The updater's failure is nonfatal to the published release: inspect its summary.
A missing token must be fixed by the owner in repository Actions secrets; do not
print it. Recovery after publication:

```bash
scripts/update-homebrew-tap.sh v1.0.0 --dry-run
scripts/update-homebrew-tap.sh v1.0.0
# Inspect the proposed Formula/squad.rb and choose its PR number in the tap UI.
```

The updater opens/reuses a PR; it never merges it. v0.8.0 was proposed by
[PR #7](https://github.com/shoemoney/homebrew-tap/pull/7) and merged by shoemoney
on 2026-12-02. Tap auto-merge was disabled when checked. Its current PR CI installs
tap main, so green PR checks do **not** prove the candidate formula works.

Before merging, use a disposable clean Linux Homebrew container (or fresh macOS
account/VM). For candidate PR `N`, with no existing Squad installation:

```bash
export HOMEBREW_NO_AUTO_UPDATE=1
brew tap shoemoney/tap
tap_dir=$(brew --repository shoemoney/tap)
TAP_PR=N # replace with the reviewed PR number
git -C "$tap_dir" fetch origin "pull/$TAP_PR/head"
git -C "$tap_dir" checkout --detach FETCH_HEAD
grep 'version ' "$tap_dir/Formula/squad.rb"
brew install shoemoney/tap/squad
squad --version # must be squad 1.0.0
brew test shoemoney/tap/squad
brew linkage --test squad
```

Inspect archive URLs/hashes before install. Verify both macOS arm64 and Linux x64;
then merge the tap PR through normal review. Repeat a clean install against tap
main after merge. Do not test the candidate by installing tap main and comparing
its version to itself. If install fails: **recommended** fix/retest the PR;
alternatively defer the tap merge and offer manual install; or stop publication
acceptance and roll forward a fix. No direct tap push is required.

## Failure recovery and rollback (owner commands only)

**Recommended:** fix forward with a new version, keeping immutable published
tags. An artifact-download failure before release creation can be rerun after
checking upstream artifact availability. If release creation succeeded but a
later job failed, inspect the existing release; do not blindly rerun `host`.
For tap-only failure rerun the updater, not publication.

Other paths: withdraw a demonstrably bad release, or stop and leave it unpublished
while investigating. If withdrawing, first cancel the release run and close any
unmerged tap update PR. Preserve the SHA and logs locally; never preserve secrets.
These commands are documented here and were **not executed** in the dry run:

```bash
BAD_TAG=v0.9.0-beta.1 # choose the actual bad tag carefully
# gh run cancel RELEASE_RUN_ID
BAD_SHA=$(git rev-parse "$BAD_TAG^{commit}")
printf '%s %s\n' "$BAD_TAG" "$BAD_SHA"
# If published, remove the bad release and its uploaded assets:
gh release delete "$BAD_TAG" --yes
# Delete the remote/local tag only if withdrawal is intended:
git push origin ":refs/tags/$BAD_TAG"
git tag -d "$BAD_TAG"
```

Never reuse a withdrawn published version: clients and caches may retain it.
Use `v0.9.0-beta.2` or `v1.0.1` after fixes and fresh gates. Removing a release does
not roll back installed binaries, sessions or databases. Keep a backup of user
data before installing an older binary; backward schema compatibility is not
proved by this rehearsal. If latest points to a bad stable release, restore the
last known-good stable via `gh release edit v0.8.0 --latest` after verifying it.
If the bad stable tap PR merged, open a reviewed revert/update PR in the tap;
do not push its main. Existing users choose reinstalling a known-good pinned
archive after safeguarding data, waiting for the fixed version, or stopping use.
