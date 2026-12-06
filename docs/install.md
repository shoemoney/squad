# 📦 Install Squad

[Back to Squad](../README.md) · [First run](getting-started.md) · [Verification transcripts](install-proof/README.md)

## 🎯 Pick a version

| Route | Version |
|:--|:--|
| Installer without a tag | Latest published stable release (**1.0.0** once it is published) |
| `brew install shoemoney/tap/squad` | Published tap formula: the latest stable release (**1.0.0** once the tap update is merged) |
| Installer with `--version` | That exact published tag, if its assets exist |
| Source instructions below | The checked-out source tree (**1.0.0** on the release branch) |

The installer and Homebrew both install the latest stable release; Homebrew has no prerelease formula. A source tree's version is not evidence that a release exists, so check [Releases](https://github.com/shoemoney/squad/releases) before selecting any tag. If you installed an older release, features described here can differ. Check `squad --version` and `squad --help`.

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

The installer also checks standard utilities `uname`, `mkdir`, `mktemp`, `rm`, `cp`, `mv` and `chmod` (Linux: `coreutils`), plus `sha256sum` or macOS `shasum`. Linux requires `ldd` from glibc; macOS uses system `sysctl` for Rosetta detection. Optional `xattr` removes quarantine. No awk or external text parser is needed. Missing commands are diagnosed before downloads with package-manager instructions.

## 🚀 Installer — macOS arm64 and Linux x64

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

The installer requires HTTPS for downloads, including mirrors set with `SQUAD_BASE_URL`. Set `SQUAD_INSTALL_ALLOW_INSECURE=1` in the installer's environment to explicitly allow non-HTTPS URLs. TLS certificate verification stays enabled for HTTPS. The SHA-256 checksum comes from the same release and detects corruption. A compromised download host could replace both the archive and its checksum.

The installer checks the archive's SHA-256 checksum, installs into `~/.local/bin` without sudo and prints a PATH instruction if needed. Add that printed instruction to your shell profile for future terminals.

<details>
<summary>Inspect, pin a release or uninstall</summary>

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o install.sh
less install.sh
bash install.sh --version v1.0.0
```

Any other published release, including an older one, can be installed explicitly in a separate directory, leaving your current binary in place:

```bash
bash install.sh --version v0.9.0-beta.1 --dir "$HOME/.local/bin/squad-old"
"$HOME/.local/bin/squad-old/squad" --version
```

Use `--dry-run` to print the resolved download URL and checksum path without downloading or installing:

```bash
bash install.sh --dry-run --version v1.0.0
```

For another published tag, set `SQUAD_VERSION` to its exact value, then run:

```bash
: "${SQUAD_VERSION:?Set SQUAD_VERSION to a published release tag first}"
bash install.sh --version "$SQUAD_VERSION"
```

```bash
bash install.sh --uninstall
# For a separate location, retain its directory:
bash install.sh --uninstall --dir "$HOME/.local/bin/squad-old"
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

Requires curl, tar, a checksum utility, and xz only when tar lacks built-in xz support. Run in an empty download directory. Stable source-version bumps update these pinned examples to the prepared tag; confirm that tag exists on [Releases](https://github.com/shoemoney/squad/releases) before downloading.

**macOS arm64:**

```bash
curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-aarch64-apple-darwin.tar.xz
curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-aarch64-apple-darwin.tar.xz.sha256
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
curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz
curl -fSLO https://github.com/shoemoney/squad/releases/download/v1.0.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256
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

This builds the default branch from source. To build an immutable release instead, add `--branch TAG` to the clone command, using an exact published tag from [Releases](https://github.com/shoemoney/squad/releases). The default branch can include work newer than the latest stable release.

## 🔑 Next

Run `squad --version`, then `squad setup` to complete key/roster setup, then `squad`. Bare `squad` with a missing key opens setup automatically; `squad setup` opens it directly. An OpenRouter key is required even for free models. [You should see these steps](getting-started.md).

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
