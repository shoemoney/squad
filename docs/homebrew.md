# Homebrew releases

`shoemoney/homebrew-tap` keeps `Formula/squad.rb` as the stable formula for
macOS arm64 and Linux x64. Install with `brew install shoemoney/tap/squad`;
existing installations update with `brew update && brew upgrade squad` after
the tap PR is merged.

## Publishing route

Cargo-dist 0.34.0's built-in Homebrew publisher checks out the tap and pushes
commits directly to its default branch. We use a custom post-announcement job
instead: `scripts/update-homebrew-tap.sh <tag>` reads published release metadata,
downloads each platform's `.sha256` file, fills the existing
`dist/homebrew/squad.rb` template, pushes `chore/squad-<tag>` to the tap, and opens
or reuses a PR. It never pushes the tap's default branch. A rerun reuses the
branch without force-pushing. Already-current formulae need no PR.

The release workflow calls `.github/workflows/update-homebrew-tap.yml` after
`announce` succeeds. The update step uses `continue-on-error`; a failure emits
an error annotation and a job summary with recovery instructions, while the
published release stays successful. Review the Release run's Homebrew job
when a tap PR does not appear. Fix the reported problem, then rerun the job or
run the script locally.

Cargo-dist 0.34.0 generates custom workflow references with an invalid `$/`
prefix. `release.yml` retains the corrected `./.github/workflows/...` reference;
`allow-dirty = ["ci"]` prevents dist from overwriting or rejecting that correction.
When updating cargo-dist, review/regenerate the workflow explicitly, retain the
post-announcement hook, and remove this exception once generation produces a
valid relative workflow reference.

Prerelease tags (including `v0.9.0-beta.1`) and releases marked prerelease/draft
are skipped. There is no separate beta formula in this tap. Live updates also
skip a tag that is no longer GitHub's latest stable release, preventing delayed
old release jobs from proposing downgrades. Merge the newest tap PR and close
superseded version PRs if several stable releases land before review.

## Required secret

Create **`HOMEBREW_TAP_TOKEN`** in **shoemoney/squad → Settings → Secrets and
variables → Actions → Repository secrets**:

- Recommended: fine-grained personal access token owned by an account with tap
  access, restricted to **shoemoney/homebrew-tap**, with **Contents: Read and
  write**, **Pull requests: Read and write**, and the implicit **Metadata: Read**.
- A classic PAT may instead use **`public_repo`**, since both repositories are
  public. No `workflow` scope is needed: the updater changes only the formula.

The source repository's `GITHUB_TOKEN` cannot write the separate tap. The token
is passed as `GH_TOKEN`; it is never printed or embedded in a remote URL. The
script uses `gh`'s Git credential helper for push authentication.

## Dry run and validation

```sh
./scripts/update-homebrew-tap.sh v0.5.0 --dry-run > /tmp/squad.rb
ruby -c /tmp/squad.rb
./scripts/test-update-homebrew-tap.sh
shellcheck scripts/*.sh setup.sh
```

Dry run prints only the formula to stdout, downloads checksum files, and does
not clone, commit, push, or open a PR. Diagnostics go to stderr. It can render an
older stable release for comparison even if a newer stable release exists.
It needs `gh`, `jq`, `curl`, and Python 3; live mode also needs Git and the token.
Use `gh auth login` for local release metadata reads.

For a manual tap update, download both archives as well, require HTTP 200, and
verify each with `sha256sum -c <archive>.sha256`. The formula's hashes must come
from the published checksum files, not locally computed replacements. Run
`ruby -c Formula/squad.rb`, plus `brew style` and `brew audit` if Homebrew is
already installed. Native macOS installation and `brew test` require a Mac.

Maintainer updater prerequisites: authenticated `gh`, `jq`, Python 3.9+, `curl` and `git`, plus standard system utilities. These are not needed by `brew install shoemoney/tap/squad`. Run `scripts/update-homebrew-tap.sh --help` to inspect usage without network access or changes.
