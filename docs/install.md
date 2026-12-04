# 📦 Install Squad

[Back to Squad](../README.md) · [First run](getting-started.md) · [Verification transcripts](install-proof/README.md)

## 🎯 Pick a version

| Route | Version |
|:--|:--|
| Installer without a tag | Latest published stable release, **v0.8.0** when checked 2026-12-02 |
| `brew install shoemoney/tap/squad` | Published tap formula, **v0.8.0** when checked; updates follow merged tap changes |
| Installer with `--version` | That exact published tag, including prereleases if their assets exist |
| Source instructions below | This **1.0.0** development branch |

Homebrew has no beta formula. A branch version is not evidence that a release exists. Check [Releases](https://github.com/shoemoney/squad/releases) before selecting any tag. These docs describe the branch; installed stable features can differ. Check `squad --version` and `squad --help`.

## 🧰 Prerequisites

| Platform | Release support | Required tools |
|:--|:--|:--|
| macOS Apple silicon | Native arm64 archive | Bash, curl, CA certificates and system tar (built-in xz support); install Homebrew separately for the brew route |
| Linux x64 | GNU archive, glibc **2.35+** | Bash, curl, CA certificates, tar, xz; install Homebrew separately for the brew route |
| Intel Mac, Windows, Linux arm64, Alpine/musl | No prebuilt release | No verified install route in this guide |

Linux prerequisites (administrator access required):

```bash
# Debian / Ubuntu
sudo apt-get update
sudo apt-get install -y ca-certificates curl tar xz-utils
```

```bash
# Fedora
sudo dnf install -y ca-certificates curl tar xz
```

The installer also checks standard utilities `uname`, `mkdir`, `mktemp`, `rm`, `cp`, `mv` and `chmod` (Linux: `coreutils`), plus `sha256sum` or macOS `shasum`. Linux requires system `ldd` and `timeout` (coreutils); macOS uses system `sysctl` for Rosetta detection. Optional `xattr` removes quarantine. No awk or external text parser is needed. Missing commands are diagnosed before downloads with package-manager instructions.

## 🚀 Installer — macOS arm64 and Linux x64

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

The installer checks the archive's SHA-256 checksum, installs into `~/.local/bin` without sudo and prints a PATH instruction if needed. Add that printed instruction to your shell profile for future terminals.

<details>
<summary>Inspect, pin a release or uninstall</summary>

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o install.sh
less install.sh
bash install.sh --version v1.0.0
```

The published beta can be installed explicitly in a separate directory, leaving the stable binary in place:

```bash
bash install.sh --version v0.9.0-beta.1 --dir "$HOME/.local/bin/squad-beta"
"$HOME/.local/bin/squad-beta/squad" --version
```

For another published prerelease, set `SQUAD_VERSION` to its exact tag, then run:

```bash
: "${SQUAD_VERSION:?Set SQUAD_VERSION to a published release tag first}"
bash install.sh --version "$SQUAD_VERSION"
```

```bash
bash install.sh --uninstall
# For the separate beta location, retain its directory:
bash install.sh --uninstall --dir "$HOME/.local/bin/squad-beta"
```

Uninstall removes the binary and retains configuration and sessions.

</details>

## 🍺 Homebrew — macOS arm64 and Linux x64

Requires an existing Homebrew installation:

```bash
brew install shoemoney/tap/squad
squad --version
squad --help
```

To update:

```bash
brew update
brew upgrade squad
```

[Tap update process](homebrew.md). The isolated fresh-HOME test hit a Homebrew sandbox restriction on this host; the transcript records that failure. The real user's Homebrew was not changed.

## 📥 Manual archive

Requires curl, tar, a checksum utility, and xz only when tar lacks built-in xz support. Run in an empty download directory for a fresh installation. For an existing installation, use the guarded installer above; these manual commands are not an upgrade or package-manager replacement procedure. Stable source-version bumps update these pinned examples to the prepared tag; confirm that tag exists on [Releases](https://github.com/shoemoney/squad/releases) before downloading.

**macOS arm64:**

```bash
(
  { curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-aarch64-apple-darwin.tar.xz || {
    download_status=$?
    printf '%s\n' 'The archive download failed; nothing was installed.' 'A — Retry this complete recipe (recommended).' 'B — Stop; keep existing installations unchanged and inspect or delete the downloaded files.' >&2
    exit "$download_status"
  }; } &&
  { curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-aarch64-apple-darwin.tar.xz.sha256 || {
    download_status=$?
    printf '%s\n' 'The archive download failed; nothing was installed.' 'A — Retry this complete recipe (recommended).' 'B — Stop; keep existing installations unchanged and inspect or delete the downloaded files.' >&2
    exit "$download_status"
  }; } &&
  { shasum -a 256 -c squad-cli-aarch64-apple-darwin.tar.xz.sha256 || { printf '%s\n' 'The archive checksum did not match; nothing was installed.' 'A — Delete the downloaded archive and checksum, then retry this complete recipe (recommended).' 'B — Stop; keep existing installations unchanged and retain the files only for inspection.' >&2; exit 1; }; } &&
  tar -xJf squad-cli-aarch64-apple-darwin.tar.xz &&
  mkdir -p "$HOME/.local/bin" &&
  install -m 0755 squad-cli-aarch64-apple-darwin/squad "$HOME/.local/bin/squad" &&
  "$HOME/.local/bin/squad" --version &&
  "$HOME/.local/bin/squad" --help
) && export PATH="$HOME/.local/bin:$PATH"
```

**Linux x64:**

```bash
(
  { curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz || {
    download_status=$?
    printf '%s\n' 'The archive download failed; nothing was installed.' 'A — Retry this complete recipe (recommended).' 'B — Stop; keep existing installations unchanged and inspect or delete the downloaded files.' >&2
    exit "$download_status"
  }; } &&
  { curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256 || {
    download_status=$?
    printf '%s\n' 'The archive download failed; nothing was installed.' 'A — Retry this complete recipe (recommended).' 'B — Stop; keep existing installations unchanged and inspect or delete the downloaded files.' >&2
    exit "$download_status"
  }; } &&
  { sha256sum -c squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256 || { printf '%s\n' 'The archive checksum did not match; nothing was installed.' 'A — Delete the downloaded archive and checksum, then retry this complete recipe (recommended).' 'B — Stop; keep existing installations unchanged and retain the files only for inspection.' >&2; exit 1; }; } &&
  tar -xJf squad-cli-x86_64-unknown-linux-gnu.tar.xz &&
  mkdir -p "$HOME/.local/bin" &&
  install -m 0755 squad-cli-x86_64-unknown-linux-gnu/squad "$HOME/.local/bin/squad" &&
  "$HOME/.local/bin/squad" --version &&
  "$HOME/.local/bin/squad" --help
) && export PATH="$HOME/.local/bin:$PATH"
```

Linux ARM64 and musl archives are planned for **2.0**. There is no verified build
or setup-helper route for Intel Mac, Linux ARM64, Windows/Git Bash, or musl here.

- **A — Use a supported machine/distribution (recommended).** Use Apple Silicon
  macOS or glibc Linux x64 for the verified release routes above.
- **B — Try manual source compilation as an advanced, unverified experiment.**
  Check native prerequisites below; success is not promised. `setup.sh` supports
  only macOS arm64 and supported glibc Linux x64 with apt-get/dnf.
- **C — Cancel.** Wait for a verified platform release.

## From source

Requires Git, Rust **1.99.1** (the repository pins it in `rust-toolchain.toml`), a C compiler/linker and the native build tools. On macOS install Xcode Command Line Tools with `xcode-select --install` if absent. Rustup must already be installed; `rustup toolchain install 1.99.1 --profile minimal` installs the pinned compiler.

```bash
git clone https://github.com/shoemoney/squad.git
cd squad
cargo install --locked --path crates/squad-cli --root "$HOME/.local"
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

This builds the default branch from source. To build an immutable release instead, add `--branch TAG` to the clone command, using an exact published tag from [Releases](https://github.com/shoemoney/squad/releases). The branch can include work newer than the latest stable release.

## 🔑 Next

Run `squad --version`, then `squad setup` to complete key/roster setup, then `squad`. The stable install does not automatically open setup from bare `squad` with a missing key; the beta can. An OpenRouter key is required even for free models. [You should see these steps](getting-started.md).

Before upgrading, close Squad and copy its data directory. Databases migrate forward; an older version cannot open a newer schema. Keep the backup if you might roll back. [Data paths](getting-started.md#-sessions-and-saved-files).

### Stock-machine recovery and checks

| Symptom | Next step |
|:--|:--|
| Download fails or returns HTTP404 | Check the selected tag in Releases, then connectivity/proxy settings. The existing binary is retained. |
| Destination is unwritable or `squad` is a directory | Choose `--dir "$HOME/bin"`, or move the obstructing directory aside; add the printed PATH line. No sudo is needed. |
| Shell profile cannot be updated | The binary remains installed. Apply the printed PATH line manually. |
| A demo tool reports missing Cargo, tmux or Python | These are demo/source prerequisites, separate from binary installation. Follow the offline-fixture or walkthrough guide; omit `--tmux` for an ordinary terminal. |

`python3 scripts/test-stock-machine.py` tests native user-entry paths with a fresh
HOME and stock system PATH. `--seed-missing-tool` must fail. The closed-PATH
installer contracts run through `scripts/test-setup.sh` without modifying the host.

## macOS downloads and Gatekeeper

The 1.0.0 candidate is ad-hoc signed, with no Developer ID or notarization claim.
No signing identity was used for the rehearsal.

1. **Recommended: terminal installer.** Use the installer command above. The
   measured clean-Mac install printed `Checksum verified.` and the installed
   build identity, then ran without a Gatekeeper dialog. It downloads through curl;
   this is a different route from opening a browser-quarantined archive.
2. **Homebrew.** Use `brew install shoemoney/tap/squad` after the stable formula is
   published. The local candidate tap installed and ran successfully without an
   observed Gatekeeper prompt; that does not attest the future public formula.
3. **Browser archive.** Download and verify its SHA-256 before extraction. In the
   controlled rehearsal, a Safari-style quarantine attribute on the archive was
   propagated by Archive Utility to the executable. Both direct execution in a
   clean HOME and Finder-style `open` failed to complete within their timeouts.
   The remote session could not capture a display (`could not create image from
   display`), so the precise on-screen message and buttons on this Mac remain
   **unverified**. Do not interpret this as a successful browser install.

For a blocked browser download, the choices are:

- **Recommended: use the terminal installer or Homebrew route above.** This avoids
  relying on an unverified browser-dialog walkthrough.
- **Allow this verified download explicitly.** Apple's documented warning is
  “Apple cannot check” the app “for malicious software”; its documented choices
  include **Done** and **Move to Trash**. Choose **Done** to keep the file, then
  open **System Settings → Privacy & Security → Open Anyway** for that app and
  confirm the subsequent prompt. These labels are from [Apple's instructions](https://support.apple.com/en-us/102445),
  not a captured dialog from this rehearsal. If your Mac shows different wording,
  follow [Apple's current per-app override instructions](https://support.apple.com/en-ie/guide/mac-help/mh40617/27/mac/27).

The [quarantine receipt](reports/v1.0.0-release-rehearsal-macos/evidence/quarantine-rehearsal.json)
records the exact attribute, inherited executable attribute, signature and launch
result. Gatekeeper checks are not disabled globally by any of these instructions.

## Safe replacement and removal

The installer prints the installed and requested versions. It refuses a downgrade
(including stable-to-prerelease downgrades) by default. Choose:

- **A — Keep the newer copy (recommended).** Leave the destination unchanged.
- **B — Replace anyway.** Back up the complete data directory, then repeat the
  installer command with `--allow-downgrade`. Older versions may not open newer saved data.
- **C — Cancel.** Make no installation changes.

The staged executable must successfully report a valid Squad version from the
chosen destination filesystem before the old file is replaced. An incompatible
loader or a noexec destination fails without removing the old copy.

Homebrew-owned links and Cellar/opt paths are protected even with overrides.
Use `brew upgrade squad` or `brew uninstall squad`; do not point this installer
at Homebrew's bin directory to replace or remove its link.

If the existing executable's version probe fails, uninstall leaves it alone:

- **A — Inspect the exact file first (recommended).** Confirm that you installed it as Squad.
- **B — Remove that confirmed regular file only:**
  `bash install.sh --uninstall --dir /exact/install/directory --force-uninstall`.
  This skips the broken executable's probe and leaves config and sessions alone.
  An explicit directory is required; directories and symlinks are refused.
- **C — Cancel.** Keep the existing file.

## Recovery choices

Installer refusals print a short labelled list with one recommended option:
missing prerequisites name their packages; download failures offer a connection
retry or an explicit published tag; checksum failures offer a fresh trusted
download without a bypass; destination failures offer another `--dir` or repair.
PATH advice offers a manual export, explicit profile-edit opt-in, or the full
executable path. Package-owned copies are managed through `brew`, not by deleting
links. A POSIX-shell invocation prints a shell-quoted Bash retry with the original
arguments before doing any work.


### Linux C library detection

The installer and setup helper prefer `/usr/bin/ldd`, then `/bin/ldd`; they use
PATH only when neither fixed location exists. A trusted `/usr/bin/timeout` or
`/bin/timeout` bounds the probe to two seconds, with forced termination one
second later. Only the first bounded output line determines the result; later
output is discarded. A failed, timed-out, missing or unrecognised probe stops
before downloads or package installation. macOS never runs this Linux probe.
A GNU/glibc host remains supported when unrelated musl loader files are installed.
A normal musl banner retains the no-verified-build refusal; musl is planned for
2.0. Compatibility-layer environments have not been verified independently.

If the running C library cannot be determined:

- **A — Restore the system `ldd` and coreutils `timeout`, then retry (recommended).**
- **B — Use a supported glibc machine.**
- **C — Cancel; keep the existing installation unchanged.**

The release installer still requires glibc 2.35 or newer and refuses an unreadable
glibc version. Test harnesses alone set `SQUAD_TEST_SYSTEM_ROOT` to virtualize the
fixed locations; it is not needed for installation.
