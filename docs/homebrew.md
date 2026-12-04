# 🍺 Homebrew: stable releases

[Install guide](install.md) · [Verification scope](install-proof/README.md)

## 🧰 Prerequisites

| Use | Requirements |
|:--|:--|
| 📦 Install Squad | Existing Homebrew; macOS arm64 or Linux x64 |
| 🛠️ Maintain the tap | Authenticated `gh`, `jq`, Python 3.9+, curl, Git and standard system utilities |
| 🔐 Publish a tap update | `GH_TOKEN` with write access to the separate tap, plus the maintainer tools |

## 🚀 Install or update

```bash
brew install shoemoney/tap/squad
squad --version
squad --help
```

> 👀 **You should see:** the stable formula installed, then the binary's version and help. These commands were checked against the formula template; native Homebrew installation was **not run in this Linux pass**.

```bash
brew update
brew upgrade squad
```

> 👀 **You should see:** a formula update and upgrade, or a message that Squad is current. The formula changes only after the tap update is merged. This repository supplies a stable-formula template, not evidence of the tap’s current contents; use the [tagged installer route](install.md) for an explicit prerelease.

## 🔁 How a release reaches the tap

```mermaid
flowchart TD
    Release[Published release] --> Stable{Latest stable?}
    Stable -->|No| Skip[Skip formula update]
    Stable -->|Yes| Render[Verify checksums and render formula]
    Render --> PR[Push tap branch and open or reuse PR]
    PR --> Review[Review and merge]
    Review --> Upgrade[brew update and upgrade]
```

The source is [dist/homebrew/squad.rb](../dist/homebrew/squad.rb). It installs the binary, shell completions and manual page for macOS arm64 and Linux x64. Its test checks version and help. [update-homebrew-tap.sh](../scripts/update-homebrew-tap.sh) reads release metadata and published checksum sidecars, renders the template, pushes `chore/squad-<tag>` to `shoemoney/homebrew-tap`, and opens or reuses a PR. It does not push the tap default branch or force-push a reused branch.

[The release hook](../.github/workflows/update-homebrew-tap.yml) runs after announcement. An update failure produces an annotation and job summary while leaving the published release successful. Read that job's recovery instructions, fix the reported issue, then rerun it. Prereleases/drafts are skipped; a delayed older stable job cannot propose a downgrade.

<details>
<summary>🔐 Maintainer authentication</summary>

The source repository's Actions secret is **HOMEBREW_TAP_TOKEN**, passed to the updater as **GH_TOKEN**. Use a fine-grained token restricted to `shoemoney/homebrew-tap` with Contents and Pull requests read/write and Metadata read. A classic token can use `public_repo`. The source repository's ordinary `GITHUB_TOKEN` cannot write the separate tap. The updater uses Git's credential helper rather than embedding a token in a remote URL.

Do not copy token values into docs, logs or issue reports.

</details>

## 🧪 Maintainer validation

From the repository root:

```bash
scripts/update-homebrew-tap.sh --help
scripts/test-update-homebrew-tap.sh
```

> 👀 **You should see:** updater usage, then offline fixture results. Fixtures do not publish a tap update.

With `SQUAD_VERSION` set to an existing **stable** release tag:

```bash
: "${SQUAD_VERSION:?Set SQUAD_VERSION to a published stable release tag}"
scripts/update-homebrew-tap.sh "$SQUAD_VERSION" --dry-run > /tmp/squad-formula.rb
ruby -c /tmp/squad-formula.rb
```

> 👀 **You should see:** `Syntax OK`. Dry run reads metadata and checksum files but does not clone, commit, push or open a PR. A beta tag is skipped and does not produce a formula. Never mistake an empty skipped output for a validated formula.

Native `brew style`, `brew audit`, installation and formula tests remain separate checks on a Homebrew machine. The [Linux documentation matrix](install-proof/README.md) does not prove them.

**Next:** 📦 install the stable formula · 🛠️ inspect a dry-run formula · ↩️ use the installer if you need a published prerelease.
