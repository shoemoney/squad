# 📦 Install Squad

[Back to Squad](../README.md) · [First saved result](getting-started.md) · [Install checks](install-proof/README.md)

> 💾 **Planned saved-data upgrade for unreleased 1.0:** versions 26 or 27 become 28 after a private recovery copy is saved beside the session database. <!-- pending: schema-28 --> Follow the [numbered upgrade and recovery-copy rollback walkthrough](release/notes-v1.0.0.md#-upgrade-from-v090-beta1) and [data compatibility guidance](data-compatibility.md) before opening existing sessions.

## 🧰 Before you start

| Platform | Download | Prerequisites |
|:--|:--|:--|
| 🍎 macOS Apple silicon | arm64 | Bash, system curl, CA certificates, system tar and shasum |
| 🐧 Linux x64 | GNU/glibc **2.35+** | Bash, curl or wget, CA certificates, tar, xz, coreutils and ldd |
| 🛠️ Intel Mac, Windows | No prebuilt installer target | See [source/development guidance](../README.md) |
| 🐧 Linux ARM64, Alpine/musl | Planned for 2.0, not promised; no prebuilt installer target in 1.0 | See [future work](../ROADMAP.md) |

The installer needs standard file utilities and either `sha256sum` or `shasum`. macOS system tar handles xz without a separate xz command. Rosetta detection uses system `sysctl`. An OpenRouter key is needed for the app, including free models, but **not for installation**.

On a minimal Linux installation, install prerequisites as an administrator. Omit `sudo` inside a root container:

```bash
# Debian / Ubuntu
sudo apt-get update
sudo apt-get install -y ca-certificates curl tar xz-utils
```

> 👀 **You should see:** packages installed, or reported as already installed. Stop and fix package-manager errors before continuing.

```bash
# Fedora
sudo dnf install -y ca-certificates curl tar xz
```

> 👀 **You should see:** a successful package transaction. No Rust compiler is needed for the binary route.

> 📅 Archive and tap routes below are release-day instructions, conditional on the corresponding assets and formula being published. They do not certify current external availability. Package-manager results depend on your distribution repositories.

## 🚀 Choose your route

```mermaid
flowchart TD
    A[Supported platform and prerequisites] --> B{Install route}
    B -->|Recommended| C[Installer: latest stable]
    B --> D[Homebrew: stable formula]
    B --> E[Manual archive: verify checksum]
    C --> F[Check version and help]
    D --> F
    E --> F
    F --> G[Setup: choose key and models]
    G --> H[First saved result]
```

The unpinned installer follows GitHub's latest **stable** release. Homebrew follows the formula currently merged in the external tap; this repository contains a template, not proof of the tap’s current version. A prerelease needs an explicit tag from [Releases](https://github.com/shoemoney/squad/releases); it is not selected automatically. These pages describe the code on the 1.0 development branch. Until 1.0 is published, the installed release can show older screens. Check its version and help first.

## ⚡ Recommended installer

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

> 👀 **You should see:** `Checksum verified.`, an installed path ending in `.local/bin/squad`, a `squad` version and command help. If the directory is absent from PATH, the installer prints the line to add to your shell profile.

The installer verifies SHA-256 and replaces the binary through a staged file. It does not use sudo. Persist its printed PATH instruction for future terminals. Rerunning installs the selected release over the existing binary.

<details>
<summary>🔧 wget, explicit releases, alternate directory, dry run and removal</summary>

With wget already installed (`apt-get install wget` or `dnf install wget` as administrator), use it instead of curl:

```bash
wget -qO- https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

> 👀 **You should see:** the same checksum and installation messages.

Download a reusable copy of the installer:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o install.sh
bash install.sh --help
```

> 👀 **You should see:** installer flags, including `--version`, `--dir`, `--dry-run` and `--uninstall`.

Set `SQUAD_VERSION` to an existing published tag from Releases before using this block:

```bash
: "${SQUAD_VERSION:?Set SQUAD_VERSION to a published release tag}"
bash install.sh --version "$SQUAD_VERSION" --dir "$HOME/bin"
"$HOME/bin/squad" --version
```

> 👀 **You should see:** the selected release installed in `~/bin`, plus a PATH instruction when needed. The Linux verification used the published beta tag, not an unpublished 1.0 tag.

```bash
bash install.sh --version "$SQUAD_VERSION" --dir "$HOME/bin" --dry-run
```

> 👀 **You should see:** `[dry run]` platform, release, asset and destination lines. No release archive is downloaded or installed. Resolving an unpinned latest release can still use the network.

```bash
bash install.sh --uninstall --dir "$HOME/bin"
```

> 👀 **You should see:** `Removed` or `No squad found`. Use the original installation directory. Configuration, key and sessions are retained.

</details>

## 🍺 Homebrew

Verify that the published tap formula targets the release you want, then use Homebrew on a supported platform:

```bash
brew install shoemoney/tap/squad
squad --version
squad --help
```

> 👀 **You should see:** installation of the stable formula, then version and help. Native Homebrew execution was **not tested in this Linux documentation pass**.

For updates and the stable-only publishing process, see [Homebrew](homebrew.md).

<details>
<summary>📥 Manual Linux x64 archive</summary>

Run in an empty download directory with the Linux prerequisites above:

```bash
(
set -e
archive=squad-cli-x86_64-unknown-linux-gnu.tar.xz
curl -fSLO "https://github.com/shoemoney/squad/releases/latest/download/$archive"
curl -fSLO "https://github.com/shoemoney/squad/releases/latest/download/$archive.sha256"
sha256sum -c "$archive.sha256"
tar -xJf "$archive"
mkdir -p "$HOME/.local/bin"
install -m 0755 squad-cli-x86_64-unknown-linux-gnu/squad "$HOME/.local/bin/squad"
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
)
```

> 👀 **You should see:** the archive checksum marked `OK`, then version and help. Stop on any checksum error before extracting or installing. A checksum sidecar may also produce a comment-format warning; the checksum match is still required.

For macOS use the recommended installer, which chooses the arm64 archive and parses the published sidecar. This avoids copying Linux checksum commands onto a stock Mac.

</details>

<a id="from-source"></a>

## 🦀 Build from source

Install Git, Rust 1.99.1 and a C compiler and linker. On macOS, install Xcode
Command Line Tools. The repository pins its Rust toolchain.

```bash
git clone https://github.com/shoemoney/squad.git
cd squad
rustup toolchain install 1.99.1 --profile minimal
rustup run 1.99.1 cargo build --release --locked -p squad-cli
./target/release/squad --version
./target/release/squad --help
```

The binary is `target/release/squad` in this checkout. Run it with `setup`, then
without arguments to open the room. The toolchain version above comes from
`rust-toolchain.toml`. The build uses the checked-out source. To build a published version, select its
release tag before building. Keep using the executable in `target/release`, or
copy it into a directory on your `PATH`.

## 🔑 Open setup

```bash
squad setup
```

> 👀 **You should see:** the interactive OpenRouter key screen, or destination-repair choices first if settings cannot be saved. Use a terminal at least **80×24**. Follow [First saved result](getting-started.md).

Before upgrading, close Squad and back up its full [data directory](getting-started.md#-sessions-and-saved-files). Keep that backup for rollback: database migrations go forward.

**Next:** 🚀 follow setup · 🔧 [fix an install error](troubleshooting.md) · ⏹️ stop here with only the binary installed.
