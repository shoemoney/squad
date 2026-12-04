# ✅ Installation and documentation checks

[Install](../install.md) · [First result](../getting-started.md) · [Pricing](../pricing-and-limits.md)

## 🧰 Scope and prerequisites

Checked **2026-12-03 America/Chicago** on Linux. Fresh containers used the host Docker daemon through `sudo -n docker`, the default bridge, nonroot installation, an empty test HOME and `env -i PATH=/usr/bin:/bin HOME=/home/tester`. No container daemon or networking manager was started. The repository matrix driver was read but not run unchanged because its Linux path requests host networking; the fresh matrix here used the default bridge. No provider generation, OpenRouter credential or workspace build was used.

The release under explicit-tag test was **v0.9.0-beta.1**. Unpinned stable routes resolved to **v0.8.0**. Those are dated observations, not versions readers need to hard-code into their install command. The branch's first-run behavior was checked by reading implementation and regression tests; the published beta does not prove those newer screens.

## 📦 Fresh Linux install matrix

The commands below abbreviate the URL as `INSTALLER` only in this evidence table: `https://raw.githubusercontent.com/shoemoney/squad/main/install.sh`. The [install guide](../install.md) contains complete runnable blocks.

| Image | Command / case | Result |
|:--|:--|:--|
| 🐧 `debian:12` | Prerequisites: `apt-get update`, then install ca-certificates, curl, tar and xz-utils | Passed as container root; docs use sudo on a normal user host |
| 🐧 `fedora:latest` | Prerequisites: `dnf install -y ca-certificates curl tar xz` | Passed as container root |
| ✅ Both | `curl -fsSL INSTALLER \| bash` | Stable installed; checksum, version and help passed |
| ✅ Both | `wget -qO- INSTALLER \| bash` | Stable installed; checksum, version and help passed; wget was added for this alternative |
| ✅ Both | Curl and wget pipelines with `bash -s -- --version v0.9.0-beta.1` | Published beta installed successfully |
| ✅ Both | Download installer, `bash install.sh --help` | Usage and supported flags printed |
| ✅ Both | `bash install.sh --version "$SQUAD_VERSION" --dir "$HOME/bin"` with the published beta tag | Nonroot custom install and version passed |
| ✅ Both | Same tagged custom route with `--dry-run` | Platform/release/destination printed; no archive installation |
| ✅ Both | `bash install.sh --uninstall --dir "$HOME/bin"` | Removed custom binary |
| ✅ Both | Complete manual Linux latest-stable archive block | SHA-256 passed; extracted binary installed; version/help passed |
| ✅ Both | Branch `install.sh`, beta install, custom install, dry run, default/custom removal | Passed against real published assets |
| ✅ Both | `squad doctor` without a key | Expected exit 1 and missing-key next step; no provider contact |

Every Linux installation block was also extracted from the final guide and executed in fresh containers with the published beta tag supplied where a variable was required. PATH remained `/usr/bin:/bin` until the block's own export. The manual archive block uses a subshell with `set -e` so a failed checksum stops installation.

The initial doctor harness used `set -e` before its expected-failure assertion, so it labelled the check failed before testing the exit. A corrected check captured the exit explicitly and passed on both images. This was a harness mistake, not an installation failure.

## 🍎 What was not run here

| Route / behavior | Check and limitation |
|:--|:--|
| 🍎 Native macOS installer | Checked against [installer](../../install.sh), platform logic and stock-machine tests; not executed on macOS in this pass |
| 🍺 `brew install`, `brew update`, `brew upgrade`, style/audit/formula runtime tests | Formula/updater inspected; Homebrew absent from this execution matrix, commands untested here |
| 🛠️ Source build | Removed pinned source-build recipe from the newcomer guide; repository development instructions remain separate; no build claimed |
| 🔑 Interactive setup and first saved result on current branch | [Wizard](../../crates/squad-cli/src/wizard.rs), [destination](../../crates/squad-cli/src/wizard/setup_destination.rs), [quota](../../crates/squad-cli/src/wizard/quota.rs), [unavailable choices](../../crates/squad-cli/src/wizard/unavailable.rs) and [PTY tests](../../crates/squad-cli/tests/pty.rs) read; not freshly executed |
| 💰 Current guided admission | [Quotes/bounds](../../crates/squad-core/src/router/bounds.rs), [stage approval](../../crates/squad-core/src/router/stage_approval.rs), [budget recovery](../../crates/squad-core/src/router/budget_recovery.rs) and [guided tests](../../crates/squad-tui/tests/guided_chain_forecast.rs) read; no real paid run |

