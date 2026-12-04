# 📦 Install Squad

[Back to Squad](../README.md) · [First run](getting-started.md) · [Verification transcripts](install-proof/README.md)

## 🎯 Pick a version

| Route | Version |
|:--|:--|
| Installer without a tag | Latest published stable release, **v0.8.0** when checked 2026-12-02 |
| `brew install shoemoney/tap/squad` | Published tap formula, **v0.8.0** when checked; updates follow merged tap changes |
| Installer with `--version` | That exact published tag, including prereleases if their assets exist |
| Source instructions below | This **0.9.0-beta.1** development branch |

Homebrew has no beta formula. A branch version is not evidence that a release exists. Check [Releases](https://github.com/shoemoney/squad/releases) before selecting any tag. These docs describe the branch; installed stable features can differ. Check `squad --version` and `squad --help`.

## 🧰 Prerequisites

| Platform | Release support | Required tools |
|:--|:--|:--|
| macOS Apple silicon | Native arm64 archive | Bash, curl, CA certificates and system tar (built-in xz support); install Homebrew separately for the brew route |
| Linux x64 | GNU archive, glibc **2.35+**; static musl planned for 2.0 | Bash, curl or wget, CA certificates, tar, xz when tar lacks built-in support |
| Linux ARM64 (64-bit Raspberry Pi / ARM servers) | After 1.0.0: GNU archive, glibc **2.28+**, or static musl | Same Linux installer tools |
| Alpine/musl and older glibc, x64 or ARM64 | After 1.0.0: matching static musl archive | Same Linux installer tools; Bash is required even on Alpine |
| Intel Mac, Windows, 32-bit ARM | No prebuilt release | Build from source where supported |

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

The installer also checks standard utilities `uname`, `mkdir`, `mktemp`, `rm`, `cp`, `mv` and `chmod` (Linux: `coreutils`), plus `sha256sum` or macOS `shasum`. Linux detects libc through `ldd --version` and `getconf GNU_LIBC_VERSION`; a positively identified glibc or musl is required for automatic selection. macOS uses system `sysctl` for Rosetta detection. Optional `xattr` removes quarantine. No awk or external text parser is needed. Missing commands are diagnosed before downloads with package-manager instructions.

## 🚀 Installer — macOS arm64 and Linux

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

The installer checks the archive's SHA-256 checksum, verifies that the staged binary runs before replacing an existing copy, installs into `~/.local/bin` without sudo and prints a PATH instruction if needed. Add that printed instruction to your shell profile for future terminals.

<details>
<summary>Inspect, pin a release or uninstall</summary>

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o install.sh
less install.sh
bash install.sh --version v0.8.0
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

## Linux ARM64 and static musl planned for 2.0

These archives first ship in the planned **2.0** release. Select a published tag that contains them; using an older tag can return HTTP 404. The default installer still selects the latest published stable release, so branch configuration alone does not make the new binaries available.

| `uname -m` | Identified libc | Selected archive target |
|:--|:--|:--|
| `x86_64` or `amd64` | glibc 2.35+ | `x86_64-unknown-linux-gnu` |
| `aarch64` or `arm64` | glibc 2.28+ | `aarch64-unknown-linux-gnu` |
| Either architecture | Older glibc or musl (Alpine) | Matching `*-unknown-linux-musl` |
| Either architecture | `--musl` supplied | Matching `*-unknown-linux-musl`, without libc detection |
| Either architecture | Unknown libc, without `--musl` | Stop before download with recovery options |

A 64-bit kernel and userland are required for ARM64; this does not add 32-bit Raspberry Pi support. Static musl binaries need no glibc or musl shared loader. HTTPS still needs trusted CA certificates, and terminal rendering depends on the terminal's UTF-8 and colour support.

Inspect selection before installing, then choose automatic detection or explicitly select static musl:

```bash
: "${SQUAD_VERSION:?Set SQUAD_VERSION to a published 2.0-or-later tag first}"
bash install.sh --version "$SQUAD_VERSION" --dry-run
bash install.sh --version "$SQUAD_VERSION"
# Alternative: use the static archive even on modern glibc.
bash install.sh --version "$SQUAD_VERSION" --musl
```

For a manual download, substitute the selected target above into `squad-cli-TARGET.tar.xz` and its `.sha256` sidecar, verify the checksum, then extract `squad-cli-TARGET/squad`. `SQUAD_BASE_URL` can point the installer at a mirror directory containing those files (including a local `file://` directory); `--dir` keeps a test installation separate. The [current runtime report](reports/linux-arm64-musl.md) records the exact source, machines, measurements and unproven cases. [Earlier lane evidence](reports/v1.0.x-linux-arm64.md) applies to its recorded checkpoint, not every later build.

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

Requires curl, tar, a checksum utility, and xz only when tar lacks built-in xz support. Run in an empty download directory. Stable source-version bumps update these pinned examples to the prepared tag; confirm that tag exists on [Releases](https://github.com/shoemoney/squad/releases) before downloading.

**macOS arm64:**

```bash
curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-aarch64-apple-darwin.tar.xz
curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-aarch64-apple-darwin.tar.xz.sha256
shasum -a 256 -c squad-cli-aarch64-apple-darwin.tar.xz.sha256
tar -xJf squad-cli-aarch64-apple-darwin.tar.xz
mkdir -p "$HOME/.local/bin"
install -m 0755 squad-cli-aarch64-apple-darwin/squad "$HOME/.local/bin/squad"
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

**Linux x64:**

```bash
curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz
curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256
sha256sum -c squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256
tar -xJf squad-cli-x86_64-unknown-linux-gnu.tar.xz
mkdir -p "$HOME/.local/bin"
install -m 0755 squad-cli-x86_64-unknown-linux-gnu/squad "$HOME/.local/bin/squad"
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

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
| Download fails or returns HTTP404 | Check the selected tag in Releases, then connectivity/proxy settings. ARM64/musl need a 2.0-or-later tag with matching assets. The existing binary is retained. |
| Destination is unwritable or `squad` is a directory | Choose `--dir "$HOME/bin"`, or move the obstructing directory aside; add the printed PATH line. No sudo is needed. |
| Shell profile cannot be updated | The binary remains installed. Apply the printed PATH line manually. |
| A demo tool reports missing Cargo, tmux or Python | These are demo/source prerequisites, separate from binary installation. Follow the offline-fixture or walkthrough guide; omit `--tmux` for an ordinary terminal. |

`python3 scripts/test-stock-machine.py` tests native user-entry paths with a fresh
HOME and stock system PATH. `--seed-missing-tool` must fail. The closed-PATH
installer contracts run through `scripts/test-setup.sh` without modifying the host.