Homebrew maintainer checks **did** run locally: updater `--help`, offline updater fixtures, stable **v0.8.0** `--dry-run`, and Ruby syntax validation. Fixtures passed and the rendered real-release formula returned `Syntax OK`. Dry run downloaded checksum sidecars but published nothing.

<details>
<summary>📚 Prior macOS evidence, kept as historical records</summary>

The existing [macOS installer](refresh-macos-installer.txt), [archive](refresh-macos-archive.txt), [source install](refresh-source.txt), [branch fixture](refresh-branch-offline.txt), [journey](refresh-offline-journeys.json) and [keyboard](refresh-keys.json) transcripts belong to the prior documentation pass. They are not fresh checks of this branch. The prior [Homebrew attempt](refresh-macos-homebrew.txt) failed under its inherited sandbox restriction. It is not proof that Homebrew installation succeeds or that the formula itself fails.

The separately maintained [live first-run report](../reports/v1.0.0-first-run-live.md) and [cost examples](../live-run-costs.md) describe real runs with their own frozen sources and limitations.

</details>

## ⚠️ Source discrepancies retained honestly

- 🐧 **Mixed libc host:** the host has glibc 2.43 and `/lib/ld-musl-x86_64.so.1`. The installer checks for any musl loader before reading glibc, so a native offline-fixture run was misclassified as musl: 8 passed, 37 failed. The same fixtures then passed inside both stock glibc containers: **45 passed, 0 failed, 0 skipped** in each. This script behavior is reported, not changed here.
- 📁 **Destination timing:** setup proves its settings destination before catalog download/checks. The binary installer checks its output directory after release downloads. The docs distinguish these mechanisms.
- 🆓 **Exhausted quota:** the branch renders three action rows, plus F1/? help. It does not render four action rows. The docs list all available controls rather than inventing a fourth action.
- 💰 **Paid scan pricing:** setup scan consent renders an at-most bound and scope, without a separate likely price. Guided step quotes render likely and maximum. The docs state this distinction.

## 🎞️ Media needing refresh

No images or recordings were changed.

| Existing media | Mismatch / limitation |
|:--|:--|
| 🎬 [setup.gif](../media/v0.9.0/setup.gif), matching setup.mp4 and setup evidence/crops | Inspected contact sheet shows old “Saved only after you choose models” wording; current key screen also names the explicit save-and-try-later action. Older footage does not show destination choices or quota handling. Removed it as the current first-run walkthrough. |
| 🎬 [chain.gif](../media/v0.9.0/chain.gif), matching chain.mp4 | Historical fixture chain predates the current whole-chain forecast and paid admission behavior; do not use it as proof of current paid Enter/limit behavior. |
| 🖼️ [Historical terminal screenshots](../reports/ux-rounds/round-4-terminal/README.md) and themes media | Dated terminal/theme evidence, not current 1.0 setup or price-screen captures |

[Recording provenance](../media/v0.9.0/index.md) identifies fixture responses and source. The remaining older recordings were not exhaustively replayed in this pass; no current-screen match is claimed for them.

## 🔗 Integration link

The local link check found one expected integration dependency: `../ROADMAP.md` in the install platform grid. That root page is assigned to another documentation lane and is absent from this checkout; the required future-feature link is retained. All other checked local targets exist.

## 🧩 Diagrams and cleanup

All **six** Mermaid blocks in these assigned pages rendered successfully using `npx -y @mermaid-js/mermaid-cli@11`, with Puppeteer `executablePath=/usr/bin/google-chrome`, `headless=new`, and `--no-sandbox`. The install, first-run and pricing PNGs were visually inspected. Rendering used scratch files under `/var/tmp`, not new repository media.

Owned containers and scratch files were removed after checking. No preexisting container or service was changed. No build/test gate or native terminal qualification is implied by this documentation pass.

**Next:** 🚀 follow [installation](../install.md) · 🔧 use [message-specific recovery](../troubleshooting.md) · ⏹️ stop without configuring a provider.
