<div align="center">

<a id="top"></a>

<img src="docs/media/banner.svg" alt="Squad: many minds, one room. An animated terminal banner with the word SQUAD in glowing pixels, six model seats and a typing debate command." width="300">

</div>

**Squad is a terminal app where several AI models debate, run elimination tournaments and attack each other's plans, then turn the winner into a PRD.** 🎙️

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

## ⚡ TL;DR

😖 **Pain.** One model, one confident answer, no way to tell if it is the best.

✨ **Potential.** Up to twelve models argue in one room, and a judge names the answer that survives.

✅ **Proof.** These **Squad v0.8.0 offline-fixture recordings with synthetic answers** show a blind peer tournament and the attack-to-PRD chain. Separately, a historical live ten-round debate cost **$2.81** (two runs, [source](docs/costs.md)).

⬇️ [Other ways to install, and key setup](#-quick-start)

![Real bylines connect Claude’s durable queue and Gemini’s memory queue to blind peer scores, an elimination, and the champion’s next actions. Each entry shows two telling bullets; final action rows share one text scale. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/hero.gif)

Real bylines connect Claude’s durable queue and Gemini’s memory queue to blind peer scores, an elimination, and the champion’s next actions. Each entry shows two telling bullets; final action rows share one text scale. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

![Attack identifies a stale worker committing twice; the patch fences writes and closes the attributed risk; the saved PRD shows its title, Overview and Definition of done. The established story and timing remain, in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/chain.gif)

Attack identifies a stale worker committing twice; the patch fences writes and closes the attributed risk; the saved PRD shows its title, Overview and Definition of done. The established story and timing remain, in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

[Recording provenance and round-seven checks](docs/reports/recordings-evidence/round-7/index.md) · [Onboarding checklist](docs/onboarding-checklist.md) · [Terminal support](docs/terminal-support.md)

> 🧪 **Prerelease (v0.9.0-beta.1).** 🖥️ **macOS arm64 and Linux x64 builds only.** 💸 **Spends real money on your own OpenRouter key**, behind a daily cap (default `$150`) and a cost preview before anything runs.

<details>
<summary><b>📜 The full beta, platform and spending notice</b></summary>

> 🧪 **EARLY BETA.** Squad works end to end, and it changes fast: several releases landed in the last few days. Expect rough edges and breaking changes before 1.0 (v0.3.0 already changed what a bare `squad` does).
> 🖥️ **Builds exist for macOS arm64 and Linux x64 only.** Which terminals are verified, and which are guesses, is in the [terminal support matrix](docs/terminal-support.md). Native macOS and Windows terminals and screen readers have not been verified.
> 💸 **It spends real money on your own OpenRouter key,** guarded by a daily cap (default `$150`) and a cost preview before anything runs.
> 🐛 **Found a bug?** [Open an issue](https://github.com/shoemoney/Squad/issues). More in [Known limitations](#-known-limitations-beta).

</details>

<div align="center">

[![Release](https://img.shields.io/github/v/release/shoemoney/squad?style=flat-square&label=release&color=8b9cf0&labelColor=1e1e2e)](https://github.com/shoemoney/squad/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-e0916f?style=flat-square&labelColor=1e1e2e)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-Ratatui%20TUI-e57f84?style=flat-square&logo=rust&logoColor=white&labelColor=1e1e2e)](rust-toolchain.toml)
![Modes](https://img.shields.io/badge/contest%20modes-19%20available-4fae82?style=flat-square&labelColor=1e1e2e)
![Models](https://img.shields.io/badge/models-1%20to%2012-8b9cf0?style=flat-square&labelColor=1e1e2e)
![Status](https://img.shields.io/badge/status-prerelease%200.9.0--beta.1-e0916f?style=flat-square&labelColor=1e1e2e)

![SQLite](https://img.shields.io/badge/store-SQLite%20event%20log-4fae82?style=flat-square&logo=sqlite&logoColor=white&labelColor=1e1e2e)
![MCP](https://img.shields.io/badge/MCP-stdio%20%2B%20Streamable%20HTTP-8b9cf0?style=flat-square&labelColor=1e1e2e)
![Themes](https://img.shields.io/badge/themes-19%20built%20in-e57f84?style=flat-square&labelColor=1e1e2e)
![Platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%C2%B7%20Linux%20x64-5b8def?style=flat-square&labelColor=1e1e2e)
![Daily cap](https://img.shields.io/badge/daily%20cap-%24150%20default-f9e2af?style=flat-square&labelColor=1e1e2e)

</div>

## 🗺️ Where to go

| Topic | Links |
|:--|:--|
| **🚀 Get going** | [Quick start](#-quick-start) · [Architecture](#-architecture) · [Finish setup](#-finish-setup-key-doctor-first-message) · [At a glance](#-squad-at-a-glance) · [What's new](#-whats-new-in-v090-beta1) · [Guided mode](#-guided-mode) · [Start free](#-start-free) · [Now what?](#-now-what-v080) |
| **🥋 Play** | [The arena](#-the-arena-nineteen-contest-modes) · [New modes](#-new-modes-in-v020) · [The room](#-the-room) · [Commands and keys](#-commands-and-keys) · [Costs](#-costs-and-the-safety-net) |
| **🔌 Plug in** | [Coding agents](#-use-squad-from-your-coding-agent) · [MCP server](#-mcp-server) · [CLI](#-cli-one-shot-use) · [Configuration](#-configuration) |
| **🛟 Look up** | [Reference manual](#-reference-manual) · [Troubleshooting](#-troubleshooting) · [Known limits](#-known-limitations-beta) · [Roadmap](#-roadmap) · [Public repo](#-public-repository) · [Dev checks](#-development-checks) · [Contributing](#-contributing) · [Notices](#-notices) · [Licence](#-licence) |

## 🚀 Quick start

![Choose Build a plan and tournament; a question/participants excerpt leads to real scores, an elimination, then the named champion and plan. Setup panels are an explicit comparison of separate real steps. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/guided-start.gif)

Choose Build a plan and tournament; a question/participants excerpt leads to real scores, an elimination, then the named champion and plan. Setup panels are an explicit comparison of separate real steps. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

Squad runs on your machine. You bring an [OpenRouter key](https://openrouter.ai/keys), and Squad talks to the models for you.

| 🧰 You need | Details |
|:--|:--|
| 🖥️ **A terminal** | At least 80 columns by 24 rows. |
| 🔑 **An OpenRouter key** | Credit is needed only for paid models. |
| 💻 **A machine** | macOS on Apple silicon, or Linux x64. |

### 1️⃣ Install

The one-line installer is the supported way to install. If you cannot use it, the options after it do the same job.

#### 🛫 Install in one line

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

The one-line installer installs the latest **published stable release**, which may be older than this development README. Run `squad --version` and `squad --help` to see your installed version and its supported features. For that version’s documentation, select its tag in GitHub.

No `curl`? Use `wget`:

```bash
wget -qO- https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

It downloads the latest release for your platform, verifies its SHA-256 checksum, and puts `squad` in `~/.local/bin`. The installer uses no `sudo`. It needs `bash`, `curl` (or `wget`), trusted CA certificates, `tar`, `xz` (Linux only: the macOS system `tar` unpacks `.tar.xz` by itself, so the binary installer needs no Homebrew or Xcode Command Line Tools on a stock Mac), and `sha256sum` (or macOS's `shasum`), plus the standard system utilities `uname`, `mkdir`, `mktemp`, `rm`, `cp`, `mv` and `chmod` (Linux package: `coreutils`). Linux also needs `ldd` from its glibc package; macOS Rosetta detection uses the system `sysctl`. Optional macOS `xattr` removes quarantine when available. No `awk` or other external text parser is needed. Missing commands are diagnosed before any download, with package-manager instructions. Supported: **macOS on Apple silicon** and **Linux x64** (glibc 2.35 or newer; not Alpine). If the install directory is not on your `PATH`, it prints the exact line to add to a profile under the effective `HOME`. The removal command repeats your installation directory; retain its `--dir` when uninstalling a custom location.

On minimal Linux installations, install the download/unpack prerequisites first
(as root, or prefix the package-manager commands with `sudo`):

```bash
# Debian / Ubuntu
apt-get update && apt-get install -y ca-certificates curl tar xz-utils
# Fedora
dnf install -y ca-certificates curl tar xz
```

Then three steps:

1. 🔑 **Set your key.** Run `squad` and paste it into the guided setup, or create an [OpenRouter key](https://openrouter.ai/keys) yourself and save it as `OPENROUTER_API_KEY` ([copy-paste blocks for Linux and macOS](#key-update)). Free models need no credit; paid models need some on the key.
2. 🩺 **Check the setup:** `squad doctor`
3. 🚪 **Open the room:** `squad`

<details>
<summary><b>Inspect before you run, pin a version, uninstall</b></summary>

Read the script first, then run your copy:

```bash
curl -fsSLO https://raw.githubusercontent.com/shoemoney/squad/main/install.sh
less install.sh
bash install.sh
```

Pin a release, or choose the directory:

```bash
bash install.sh --version v0.8.0
bash install.sh --dir ~/bin
```

Piped, pass options after `bash -s --`:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh \
  | bash -s -- --version v0.8.0
```

`--dry-run` prints what it would do and changes nothing (without a pinned version it contacts GitHub to resolve the latest tag). `bash install.sh --uninstall` removes the binary and leaves your key, config and sessions alone. `bash install.sh --help` lists every option.

</details>

> 🚧 **Honest status:** Squad is a **prerelease** (**v0.9.0-beta.1**). There are **nineteen** contest modes. The original modes run end to end against OpenRouter; Negative Nancy is verified with the offline fixture. You need your own [OpenRouter key](https://openrouter.ai/keys); it needs credit only for paid models, and free models work without it. Every cost is measured and sourced in [docs/costs.md](docs/costs.md).

<details>
<summary><b>📦 Other ways to install</b></summary>

**Homebrew** (macOS arm64 and Linux x64). Stable releases propose tap updates automatically; they become available after the tap PR is merged:

```bash
brew install shoemoney/tap/squad
# If already installed:
brew update && brew upgrade squad
squad --version
```

The stable formula stays on the last stable release during a beta. To opt into
`v0.9.0-beta.1` explicitly after it is published (outside Homebrew):

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh \
  | bash -s -- --version v0.9.0-beta.1 --dir "$HOME/.local/bin/squad-beta"
"$HOME/.local/bin/squad-beta/squad" --version
```

This leaves the Homebrew binary in place. Remove the beta with
`rm "$HOME/.local/bin/squad-beta/squad"` to return to your stable command.

See [Homebrew release automation](docs/homebrew.md) for tap updates and maintainer setup.

**Manual download.** Get the archive for your platform and its `.sha256` file from [GitHub Releases](https://github.com/shoemoney/squad/releases): `squad-cli-x86_64-unknown-linux-gnu.tar.xz` (Linux x64) or `squad-cli-aarch64-apple-darwin.tar.xz` (macOS arm64). For v0.8.0 on Linux x64, download both files, check the checksum, create the destination, and add it to your `PATH`:

```bash
curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz
curl -fSLO https://github.com/shoemoney/squad/releases/download/v0.8.0/squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256
sha256sum -c squad-cli-x86_64-unknown-linux-gnu.tar.xz.sha256
tar -xJf squad-cli-x86_64-unknown-linux-gnu.tar.xz
mkdir -p ~/.local/bin
install -m 0755 squad-cli-x86_64-unknown-linux-gnu/squad ~/.local/bin/squad
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad --help
```

On macOS, replace `x86_64-unknown-linux-gnu` with `aarch64-apple-darwin` in each
URL and path, and use `shasum -a 256 -c` instead of `sha256sum -c`.

The repository and v0.8.0 assets were public when verified on 2026-12-02: the
installer, archives and Homebrew worked anonymously; none needed a token.
See the [clean-container install evidence](docs/reports/v0.9.0-catalog-install/README.md)
for exact commands, outputs and first-run key screens.

| Observed symptom in a clean environment | Next step |
|:--|:--|
| `curl` is absent, or Linux needs `xz` | Install the prerequisites above, then rerun. macOS uses its system `curl` and `tar`; it does not need a separate `xz`. |
| `install: cannot create regular file '…/.local/bin/squad': No such file or directory` | Run `mkdir -p ~/.local/bin`, then repeat `install`. |
| Installer says `~/.local/bin` is not on PATH | Run `export PATH="$HOME/.local/bin:$PATH"` now; add the printed line to your shell profile for future terminals. |

**From source** (a checkout of this repository; needs no release):

```bash
./setup.sh
```

`./setup.sh --help` lists its options. By default it installs only the runtime toolchain (add `--dev-tools` for cargo-nextest and cargo-insta), builds the locked release binary at `target/release/squad` inside the checkout, creates a private `.env` if none exists (or the config-directory file with `--config-dir`, which works from any directory), and runs `squad doctor`. If the only thing missing is your key, it finishes with `Install complete: set your key, then run squad doctor.` instead of failing. It does not put the binary on your `PATH`. A `.env` in the directory you run `squad` from is read first, so run it from the checkout or use the config-directory file from step 2. Prefer plain Cargo? With the pinned Rust toolchain and C build prerequisites installed, run
`cargo install --locked --path crates/squad-cli --root /your/install/prefix`
from the checkout, then add `/your/install/prefix/bin` to `PATH`.
This builds the checked-out version; use a v0.8.0 checkout to build v0.8.0.
Source instructions were checked by reading the scripts and manifests; no source build
was run for the install evidence.

</details>

## 🧱 Architecture

> 🏗️ **Six boundaries, one binary.** Open the folds for the crate inventory, the press-Enter flow and the life of a contest.

```mermaid
flowchart TB
    you["🧑 You<br/>or a coding agent"] --> ui["🖥️ Screens and tools<br/>TUI, CLI, MCP"]
    ui --> core["🧠 Core<br/>bus, router, engine"]
    core --> store["🗄️ Store<br/>SQLite event log"]
    core --> agents["🤖 Agents<br/>model workers"]
    agents --> or["🌐 OpenRouter"]
    core -.->|"after the commit"| ui
    classDef edge fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    classDef brain fill:#7a4fd0,stroke:#4d2f96,color:#fff
    classDef disk fill:#2f8f6b,stroke:#1d6148,color:#fff
    classDef net fill:#c2693c,stroke:#8a4521,color:#fff
    classDef human fill:#9a6700,stroke:#6b4700,color:#fff
    class ui edge
    class core,agents brain
    class store disk
    class or net
    class you human
```

🔍 [Open this diagram full size](https://mermaid.live/view#base64:eyJjb2RlIjogImZsb3djaGFydCBUQlxuICAgIHlvdVtcIlx1ZDgzZVx1ZGRkMSBZb3U8YnIvPm9yIGEgY29kaW5nIGFnZW50XCJdIC0tPiB1aVtcIlx1ZDgzZFx1ZGRhNVx1ZmUwZiBTY3JlZW5zIGFuZCB0b29sczxici8-VFVJLCBDTEksIE1DUFwiXVxuICAgIHVpIC0tPiBjb3JlW1wiXHVkODNlXHVkZGUwIENvcmU8YnIvPmJ1cywgcm91dGVyLCBlbmdpbmVcIl1cbiAgICBjb3JlIC0tPiBzdG9yZVtcIlx1ZDgzZFx1ZGRjNFx1ZmUwZiBTdG9yZTxici8-U1FMaXRlIGV2ZW50IGxvZ1wiXVxuICAgIGNvcmUgLS0-IGFnZW50c1tcIlx1ZDgzZVx1ZGQxNiBBZ2VudHM8YnIvPm1vZGVsIHdvcmtlcnNcIl1cbiAgICBhZ2VudHMgLS0-IG9yW1wiXHVkODNjXHVkZjEwIE9wZW5Sb3V0ZXJcIl1cbiAgICBjb3JlIC0uLT58XCJhZnRlciB0aGUgY29tbWl0XCJ8IHVpXG4gICAgY2xhc3NEZWYgZWRnZSBmaWxsOiM0YzViZDQsc3Ryb2tlOiMyZjNhOWEsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIGJyYWluIGZpbGw6IzdhNGZkMCxzdHJva2U6IzRkMmY5Nixjb2xvcjojZmZmXG4gICAgY2xhc3NEZWYgZGlzayBmaWxsOiMyZjhmNmIsc3Ryb2tlOiMxZDYxNDgsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIG5ldCBmaWxsOiNjMjY5M2Msc3Ryb2tlOiM4YTQ1MjEsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIGh1bWFuIGZpbGw6IzlhNjcwMCxzdHJva2U6IzZiNDcwMCxjb2xvcjojZmZmXG4gICAgY2xhc3MgdWkgZWRnZVxuICAgIGNsYXNzIGNvcmUsYWdlbnRzIGJyYWluXG4gICAgY2xhc3Mgc3RvcmUgZGlza1xuICAgIGNsYXNzIG9yIG5ldFxuICAgIGNsYXNzIHlvdSBodW1hbiIsICJtZXJtYWlkIjogIntcInRoZW1lXCI6IFwiZGFya1wifSIsICJhdXRvU3luYyI6IHRydWUsICJ1cGRhdGVEaWFncmFtIjogdHJ1ZX0)

| 📦 Boundary | What lives there |
|:--|:--|
| 🧑 **You** | A terminal, or a coding agent over MCP (stdio or Streamable HTTP). |
| 🖥️ **Screens and tools** | `squad-tui` (Ratatui) and `squad-cli` (arguments, one-shot commands, MCP server, `doctor`, `models`, export). |
| 🧠 **Core** | `squad-core`: the in-process bus, the router, the contest engine, prompts and the room handle. |
| 🗄️ **Store** | `squad-store`: the SQLite event log, migrations and the transactional commit API. |
| 🤖 **Agents** | `squad-agents`: the OpenRouter client, model registry and context-bound workers. |
| 🌐 **OpenRouter** | The provider every model call goes through. |

`squad-protocol` (📜 wire types, config and the command parser) is shared by every crate.

### 🕸️ Crate inventory and dependency graph

<details>
<summary><b>🕸️ Show the full crate inventory and the dependency graph</b></summary>

Squad is a Cargo workspace of six crates, plus a private test-support crate. Each crate has one job, and the table shows the `[dependencies]` edges from each crate's `Cargo.toml`. Dev-only links are left out; the seventh package, `squad-test-support` (shared test deadlines, a development dependency only), never ships in the binary.

| Crate | What it does | Depends on |
|---|---|---|
| 📜 `squad-protocol` | Wire types: envelopes, work, errors, config and the command parser. | Nothing in the workspace |
| 🗄️ `squad-store` | SQLite store: schema, migrations and the transactional commit API. | `squad-protocol` |
| 🤖 `squad-agents` | Agent executors: OpenRouter client, model registry and context-bound workers. | `squad-protocol` only, so it never sees the store or `rusqlite` |
| 🧠 `squad-core` | Bus, router, contest engine, prompts, export and the room handle. | `squad-protocol`, `squad-store`, `squad-agents` |
| 🖥️ `squad-tui` | Terminal UI built on Ratatui. | `squad-protocol`, `squad-core` |
| 🧰 `squad-cli` | The `squad` binary: argument parsing, one-shot commands, MCP server, `doctor`, `models` and export. | `squad-protocol`, `squad-core`, `squad-store`, `squad-tui` |

In short: **`squad-cli` depends on the TUI, core, store and protocol; the TUI on core and protocol; core on agents, store and protocol; agents and store only on protocol.**

🔍 [Open the dependency graph full size](https://mermaid.live/view#base64:eyJjb2RlIjogImZsb3djaGFydCBURFxuICAgIGNsaVtcIlx1ZDgzZVx1ZGRmMCBzcXVhZC1jbGk8YnIvPmJpbmFyeTogc3F1YWRcIl0gLS0-IHR1aVtcIlx1ZDgzZFx1ZGRhNVx1ZmUwZiBzcXVhZC10dWlcIl1cbiAgICBjbGkgLS0-IGNvcmVbXCJcdWQ4M2VcdWRkZTAgc3F1YWQtY29yZVwiXVxuICAgIGNsaSAtLT4gc3RvcmVbXCJcdWQ4M2RcdWRkYzRcdWZlMGYgc3F1YWQtc3RvcmVcIl1cbiAgICBjbGkgLS0-IHByb3RvW1wiXHVkODNkXHVkY2RjIHNxdWFkLXByb3RvY29sXCJdXG4gICAgdHVpIC0tPiBjb3JlXG4gICAgdHVpIC0tPiBwcm90b1xuICAgIGNvcmUgLS0-IGFnZW50c1tcIlx1ZDgzZVx1ZGQxNiBzcXVhZC1hZ2VudHNcIl1cbiAgICBjb3JlIC0tPiBzdG9yZVxuICAgIGNvcmUgLS0-IHByb3RvXG4gICAgYWdlbnRzIC0tPiBwcm90b1xuICAgIHN0b3JlIC0tPiBwcm90b1xuICAgIGNsYXNzRGVmIHRvcCBmaWxsOiM0YzViZDQsc3Ryb2tlOiMyZjNhOWEsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIG1pZCBmaWxsOiM3YTRmZDAsc3Ryb2tlOiM0ZDJmOTYsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIGxlYWYgZmlsbDojMmY4ZjZiLHN0cm9rZTojMWQ2MTQ4LGNvbG9yOiNmZmZcbiAgICBjbGFzcyBjbGksdHVpIHRvcFxuICAgIGNsYXNzIGNvcmUsYWdlbnRzIG1pZFxuICAgIGNsYXNzIHN0b3JlLHByb3RvIGxlYWYiLCAibWVybWFpZCI6ICJ7XCJ0aGVtZVwiOiBcImRhcmtcIn0iLCAiYXV0b1N5bmMiOiB0cnVlLCAidXBkYXRlRGlhZ3JhbSI6IHRydWV9)

```mermaid
flowchart TD
    cli["🧰 squad-cli<br/>binary: squad"] --> tui["🖥️ squad-tui"]
    cli --> core["🧠 squad-core"]
    cli --> store["🗄️ squad-store"]
    cli --> proto["📜 squad-protocol"]
    tui --> core
    tui --> proto
    core --> agents["🤖 squad-agents"]
    core --> store
    core --> proto
    agents --> proto
    store --> proto
    classDef top fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    classDef mid fill:#7a4fd0,stroke:#4d2f96,color:#fff
    classDef leaf fill:#2f8f6b,stroke:#1d6148,color:#fff
    class cli,tui top
    class core,agents mid
    class store,proto leaf
```

</details>

### 🗺️ Detailed runtime diagram

<details>
<summary><b>🗺️ Show the detailed runtime diagram (wide, zoom on a phone)</b></summary>

🔍 [Open this diagram full size](https://mermaid.live/view#base64:eyJjb2RlIjogImZsb3djaGFydCBUQlxuICAgIHlvdVtcIlx1ZDgzZVx1ZGRkMSBZb3UsIGluIGEgdGVybWluYWxcIl1cbiAgICBjbGllbnRbXCJcdWQ4M2VcdWRkMTYgQ29kaW5nIGFnZW50PGJyLz5DbGF1ZGUgQ29kZSwgQ29kZXgsIENoYXRHUFRcIl1cbiAgICBzdWJncmFwaCBiaW5bXCJcdWQ4M2RcdWRjZTYgdGhlIHNxdWFkIGJpbmFyeVwiXVxuICAgICAgICBjbGlbXCJcdWQ4M2VcdWRkZjAgc3F1YWQtY2xpPGJyLz5hcmd1bWVudHMsIG9uZS1zaG90IGNvbW1hbmRzLDxici8-ZG9jdG9yLCBtb2RlbHMsIGV4cG9ydFwiXVxuICAgICAgICBtY3BbXCJcdWQ4M2RcdWRkMGMgTUNQIHNlcnZlcjxici8-c3RkaW8gb3IgU3RyZWFtYWJsZSBIVFRQXCJdXG4gICAgICAgIHR1aVtcIlx1ZDgzZFx1ZGRhNVx1ZmUwZiBzcXVhZC10dWk8YnIvPlJhdGF0dWlcIl1cbiAgICAgICAgc3ViZ3JhcGggY29yZVtcIlx1ZDgzZVx1ZGRlMCBzcXVhZC1jb3JlXCJdXG4gICAgICAgICAgICByb29tW1wiXHVkODNjXHVkZmUwIHJvb20gaGFuZGxlXCJdXG4gICAgICAgICAgICBidXNbXCJcdWQ4M2RcdWRlOGMgaW4tcHJvY2VzcyBidXNcIl1cbiAgICAgICAgICAgIHJvdXRlcltcIlx1ZDgzZVx1ZGRlZCByb3V0ZXI8YnIvPnNlcmlhbGl6ZWQgYXV0aG9yaXR5PGJyLz5mb3Igcm9vbSBjaGFuZ2VzXCJdXG4gICAgICAgICAgICBlbmdpbmVbXCJcdWQ4M2VcdWRkNGIgY29udGVzdCBlbmdpbmU8YnIvPmFuZCBwcm9tcHRzXCJdXG4gICAgICAgIGVuZFxuICAgICAgICBhZ2VudHNbXCJcdWQ4M2VcdWRkMTYgc3F1YWQtYWdlbnRzPGJyLz5PcGVuUm91dGVyIGNsaWVudCwgcmVnaXN0cnksPGJyLz5jb250ZXh0LWJvdW5kIHdvcmtlcnNcIl1cbiAgICAgICAgc3RvcmVbXCJcdWQ4M2RcdWRkYzRcdWZlMGYgc3F1YWQtc3RvcmU8YnIvPnRyYW5zYWN0aW9uYWwgY29tbWl0c1wiXVxuICAgICAgICBwcm90b1tcIlx1ZDgzZFx1ZGNkYyBzcXVhZC1wcm90b2NvbDxici8-d2lyZSB0eXBlcyB1c2VkIGJ5IGV2ZXJ5IGNyYXRlXCJdXG4gICAgZW5kXG4gICAgZGJbKFwiXHVkODNkXHVkY2JlIFNRTGl0ZSBldmVudCBsb2c8YnIvPm9uZSBzdG9yZSBwZXIgc2Vzc2lvblwiKV1cbiAgICBvcltcIlx1ZDgzY1x1ZGYxMCBPcGVuUm91dGVyXCJdXG4gICAgeW91IC0tPiBjbGlcbiAgICBjbGkgLS0-IHR1aVxuICAgIGNsaWVudCAtLT58XCJzdGRpbyBvciBTdHJlYW1hYmxlIEhUVFBcInwgbWNwXG4gICAgY2xpIC0tLSBtY3BcbiAgICB0dWkgLS0-IHJvb21cbiAgICBtY3AgLS0-IHJvb21cbiAgICByb29tIC0tPiBidXNcbiAgICBidXMgLS0-IHJvdXRlclxuICAgIGVuZ2luZSAtLT58XCJjb250ZXN0IG1vdmVzXCJ8IHJvdXRlclxuICAgIHJvdXRlciAtLT58XCJjb21taXRzXCJ8IHN0b3JlXG4gICAgc3RvcmUgLS0-IGRiXG4gICAgcm91dGVyIC0tPnxcImxlYXNlcyB3b3JrXCJ8IGFnZW50c1xuICAgIGFnZW50cyAtLT58XCJvbmUgY2FsbCBwZXIgYXR0ZW1wdFwifCBvclxuICAgIGFnZW50cyAtLT58XCJzdWJtaXRzIHJlc3VsdHNcInwgcm91dGVyXG4gICAgYnVzIC0uLT58XCJldmVudHMsIG9ubHkgYWZ0ZXIgdGhlIGNvbW1pdFwifCB0dWlcbiAgICBwcm90byAtLi0gYmluXG4gICAgY2xhc3NEZWYgZWRnZSBmaWxsOiM0YzViZDQsc3Ryb2tlOiMyZjNhOWEsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIGJyYWluIGZpbGw6IzdhNGZkMCxzdHJva2U6IzRkMmY5Nixjb2xvcjojZmZmXG4gICAgY2xhc3NEZWYgZGlzayBmaWxsOiMyZjhmNmIsc3Ryb2tlOiMxZDYxNDgsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIG5ldCBmaWxsOiNjMjY5M2Msc3Ryb2tlOiM4YTQ1MjEsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIGh1bWFuIGZpbGw6IzlhNjcwMCxzdHJva2U6IzZiNDcwMCxjb2xvcjojZmZmXG4gICAgY2xhc3MgY2xpLG1jcCx0dWkgZWRnZVxuICAgIGNsYXNzIHJvb20sYnVzLHJvdXRlcixlbmdpbmUsYWdlbnRzIGJyYWluXG4gICAgY2xhc3Mgc3RvcmUsZGIscHJvdG8gZGlza1xuICAgIGNsYXNzIG9yIG5ldFxuICAgIGNsYXNzIHlvdSxjbGllbnQgaHVtYW4iLCAibWVybWFpZCI6ICJ7XCJ0aGVtZVwiOiBcImRhcmtcIn0iLCAiYXV0b1N5bmMiOiB0cnVlLCAidXBkYXRlRGlhZ3JhbSI6IHRydWV9)

```mermaid
flowchart TB
    you["🧑 You, in a terminal"]
    client["🤖 Coding agent<br/>Claude Code, Codex, ChatGPT"]
    subgraph bin["📦 the squad binary"]
        cli["🧰 squad-cli<br/>arguments, one-shot commands,<br/>doctor, models, export"]
        mcp["🔌 MCP server<br/>stdio or Streamable HTTP"]
        tui["🖥️ squad-tui<br/>Ratatui"]
        subgraph core["🧠 squad-core"]
            room["🏠 room handle"]
            bus["🚌 in-process bus"]
            router["🧭 router<br/>serialized authority<br/>for room changes"]
            engine["🥋 contest engine<br/>and prompts"]
        end
        agents["🤖 squad-agents<br/>OpenRouter client, registry,<br/>context-bound workers"]
        store["🗄️ squad-store<br/>transactional commits"]
        proto["📜 squad-protocol<br/>wire types used by every crate"]
    end
    db[("💾 SQLite event log<br/>one store per session")]
    or["🌐 OpenRouter"]
    you --> cli
    cli --> tui
    client -->|"stdio or Streamable HTTP"| mcp
    cli --- mcp
    tui --> room
    mcp --> room
    room --> bus
    bus --> router
    engine -->|"contest moves"| router
    router -->|"commits"| store
    store --> db
    router -->|"leases work"| agents
    agents -->|"one call per attempt"| or
    agents -->|"submits results"| router
    bus -.->|"events, only after the commit"| tui
    proto -.- bin
    classDef edge fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    classDef brain fill:#7a4fd0,stroke:#4d2f96,color:#fff
    classDef disk fill:#2f8f6b,stroke:#1d6148,color:#fff
    classDef net fill:#c2693c,stroke:#8a4521,color:#fff
    classDef human fill:#9a6700,stroke:#6b4700,color:#fff
    class cli,mcp,tui edge
    class room,bus,router,engine,agents brain
    class store,db,proto disk
    class or net
    class you,client human
```

</details>

### 🔁 What happens when you press Enter

In short: **your message and its work commit in one transaction, spend is reserved against the cap, the worker sees only what was addressed, and the UI is notified only after the commit.**

<details>
<summary><b>🔁 Show the press-Enter flow</b></summary>

🔍 [Open this diagram full size](https://mermaid.live/view#base64:eyJjb2RlIjogImZsb3djaGFydCBURFxuICAgIFVbXCJcdWQ4M2VcdWRkZDEgWW91IHNlbmQgYSBtZXNzYWdlXCJdIC0tPiBUW1wiXHVkODNkXHVkZGE1XHVmZTBmIFRVSSBzdWJtaXRzIGl0XCJdXG4gICAgVCAtLT4gSzFbXCJcdWQ4M2VcdWRkZTAgQ29yZSBjb21taXRzIG1lc3NhZ2UgYW5kIHdvcms8YnIvPmluIG9uZSB0cmFuc2FjdGlvblwiXVxuICAgIEsxIC0tPiBLMltcIlx1ZDgzZFx1ZGRjNFx1ZmUwZiBTcGVuZCByZXNlcnZlZCBhZ2FpbnN0IHRoZSBkYWlseSBjYXBcIl1cbiAgICBLMiAtLT4gQVtcIlx1ZDgzZVx1ZGQxNiBXb3JrZXIgZGlzcGF0Y2hlZCwgYm91bmQgdG88YnIvPndoYXQgd2FzIGFkZHJlc3NlZFwiXVxuICAgIEEgLS0-IE9bXCJcdWQ4M2NcdWRmMTAgT3BlblJvdXRlciBzdHJlYW1zIHRoZSByZXBseVwiXVxuICAgIE8gLS0-IEszW1wiXHVkODNlXHVkZGUwIFJlcGx5IGNvbW1pdHRlZCw8YnIvPnJlc2VydmF0aW9uIHNldHRsZWRcIl1cbiAgICBLMyAtLT4gTltcIlx1ZDgzZFx1ZGRhNVx1ZmUwZiBVSSBub3RpZmllZCBvbmx5IGFmdGVyIHRoZSBjb21taXRcIl1cbiAgICBOIC0tPiBSW1wiXHVkODNlXHVkZGQxIFJlcGx5IGFwcGVhcnMgaW4gdGhlIHJvb21cIl1cbiAgICBjbGFzc0RlZiB5b3UgZmlsbDojOWE2NzAwLHN0cm9rZTojNmI0NzAwLGNvbG9yOiNmZmZcbiAgICBjbGFzc0RlZiBjb3JlIGZpbGw6IzdhNGZkMCxzdHJva2U6IzRkMmY5Nixjb2xvcjojZmZmXG4gICAgY2xhc3NEZWYgdWkgZmlsbDojNGM1YmQ0LHN0cm9rZTojMmYzYTlhLGNvbG9yOiNmZmZcbiAgICBjbGFzc0RlZiBuZXQgZmlsbDojYzI2OTNjLHN0cm9rZTojOGE0NTIxLGNvbG9yOiNmZmZcbiAgICBjbGFzcyBVLFIgeW91XG4gICAgY2xhc3MgSzEsSzIsSzMsQSBjb3JlXG4gICAgY2xhc3MgVCxOIHVpXG4gICAgY2xhc3MgTyBuZXQiLCAibWVybWFpZCI6ICJ7XCJ0aGVtZVwiOiBcImRhcmtcIn0iLCAiYXV0b1N5bmMiOiB0cnVlLCAidXBkYXRlRGlhZ3JhbSI6IHRydWV9)

```mermaid
flowchart TD
    U["🧑 You send a message"] --> T["🖥️ TUI submits it"]
    T --> K1["🧠 Core commits message and work<br/>in one transaction"]
    K1 --> K2["🗄️ Spend reserved against the daily cap"]
    K2 --> A["🤖 Worker dispatched, bound to<br/>what was addressed"]
    A --> O["🌐 OpenRouter streams the reply"]
    O --> K3["🧠 Reply committed,<br/>reservation settled"]
    K3 --> N["🖥️ UI notified only after the commit"]
    N --> R["🧑 Reply appears in the room"]
    classDef you fill:#9a6700,stroke:#6b4700,color:#fff
    classDef core fill:#7a4fd0,stroke:#4d2f96,color:#fff
    classDef ui fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    classDef net fill:#c2693c,stroke:#8a4521,color:#fff
    class U,R you
    class K1,K2,K3,A core
    class T,N ui
    class O net
```

</details>

### 🎞️ The life of a contest

A peer-voted tournament, from the prompt to the follow-ups. Other modes change the middle steps; the commit, spend and notify rhythm stays the same.

<details open>
<summary><b>🎞️ Show the contest in eight steps (portrait, fits a phone)</b></summary>

🔍 [Open this diagram full size](https://mermaid.live/view#base64:eyJjb2RlIjogImZsb3djaGFydCBUQlxuICAgIHAxW1wiMSBcdWQ4M2VcdWRkZDEgUHJvbXB0PGJyLz5jb3N0IHByZXZpZXcsIGNvbmZpcm1cIl0gLS0-IHAyW1wiMiBcdWQ4M2RcdWRkMTIgQ29tbWl0PGJyLz53b3JrIHNhdmVkLCBzcGVuZCByZXNlcnZlZFwiXVxuICAgIHAyIC0tPiBwM1tcIjMgXHVkODNlXHVkZDE2IEZhbiBvdXQ8YnIvPmV2ZXJ5IGVudHJhbnQgYW5zd2Vyc1wiXVxuICAgIHAzIC0tPiBwNFtcIjQgXHVkODNkXHVkZTQ4IEJsaW5kIGJhbGxvdHM8YnIvPnNjb3JlcyBhbmQgY3JpdGlxdWVzXCJdXG4gICAgcDQgLS0-IHA1W1wiNSBcdTI3MDJcdWZlMGYgRWxpbWluYXRlPGJyLz50aGUgbG93ZXN0IGdvZXMgb3V0XCJdXG4gICAgcDUgLS0-IHA2W1wiNiBcdTI3MGRcdWZlMGYgUmV2aXNlPGJyLz5mcm9tIHRoZSBjcml0aXF1ZXNcIl1cbiAgICBwNiAtLT58XCJuZXh0IHJvdW5kXCJ8IHA0XG4gICAgcDYgLS0-IHA3W1wiNyBcdWQ4M2NcdWRmYzYgQ2hhbXBpb248YnIvPnJlc3VsdCBzYXZlZFwiXVxuICAgIHA3IC0tPiBwOFtcIjggXHVkODNjXHVkZmFmIE5vdyB3aGF0Pzxici8-XHVkODNkXHVkY2EzIFx1ZDgzZFx1ZGVhMiBcdWQ4M2RcdWRjODEgXHVkODNkXHVkY2NiXCJdXG4gICAgY2xhc3NEZWYgYSBmaWxsOiM0YzViZDQsc3Ryb2tlOiMyZjNhOWEsY29sb3I6I2ZmZlxuICAgIGNsYXNzRGVmIGIgZmlsbDojN2E0ZmQwLHN0cm9rZTojNGQyZjk2LGNvbG9yOiNmZmZcbiAgICBjbGFzc0RlZiBjIGZpbGw6IzJmOGY2YixzdHJva2U6IzFkNjE0OCxjb2xvcjojZmZmXG4gICAgY2xhc3MgcDEscDggYVxuICAgIGNsYXNzIHAyLHAzLHA0LHA1LHA2IGJcbiAgICBjbGFzcyBwNyBjIiwgIm1lcm1haWQiOiAie1widGhlbWVcIjogXCJkYXJrXCJ9IiwgImF1dG9TeW5jIjogdHJ1ZSwgInVwZGF0ZURpYWdyYW0iOiB0cnVlfQ)

```mermaid
flowchart TB
    p1["1 🧑 Prompt<br/>cost preview, confirm"] --> p2["2 🔒 Commit<br/>work saved, spend reserved"]
    p2 --> p3["3 🤖 Fan out<br/>every entrant answers"]
    p3 --> p4["4 🙈 Blind ballots<br/>scores and critiques"]
    p4 --> p5["5 ✂️ Eliminate<br/>the lowest goes out"]
    p5 --> p6["6 ✍️ Revise<br/>from the critiques"]
    p6 -->|"next round"| p4
    p6 --> p7["7 🏆 Champion<br/>result saved"]
    p7 --> p8["8 🎯 Now what?<br/>💣 🚢 💁 📋"]
    classDef a fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    classDef b fill:#7a4fd0,stroke:#4d2f96,color:#fff
    classDef c fill:#2f8f6b,stroke:#1d6148,color:#fff
    class p1,p8 a
    class p2,p3,p4,p5,p6 b
    class p7 c
```

</details>

<details>
<summary><b>🎞️ Show the compact sequence (wide diagram, zoom on a phone)</b></summary>

🔍 [Open this diagram full size](https://mermaid.live/view#base64:eyJjb2RlIjogInNlcXVlbmNlRGlhZ3JhbVxuICAgIGF1dG9udW1iZXJcbiAgICBwYXJ0aWNpcGFudCBVIGFzIFx1ZDgzZVx1ZGRkMSBZb3VcbiAgICBwYXJ0aWNpcGFudCBDIGFzIFx1ZDgzZVx1ZGRlMCBDb3JlXG4gICAgcGFydGljaXBhbnQgUyBhcyBcdWQ4M2RcdWRkYzRcdWZlMGYgU3RvcmVcbiAgICBwYXJ0aWNpcGFudCBNIGFzIFx1ZDgzZVx1ZGQxNiBNZW1iZXJzXG4gICAgVS0-PkM6ICR0b3VybmFtZW50IGJyaWVmIEBwZWVyc1xuICAgIEMtLT4-VTogY29zdCBwcmV2aWV3LCBjb25maXJtXG4gICAgQy0-PlM6IGNvbW1pdCB3b3JrLCByZXNlcnZlIHNwZW5kXG4gICAgQy0-Pk06IGZhbiBvdXQgdGhlIGJyaWVmXG4gICAgTS0-PkM6IGVudHJpZXNcbiAgICBsb29wIGVhY2ggcm91bmRcbiAgICAgICAgQy0-Pk06IGJsaW5kIGJhbGxvdHNcbiAgICAgICAgTS0-PkM6IHNjb3JlcywgY3JpdGlxdWVzXG4gICAgICAgIE5vdGUgb3ZlciBDOiBubyBxdW9ydW0_IGp1ZGdlIGRlY2lkZXNcbiAgICAgICAgQy0-PkM6IGRyb3AgdGhlIGxvd2VzdFxuICAgICAgICBDLT4-TTogY3JpdGlxdWVzLCByZXZpc2VcbiAgICBlbmRcbiAgICBDLT4-UzogY29tbWl0IGNoYW1waW9uLCBzYXZlIHJlc3VsdFxuICAgIEMtLT4-VTogbm90aWZ5LCB0aGVuIE5vdyB3aGF0P1xuICAgIE5vdGUgb3ZlciBVLEM6IFx1ZDgzZFx1ZGNhMyBcdWQ4M2RcdWRlYTIgXHVkODNkXHVkYzgxIFx1ZDgzZFx1ZGNjYiBmb2xsb3ctdXBzIiwgIm1lcm1haWQiOiAie1widGhlbWVcIjogXCJkYXJrXCJ9IiwgImF1dG9TeW5jIjogdHJ1ZSwgInVwZGF0ZURpYWdyYW0iOiB0cnVlfQ)

```mermaid
sequenceDiagram
    autonumber
    participant U as 🧑 You
    participant C as 🧠 Core
    participant S as 🗄️ Store
    participant M as 🤖 Members
    U->>C: $tournament brief @peers
    C-->>U: cost preview, confirm
    C->>S: commit work, reserve spend
    C->>M: fan out the brief
    M->>C: entries
    loop each round
        C->>M: blind ballots
        M->>C: scores, critiques
        Note over C: no quorum? judge decides
        C->>C: drop the lowest
        C->>M: critiques, revise
    end
    C->>S: commit champion, save result
    C-->>U: notify, then Now what?
    Note over U,C: 💣 🚢 💁 📋 follow-ups
```

</details>

<details>
<summary><b>🎞️ Show the detailed sequence (wide diagram, zoom on a phone)</b></summary>

🔍 [Open this diagram full size](https://mermaid.live/view#base64:eyJjb2RlIjogInNlcXVlbmNlRGlhZ3JhbVxuICAgIGF1dG9udW1iZXJcbiAgICBwYXJ0aWNpcGFudCBVIGFzIFx1ZDgzZVx1ZGRkMSBZb3VcbiAgICBwYXJ0aWNpcGFudCBUIGFzIFx1ZDgzZFx1ZGRhNVx1ZmUwZiBUVUlcbiAgICBwYXJ0aWNpcGFudCBDIGFzIFx1ZDgzZVx1ZGRlMCBDb3JlXG4gICAgcGFydGljaXBhbnQgUyBhcyBcdWQ4M2RcdWRkYzRcdWZlMGYgU1FMaXRlIGxvZ1xuICAgIHBhcnRpY2lwYW50IE0gYXMgXHVkODNlXHVkZDE2IE1lbWJlcnMgdmlhIE9wZW5Sb3V0ZXJcbiAgICBVLT4-VDogQGFsbCAkdG91cm5hbWVudCBicmllZiBAcGVlcnNcbiAgICBULT4-Qzogc3VibWl0XG4gICAgQy0tPj5VOiBjb3N0IHByZXZpZXdcbiAgICBVLT4-QzogY29uZmlybVxuICAgIEMtPj5TOiBjb21taXQgd29yaywgcmVzZXJ2ZSBzcGVuZFxuICAgIEMtPj5NOiBmYW4gb3V0IHRoZSBicmllZiwgb25lIGNhbGwgZWFjaFxuICAgIE0tPj5DOiBlbnRyaWVzXG4gICAgQy0-PlM6IGNvbW1pdCBlbnRyaWVzXG4gICAgbG9vcCBlYWNoIHJvdW5kLCB1bnRpbCBvbmUgY2hhbXBpb24gaXMgbGVmdFxuICAgICAgICBDLT4-TTogYmxpbmQgZW50cmllcywgbm90IHlvdXIgb3duXG4gICAgICAgIE0tPj5DOiBzY29yZXMgMSB0byAxMCwgY3JpdGlxdWVzXG4gICAgICAgIE5vdGUgb3ZlciBDOiBubyBxdW9ydW0_IHRoZSBqdWRnZSBkZWNpZGVzXG4gICAgICAgIEMtPj5TOiBjb21taXQgYmFsbG90c1xuICAgICAgICBDLT4-QzogZWxpbWluYXRlIHRoZSBsb3dlc3RcbiAgICAgICAgQy0-Pk06IGFsbCBjcml0aXF1ZXMsIGFub255bW91c1xuICAgICAgICBNLT4-QzogcmV2aXNlZCBlbnRyaWVzXG4gICAgZW5kXG4gICAgQy0-PlM6IGNvbW1pdCBjaGFtcGlvbiwgc2F2ZSByZXN1bHRcbiAgICBDLS0-PlQ6IG5vdGlmeSwgYWZ0ZXIgdGhlIGNvbW1pdFxuICAgIFQtLT4-VTogTm93IHdoYXQ_XG4gICAgTm90ZSBvdmVyIFQsQzogXHVkODNkXHVkY2EzIEJsb3cgaXQgdXAsIFx1ZDgzZFx1ZGVhMiBQYXRjaCB0aGUgaG9sZXMsPGJyLz5cdWQ4M2RcdWRjODEgTmVnYXRpdmUgTmFuY3ksIFx1ZDgzZFx1ZGNjYiBXcml0ZSB0aGUgUFJEIiwgIm1lcm1haWQiOiAie1widGhlbWVcIjogXCJkYXJrXCJ9IiwgImF1dG9TeW5jIjogdHJ1ZSwgInVwZGF0ZURpYWdyYW0iOiB0cnVlfQ)

```mermaid
sequenceDiagram
    autonumber
    participant U as 🧑 You
    participant T as 🖥️ TUI
    participant C as 🧠 Core
    participant S as 🗄️ SQLite log
    participant M as 🤖 Members via OpenRouter
    U->>T: @all $tournament brief @peers
    T->>C: submit
    C-->>U: cost preview
    U->>C: confirm
    C->>S: commit work, reserve spend
    C->>M: fan out the brief, one call each
    M->>C: entries
    C->>S: commit entries
    loop each round, until one champion is left
        C->>M: blind entries, not your own
        M->>C: scores 1 to 10, critiques
        Note over C: no quorum? the judge decides
        C->>S: commit ballots
        C->>C: eliminate the lowest
        C->>M: all critiques, anonymous
        M->>C: revised entries
    end
    C->>S: commit champion, save result
    C-->>T: notify, after the commit
    T-->>U: Now what?
    Note over T,C: 💣 Blow it up, 🚢 Patch the holes,<br/>💁 Negative Nancy, 📋 Write the PRD
```

</details>

| Beat | What the code and docs say |
|:--|:--|
| 🔒 **Commit first** | Messages and work commit in one transaction before any worker starts. |
| 🙈 **Blind ballots** | Each voter sees shuffled blind entries, excluding its own. Without `@peers`, a single blind judge ranks them instead. |
| ✂️ **Elimination** | The lowest-ranked entrant goes out each round until one champion remains. |
| ✍️ **Revise from critiques** | Survivors receive all critiques anonymously before revising. |
| 🎯 **Follow-ups** | The saved result feeds [Now what?](#-now-what-v080): attack, patch, repeat, then write the PRD. |

## 🔑 Finish setup: key, doctor, first message

### 2️⃣ Add your key

<a id="key-update"></a>

Squad reads configuration from environment variables only, and from exactly one env file. The quickest private setup is a file in your config directory (Linux and macOS use different directories, so pick your block; each assumes Squad is already installed). Replace `your-key-here` on the first line with your key. **These blocks create the file only if it is missing and never overwrite one you already have.**

**🐧 Linux x64: create the file**

```bash
KEY='your-key-here'
D=$HOME/.config
X=${XDG_CONFIG_HOME:-$D}
K=$X/squad
N=OPENROUTER_API_KEY
mkdir -p "$K"
if [ -e "$K/.env" ]
then echo "Kept .env"
else ( umask 077; set -C
  printf '%s\n' "$N=$KEY" \
  > "$K/.env" )
fi
chmod 600 "$K/.env"
squad doctor
```

**🍎 macOS Apple silicon: create the file**

```bash
KEY='your-key-here'
D=$HOME/Library
S="Application Support"
K="$D/$S/squad"
N=OPENROUTER_API_KEY
mkdir -p "$K"
if [ -e "$K/.env" ]
then echo "Kept .env"
else ( umask 077; set -C
  printf '%s\n' "$N=$KEY" \
  > "$K/.env" )
fi
chmod 600 "$K/.env"
squad doctor
```

**🔁 Already have a `.env`? Change only the key.** This drops the old `OPENROUTER_API_KEY` line (with or without `export`), adds the new one, stops without touching your file if it cannot be read, and leaves your roster, budget and every other setting alone. Set `F` to your file first: `$HOME/.config/squad/.env` on Linux, `$HOME/Library/Application Support/squad/.env` on macOS, or `.env` in a checkout.

```bash
KEY='your-key-here'
F=$HOME/.config/squad/.env
N=OPENROUTER_API_KEY
S='[[:space:]]'
P="^$S*(export$S+)?$N$S*="
T=$(mktemp "$F.XXXXXX") \
  && { grep -Ev "$P" "$F"
       [ $? -le 1 ]; } \
       > "$T" \
  && printf '%s\n' \
       "$N=$KEY" >> "$T" \
  && mv "$T" "$F" \
  && squad doctor \
  || rm -f "$T"
```

A `.env` in the directory you run `squad` from works too, and so does `export OPENROUTER_API_KEY=...` in your shell (a shell variable wins over the file). Full rules are in [Configuration](#-configuration).

### 3️⃣ Check, then start the room

```bash
squad doctor
squad
```

`squad doctor` runs the offline checks; add `--online` to also test OpenRouter reachability and your key. Every failing check prints a `Fix:` line, and the last line names the single next step. `squad` opens the room, as a new session (`squad -r` resumes the newest one, `squad -r <id>` a specific one, `squad sessions` lists them).

![A readable 1.5-second empty-key setup leads to an editorial comparison of free-scan consent and a working free picker row, then the actual @all question and contrasting answers with both real bylines. The fresh profile has zero historical proven models; proven-first ordering is not demonstrated. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/first-run.gif)

A readable 1.5-second empty-key setup leads to an editorial comparison of free-scan consent and a working free picker row, then the actual @all question and contrasting answers with both real bylines. The fresh profile has zero historical proven models; proven-first ordering is not demonstrated. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.


### 4️⃣ Say hello to the squad

| Try this | What happens |
|:--|:--|
| `@all In one sentence: what is the most underrated Unix command?` | All configured members answer, streaming side by side. |
| `@grok @gemini $debate Which pick would save a new developer more time? @judge` | A judged two-member debate. Squad shows a cost preview first. |
| Press `F1` (or `?` outside a text field) | Context help. `/help [topic]` opens a topic, and `/` filters. No model call, no cost. |
| Press `Tab` on an empty line | The starter menu. `@`+Tab lists members, `$`+Tab lists modes, `/`+Tab lists commands. |

Check the install any time with `squad --version` and `squad --help`. The published v0.8.0 and v0.9.0-beta.1 binaries do not ship shell completion generation or a man page; use `squad help` and `squad <command> --help`. No completion or man-page installation is required.

## 📟 Squad at a glance

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Squad is a terminal chat room for several LLMs at once, through [OpenRouter](https://openrouter.ai). Address them with `@nick` or `@all`; **a model only ever sees what was addressed to it**. One Rust binary, a [Ratatui](https://ratatui.rs) UI, one SQLite file, your own key. Nothing runs on a server of ours.

```text
@all Come up with a good use case for redis pub and sub that will go viral on github.
@grok @gemini $debate your solutions until $ROUNDS at which time @judge decides which is better
```

| Fact | Value |
|:--|:--|
| 🤖 **Room** | 1 to 12 models, `@judge` is never a member |
| 💬 **Plain `@all` question** | **Needs re-measure** for seven members ($0.09 historical six-member mean) |
| ⚖️ **Judged 10-round debate** | **$2.81** historical mean for `@claude @openai`, unchanged two-member roster |
| 🧢 **Daily cap** | **$150** default, checked before every call |
| 📐 **Terminal** | 80×24 minimum, macOS arm64 or Linux x64 builds; per-terminal status in the [support matrix](docs/terminal-support.md) |

<details>
<summary><b>🆚 Why a squad instead of a single chat?</b></summary>

| One model, one chat | Squad |
|:--|:--|
| One voice, one framing | Up to 12 models; `@nick` picks who hears you |
| You have to notice disagreement | `$debate` makes two argue, scored by a judge |
| You hope the plan is complete | `$grill`, `$census` and `$crosscheck` attack it |
| Cost is a surprise | Preflight card with estimate, reserve and remaining, **before** anything runs |
| Crashes are the app's problem | Every change commits in one transaction. Bare `squad` starts a new session; `squad -r` resumes |
| Copy and paste | `squad send --json` for scripts, `squad mcp` for Claude, Codex and ChatGPT |

![Platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%C2%B7%20Linux%20x64-5b8def?style=flat-square&labelColor=1e1e2e)
![Daily cap](https://img.shields.io/badge/daily%20cap-%24150%20default-f9e2af?style=flat-square&labelColor=1e1e2e)

</details>

## 🆕 What's new in v0.9.0-beta.1

**Prerelease:** v0.8.0 remains the latest stable version used by the installation examples. This beta addresses the [round-seven](docs/reports/ux-rounds/round-7.md) through [round-ten UX findings](docs/reports/ux-rounds/round-10.md); the updated candidate still needs its independent acceptance review.

- **Retained recovery material:** Retry reconstructs the admitted input and uses the current room roster. Refused PRD previews no longer trap navigation after saving; exhausted Patch bindings lead to model repair. Native PRD recovery keeps the goal, starting point and inline settings; larger-context, staged and free-roster alternatives are checked before being offered.
- **Broader fail-over:** every frozen single-member step can replace a failed model within its approved bounds. The offline Enter-only chaos chain verifies the path through injected failures to a saved PRD.
- **Review tooling:** structural telemetry, help-control checks and the [expanded review kit](docs/review-kit/v2/README.md) drive offline journeys, including native macOS capture. Receipts distinguish worker captures from integration checks.

- **Predictable keys:** Ctrl+C cancels active work in place before quitting; Esc backs out without quitting setup. q exits root menus, returns from submenus and remains literal in text fields. Unsaved draft discard defaults to keeping your text.
- **Help in place:** mode-specific F1 help keeps drafts, participant choices, menu selection and reader position. Normal work opens task help; current errors open recovery help. Setup uses the same help controller; theme and palette help return to their exact origin.
- **Readable narrow screens:** folded member lists preserve prose width, selected explanations wrap, shortened cells show an ellipsis, and failed runs present recovery before result-dependent actions. Repeated finding descriptions appear once.
- **Saved files and readers:** title-first results preserve complete prose, name Probe explanations and PRD structure checks, disclose failed replies and retain accepted partial evidence. Comparison/task references use stored mappings and disclose ambiguity. Code, identifiers and technical JSON stay copyable; the reader stops at the final page and supports Home/End and g/G. Press `d` for technical run details and return to the same reading position.
- **Theme portability:** colored themes use explicit contrast-checked foreground/background pairs; Mono and NO_COLOR keep terminal colors and textual selection.
- **Human headless output:** `squad send` shows replies, readable results and a short usage summary; `--json` and `--verbose` retain diagnostic records. Plain startup explains that interactive plain menus are unavailable and offers headless commands. `squad modes` lists the modes offline.

The [six-minute walkthrough](docs/demo/walkthrough.md) includes offline preparation, resumable checkpoints and clearly labelled recording cuts. The [beta report](docs/reports/v0.9.0-beta.1/report.md) tracks integration checks, Linux/macOS CI and remaining review limits. The recordings below remain labelled **Squad v0.8.0, offline fixture**.

### Guided workflow from v0.8.0

Squad now opens with one question: **What are you here to do?** Pick **Build a plan** to compete for a plan and make it stronger, **Break something** to test or attack something that already exists, or **Just chat** to open the room.

When a contest ends, **Now what?** suggests the next step and keeps the rest a key away. This is the suggested path:

**🏆 Tournament ➜ 💣 Blow it up ➜ 🚢 Patch the holes ➜ 💁 Negative Nancy ➜ 📋 Write the PRD**

| Step | Option | What it does |
|:--:|:--|:--|
| 1 | 🏆 **Tournament** `[a]` | Models compete to choose the best plan. |
| 2 | 💣 **Blow it up** `[b]` | Everyone attacks the plan, and the holes that survive stay on the list. |
| 3 | 🚢 **Patch the holes** `[p]` | The plan is rewritten against the findings so far. Enabled once findings exist. |
| 4 | 💁 **Negative Nancy** `[n]` | Every model lists why the plan will fail, the plan is revised, then attacked again. |
| 5 | 📋 **Write the PRD** `[w]` | Everything so far becomes a build spec, saved as a file. It is available at any step. |

Choose **Back to the room** `[q]` or Esc to keep the result and return; Ctrl+C cancels running work first; when idle it quits. The suggested Enter default advances from the tournament through attack, Patch and Nancy to the saved PRD, then opens the PRD reader. The reader preselects the way back to the room. Paid spending still follows the displayed approval step.

- ⌨️ **Expert mode:** press **Ctrl+G** to switch guidance off. Decisions then take one line each, and every existing command, `$` mode, `@` member and palette entry still works. `squad --expert` and `squad --guided` override the saved choice for one run.
- 💁 **Negative Nancy:** `$negative_nancy`, or its plain alias `$why_it_fails`. Three attack-only rounds, one full revision, then three more. Choose one to five rounds per half with `--rounds`.
- 🎨 **Themes:** 19 built-in palettes, from dark, light and mono to editor themes such as Dracula, Nord and Tokyo Night. Preview them with `/theme`; Enter keeps one and Esc goes back.
- 🛟 **Member fail-over:** a single-member step with provider or exhausted format failures tries another eligible room model, preserves the failed call's accounting, and keeps paid replacements within the approved maximum.
- 💸 **Honest cost preview:** menus defer paid prices until the material is quoted. Saved follow-ups show likely and maximum cost from the same planner used to admit the step. Continue waits for the quote; budget recovery offers a fitting roster or an explicit increase for today.
- 📋 **Readable saved PRD:** the deliverable leads with its title and plan, summarizes risks once, and folds input provenance into evidence. The local reader keeps long filenames readable without exposing internal cache folders. Reports and expanded transcripts render headings, emphasis and lists as formatted text. Finished files end in `-prd.md`; recovery labels completion criteria that were not agreed by the squad.
- 🎨 **Live theme preview:** the populated room stays visible and re-wraps behind the picker. Enter keeps the preview; Esc restores the room's palette and width.
- ❓ **Help and recovery:** context help, labelled next-step menus, an expert `?` action list and visible back/exit keys explain how to continue. Failed steps name the cause and recommend a repair; rejected ballots and machine evidence stay in F7 details.
- 🔌 **MCP tools:** the same contests are available to coding agents. Five direct review tools take a plan or a file path and an optional `max_usd` cap. Only Negative Nancy and Grill accept `rounds`.

| MCP tool | What it does | `rounds` |
|:--|:--|:--|
| `squad_negative_nancy` | Attack, full revision, attack again. | Default 3 per half, 1 to 5. |
| `squad_blow_it_up` | Attack, challenge, ruling, ranked surviving findings. | Not settable. |
| `squad_tournament` | Peer-voted elimination, with the judge as fallback. | Follows the number of entrants. |
| `squad_grill` | The first member leads the plan; others cross-examine it. | Default 3, 1 to 10. |
| `squad_forge` | The plan becomes a design brief for drafts, critique and fusion. | Not settable. |

Without a `max_usd` cap, MCP runs use verified free members only. Paid runs need an explicit cap.

## 🧭 Guided mode

Opening an idle room asks **What are you here to do?** Choose **Build a plan**, **Break something**, or **Just chat**. The first option is selected: arrows and Enter work, as do the displayed numbers and letters. Resumed rooms preserve their transcript with the same three choices on a compact line; incoming work dismisses it. Each door lists its modes with a short description and a free or priced-when-you-start label. Paid prices are calculated for the material at admission, rather than showing a generic catalog maximum. Enter the requested question or material, then press Enter for everyone or type member names (without `@`) to select participants. Normal admission, budget checks and cost approval still apply; free rooms say FREE.

Paste material directly, or enter `file:/path/to/plan.md` to load a UTF-8 file up to 64 KiB. Modes that need multiple sections explain the `--` separator; Ctrl+J inserts a newline. Esc goes back at each step and opens plain chat at the first screen. `$`, `@` and `/` switch to the normal prompt. Ctrl+P opens commands; F1 and ? open help and return to the same menu. `$` retains every registered mode and groups suggestions under the same doors.

| 🚪 Door | Modes |
|---|---|
| 🏗️ Build a plan | `tournament`, `forge`, `debate`, `decide`, `forecast`, `bass_ackwards_prd`, `negotiate`, `rank`, `survey`, `census` |
| 💥 Break something | `blow_it_up`, `negative_nancy`, `grill`, `debug`, `trace`, `probe`, `crosscheck`, `readback`, `tune` |
| ➕ More | None of the current modes needs this category. |

### ⌨️ Expert mode

**Expert mode:** Ctrl+G toggles guidance and saves the choice to `menu-preferences.json` in the effective data directory. The command palette includes the same toggle. `squad --expert` and `squad --guided` override that saved choice for the current run. Expert result menus use Tab to expand the action list; ? opens help. Expert startup shows `[p]lan  [b]reak  [c]hat  ·  $ lists every mode`. After three successful contests across sessions, guidance offers expert mode once: `[y] yes`, `[n] not now`, `[d] don't ask again`; any answer (including Esc) prevents future offers. Failed, stopped and cancelled runs do not count. Ctrl+C cancels running work first; when idle it quits, confirming unsaved drafts.

![Two seconds of the guided menu, Ctrl+G into the full action-key strip, b · Blow it up, its actual finding, then Ctrl+G back to the Guided menu. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/expert.gif)

Two seconds of the guided menu, Ctrl+G into the full action-key strip, b · Blow it up, its actual finding, then Ctrl+G back to the Guided menu. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

<details>
<summary><b>🔬 More: where each mode lives, expert mode, plan chains and the saved ledger</b></summary>

Census belongs to Build because it collects and refines independent plans. Trace and Probe investigate supplied material or evidence, so they belong to Break. Negative Nancy is available under Break and after a saved result: `$negative_nancy` (alias `$why_it_fails`) runs three attack-only rounds, one complete revision, then three more attack rounds. `--rounds 1..5` changes the rounds per half. The report groups repeated reasons and separates fixed, surviving and new findings.



A chain can start with a tournament or a standalone mode such as Forge; either can go straight to a PRD. When a contest finishes, **Now what?** groups choices into **Keep going** and **Finish**. You can **Write the PRD** under `[w]` at any step, including directly after a tournament. Attack or revise as much as useful, then finish the build spec with the existing `$bass_ackwards_prd` mode. After an attack, Patch is selected when findings remain; after a patch with no remaining findings, Negative Nancy is selected. After a PRD is saved, its filename is the headline and Keep going offers attacks and **Revise the PRD**.

**Saved so far** lists the work in the current plan chain. The private `plan-chains.json` file inside the session directory preserves the original question, saved files, latest plan, and fixed, surviving or deliberately accepted findings across quit/resume. The confirmation names what goes into the PRD and its price (or free). Follow-ups use this saved context without earlier chat. A patch's explicit finding dispositions are retained; missing dispositions stay unresolved. Starting a plan from the start menu starts a separate chain. Choose leave to return to startup (guided) or the prompt (expert); Ctrl+C exits.

</details>

```text
What are you here to do?
> 1. [p] Build a plan
  2. [b] Break something
  3. [c] Just chat

Build a plan
> 1. [a] tournament · FREE: Compete to choose the best plan
  2. [b] forge · FREE: Merge drafts into one strong result
  ...
  [q] Back · Esc back

Congratulations! Your champion's result is saved.
Now what?
Suggested path: Tournament → Blow it up → Patch → Negative Nancy → PRD

Keep going
> [b] 💣 Blow it up
  [n] Negative Nancy
  [p] Patch the holes (requires findings)
  [g] Grill the plan
  [f] Forge it
  [r] Rematch
  [a] Ask the champion

Finish
  [w] Write the PRD
  [v] Read the result
  [q] Back to the room · Ctrl+C exits Squad
```

<p><img src="docs/reports/onramp-evidence/80x24-dark-21-guided-start.png" alt="Guided startup at 80 by 24: Build a plan is selected, with Break something, Just chat, Enter, Esc and exit controls visible." width="560"></p>

<p><img src="docs/reports/onramp-evidence/80x24-dark-21-guided-break.png" alt="The Break door at 80 by 24, including Negative Nancy, free price previews, back and command controls." width="560"></p>

<p><img src="docs/reports/onramp-evidence/80x24-dark-23-guided-tournament-result.png" alt="Now what after a tournament: the champion and saved file, preselected Blow It Up, Negative Nancy and the leave option." width="560"></p>

The same setting controls expanded menus and compact expert result lines, such as `>[b]low it up [n]ancy [p]atch [g]rill [f]orge [r]ematch [a]sk [w]rite PRD [v]Read the result [q]Back to the room`. Patch uses the current best plan and unresolved findings, preserving fixed and accepted dispositions in the chain ledger.

## 🆓 Start free

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
squad
```

That is the whole path. With no key, `squad` opens a guided setup in three short screens, marked "1 of 3", "2 of 3" and "3 of 3": paste a free-to-create
[OpenRouter key](https://openrouter.ai/keys) (masked; `o` opens the key page, and over SSH
Squad prints a link to copy instead), watch Squad check that each model answers, then choose
your models. Proven or ready models are listed first and ticked up to the default seven-model roster; paid models sit
below, marked `PAID`, and are never scanned or billed until you approve it. Paid checks show
an estimate for the models it can price, the count it cannot price, and your daily
budget, including the small contest ballot check and one possible repair. Fetching prices stays cancellable and gives up after three seconds. Approved paid scans also preselect ready models; untick any you do not want. Setup prefers a free debate judge and names its price tier. Press Enter and the
room opens. Free models are rate limited and not always reliable; `Space` ticks a model, `f`
ticks every free one that answered, `r` retries the check and `Esc` goes back. `squad setup` or
`/models` reopens the same picker later.

“Proven” means the model passed ballot, attack, ruling and revision checks recorded in the catalog. “Ready” means your recent ballot check passed; shaky models may fumble contests but are fine for chat, and expert mode can select not-ready models.

<p align="center"><img src="docs/reports/onramp-evidence/80x24-dark-01-no-key.png" alt="First screen of guided setup, 1 of 3: a masked field for the OpenRouter key, with Enter to check it, o to open the key page and Esc to open Quit setup choices." width="560"></p>

<p align="center"><img src="docs/reports/onramp-evidence/80x24-dark-06-free-picker.png" alt="Third screen, Choose models: nine FREE models with a tick and an ok status each, paid models below marked needs credits, the highlighted model's full name and note, and Selected 9 of 12." width="560"></p>

<p align="center"><sub><i>The key screen and the picker at 80x24 on the offline fixture, with synthetic answers. The same screens at 140x42 and in the light and mono themes are in <a href="docs/reports/onramp-evidence/index.md">the first-run evidence</a>.</i></sub></p>

One model can chat; tournaments need three entrants, and debates need two speakers
plus a separate judge. With one ticked model, setup explains these limits and lets
you tick another or press Enter to continue with one. A debate needs a judge that
is not debating, so with two ticked models and another model that answered, the picker names it
before you save: `ernie will judge debates; it is not in the room (FREE)`. If no other model answered,
a debate stops and says so in plain words: `A debate needs a judge that is not debating. Add a
third model with /models.`

<p align="center"><img src="docs/reports/onramp-evidence/80x24-dark-16-two-models-judge-outside.png" alt="The picker with two models ticked and the line: ernie will judge debates; it is not in the room." width="560"></p>

Two things reach the network before the room opens, and both have an off switch:

| 🌐 Request | What it does | 🔌 Off switch |
|:--|:--|:--|
| 🩺 **Model checks** | One tiny request per member and the judge, remembered for 15 minutes. See [Guided setup and model selection](#-guided-setup-and-model-selection). | `squad --no-ping` or `SQUAD_PING=off` |
| 📚 **The free-model catalog** | A public, keyless fetch of OpenRouter's model list and Squad's own notes from GitHub, with a three-second limit and a one-day cache. Startup distinguishes a current list from saved or included fallbacks; failed notes downloads are remembered for six hours. It sends no credentials or user data. | `SQUAD_CATALOG=off` or `--no-catalog-update` |

Prefer a file? Copy [`.env.example.free`](.env.example.free) to `.env` and add your key:
three Nvidia entrants, Ernie as the separate free judge, Super/Ultra/Nano judge
fallbacks and a zero-dollar paid cap. Ernie completed the observed tournament-to-attack
chain on v0.8.0, but has not passed the strict all-four proof gate; see the
[December 3 recheck and limits](docs/reports/proven-models-2026-12-03-recheck.md).

## 🎯 Now what? (v0.8.0)

**🏆 Tournament ➜ 💣 Blow it up ➜ 🚢 Patch the holes ➜ 💁 Negative Nancy ➜ 📋 Write the PRD**

```mermaid
flowchart LR
    T["🏆 Tournament<br/>[a]"] --> B["💣 Blow it up<br/>[b]"]
    B --> P["🚢 Patch the holes<br/>[p]"]
    P --> N["💁 Negative Nancy<br/>[n]"]
    N --> W["📋 Write the PRD<br/>[w]"]
    T -.->|"any step"| W
    classDef step fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    classDef fin fill:#2f8f6b,stroke:#1d6148,color:#fff
    class T,B,P,N step
    class W fin
```

When a contest finishes, Squad saves its result and offers the next useful steps:
**Keep going** contains attacks, **Forge it**, **Rematch**, and, when there is a
winner, **Ask the champion**. **Patch the holes** stays listed and becomes available when unresolved findings
exist. **Negative Nancy** runs repeated attacks around a complete revision.
**Finish** always offers **[w] Write the PRD** and leave. After a PRD is saved,
Keep going offers **Revise the PRD** alongside attacks.

The most useful next step is selected: attack after a tournament, patch after findings,
Nancy after a clean patch, then PRD after a clean Nancy result. Use **↑/↓** or **j/k**, a displayed **number or letter**,
and **Enter**. **Esc** selects the leave option. Failed and cancelled runs offer
retry, model changes and leaving. Deterministic failures select a cause-specific repair and mark unchanged Retry unavailable with its reason. Save recovery appears only after saving actually fails. Type **$**, **@** or **/**
to return to the normal prompt while retaining the result. **Ctrl+P** opens the palette; **F1** or **?** opens help and returns to the same menu.

The engine loads follow-ups from saved references. Attacks, Nancy, Grill and PRD use
only the current best plan and original question; Forge uses every entrant’s final
accepted entry. PRD and Patch also receive the chain’s finding ledger in fresh
context. The confirmation names the source, word count and price. Large saved
reports do not pass through the typed-command limit. An unavailable action stays
visible with a reason and choices to change models, use a labelled extractive
summary or go back.
The session manifest preserves chain state across quit/resume; starting a new plan creates a separate chain.
Prices appear before paid follow-ups, which still pass normal budget admission;
free rooms say **free**. Chained files stay beside the original with suffixes such
as `-blown-up.md`, `-nancy.md`, `-patched.md`, `-forged.md`, and `-prd.md`; existing files are preserved.
Grill can cross-examine the saved final plan directly from the menu. Expert mode uses the same saved
preference as startup and puts the available follow-ups on a compact line.

## 🥋 The arena: nineteen contest modes

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Squad has **nineteen contest modes**: the seven original ones, the [eleven added in v0.2.0](#-new-modes-in-v020), and [Negative Nancy](docs/modes/negative_nancy.md), added in v0.8.0 and verified offline. Each one is a script on the same shared engine, and **only one contest runs per room at a time**. Start one with a `$command` in a message. Every clip below is a real recording with the idle startup trimmed and the long model waits cut; full-length originals are in [`docs/media/full/`](docs/media/full/).

### 🧭 Which one? Pick by the job

| You want to… | Use |
|:--|:--|
| Have two models argue a question and get a verdict | 🥊 [`$debate`](#-debate) |
| Get one best answer from several entrants | 🏆 [`$tournament`](#-tournament) |
| Question a plan until it is rebuilt stronger | 🧊 [`$grill`](#-grill) |
| Hunt for what your plan forgot | 📋 [`$census`](#-census) |
| Audit a plan's coverage cell by cell | ✅ [`$crosscheck`](#-crosscheck) |
| See which claims the room agrees on | 📊 [`$survey`](#-survey) |
| Turn a symptom into cheap checks you run | 🔬 [`$probe`](#-probe) |
| Write one finished artifact better than any single draft | 🔨 [`$forge`](docs/modes/forge.md) |
| Get a dated probability with spread and cruxes | 🔮 [`$forecast`](docs/modes/forecast.md) |
| Choose among two to four options on several criteria | ⚖️ [`$decide`](docs/modes/decide.md) |
| Prepare and rehearse a negotiation | 🤝 [`$negotiate`](docs/modes/negotiate.md) |
| Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again | [`$negative_nancy` / `$why_it_fails`](docs/modes/negative_nancy.md) |
| Attack a plan, spec, prompt, config or diff | 💣 [`$blow_it_up`](docs/modes/blow_it_up.md) |
| Make a spec read the same to every reader | 📖 [`$readback`](docs/modes/readback.md) |
| Narrow a failure with tests you actually run | 🐛 [`$debug`](docs/modes/debug.md) |
| Check claims against sources you supply | 🔍 [`$trace`](docs/modes/trace.md) |
| Order three to forty items by pair comparison | 🏅 [`$rank`](docs/modes/rank.md) |
| Improve a prompt against a frozen test suite | 🎛️ [`$tune`](docs/modes/tune.md) |
| Work backward from a finished result to a PRD | 🍑 [`$bass_ackwards_prd`](docs/modes/bass_ackwards_prd.md) |

The first seven have their own sections below. The eleven newer modes have guides and clips in [New modes in v0.2.0](#-new-modes-in-v020).


<details>
<summary><b>🗺️ Diagrams and the full comparison matrix (calls, blind steps, export)</b></summary>

```mermaid
flowchart TD
    Q1{"Two models<br/>disagree?"} -->|yes| A1["🥊 $debate"]
    Q1 -->|no| Q2{"A plan or spec<br/>to test?"}
    Q2 -->|yes| A2["🧊 $grill<br/>📋 $census<br/>✅ $crosscheck<br/>💣 $blow_it_up<br/>📖 $readback"]
    Q2 -->|no| Q3{"A decision,<br/>forecast or deal?"}
    Q3 -->|yes| A3["⚖️ $decide<br/>🔮 $forecast<br/>🤝 $negotiate"]
    Q3 -->|no| Q4{"A failure or<br/>claims to check?"}
    Q4 -->|yes| A4["🔬 $probe<br/>🐛 $debug<br/>🔍 $trace"]
    Q4 -->|no| Q5{"Compare or<br/>build?"}
    Q5 -->|compare| A5["🏆 $tournament<br/>📊 $survey<br/>🏅 $rank"]
    Q5 -->|build| A6["🔨 $forge<br/>🎛️ $tune<br/>🍑 $bass_ackwards_prd"]
    classDef ask fill:#9a6700,stroke:#6b4700,color:#fff
    classDef mode fill:#4c5bd4,stroke:#2f3a9a,color:#fff
    class Q1,Q2,Q3,Q4,Q5 ask
    class A1,A2,A3,A4,A5,A6 mode
```

The reference matrix is split into four short tables so each fits a phone screen. Every mode exports with `/export <mode> [id]`, where `<mode>` is the name after the `$` (for example `/export debate` or `/export blow_it_up`).

> 📱 The "Start with" and "Normal model calls" tables hold long commands and formulas: **swipe → on a phone** if a row runs past the edge.

**1. What each mode is for**

| Mode | What it's for | Blind? |
|:--|:--|:--|
| 🥊 Debate | Two members argue a question, optionally scored by a judge | No |
| 🏆 Tournament | Entrants answer; a blind judge eliminates one entrant per round | Yes (judge) |
| 🧊 Grill | Grillers challenge a leader's plan; the leader rebuilds it each round | No (shared floor) |
| 📋 Census | Members hunt for omissions, rate them anonymously, and estimate what's still unfound | Yes |
| ✅ Crosscheck | Plan-blind inventory, a cell-by-cell review, and audits | Yes |
| 📊 Survey | Members vote on claims; the report sorts them into five bands | Yes (votes and revotes) |
| 🔬 Probe | Explainers and checkers propose; explainers commit predictions; a decision tree of cheap checks | Yes |
| 🔨 Forge | Write and fuse drafts | Yes |
| 🔮 Forecast | Frame and pool a probabilistic forecast | Yes |
| ⚖️ Decide | Compare options against an agreed rubric | Yes |
| 🤝 Negotiate | Prepare and rehearse a negotiation | Yes |
| 💣 Blow It Up | Attack a plan once and challenge the attacks | Yes |
| Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again | Repeated attack-only rounds with one full rewrite in the middle | No (fresh step context) |
| 📖 Readback | Resolve conflicting readings with the human | Yes |
| 🔍 Trace | Audit claims against supplied evidence | Yes |
| 🐛 Debug | Narrow a failure with human-run tests | Yes |
| 🏅 Rank | Order human-supplied items by pair comparison | Yes |
| 🎛️ Tune | Improve a prompt against a frozen test suite | Yes |
| 🍑 Bass Ackwards PRD | Work backward from a finished result | Yes |

**2. How to start it**

| Mode | Start with |
|:--|:--|
| 🥊 Debate | `@a @b $debate <question>` |
| 🏆 Tournament | `@a @b @c $tournament <prompt>` |
| 🧊 Grill | `@leader $grill [focus]` |
| 📋 Census | `@all $census` plus a plan |
| ✅ Crosscheck | `@all $crosscheck <plan>` plus a `--` goal |
| 📊 Survey | `@all $survey <question>` or `@all $survey` |
| 🔬 Probe | `@a @b @c @d $probe <brief>` |
| 🔨 Forge | `@all $forge <task>` plus an optional `--` constraint |
| 🔮 Forecast | `@all $forecast <dated yes/no question>` plus an optional `-- <context>` |
| ⚖️ Decide | `@all $decide <decision>` plus `--` and two to four options, one per line |
| 🤝 Negotiate | `@all $negotiate <our side> -- <counterpart>` |
| Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again | `@all $negative_nancy <plan or path> [--rounds 1..5] [--author nick] [-- focus]` |
| 💣 Blow It Up | `@all $blow_it_up <paste a plan here>` plus an optional `--` focus |
| 📖 Readback | `@all $readback <spec text>` |
| 🔍 Trace | `@all $trace <question> -- <source> [-- <source>]` |
| 🐛 Debug | `@all $debug <failure> -- <limits>` |
| 🏅 Rank | `@all $rank <criterion>` plus `--` and one item per line (3 to 40) |
| 🎛️ Tune | `@all $tune <prompt>` plus `--` and the goal on its own line |
| 🍑 Bass Ackwards PRD | `@all $bass_ackwards_prd <finished result>` plus an optional `-- <where you are today>` |

**3. Normal model calls**

| Mode | Normal model calls |
|:--|:--|
| 🥊 Debate | `2 × (R + opening) + (judge ? R + 1 : 0)` |
| 🏆 Tournament | `Σ(n + 1)` for n = 2…k |
| 🧊 Grill | `R × (2G + 1)` |
| 📋 Census | `passes × (2m + 2)` |
| ✅ Crosscheck | `2m + 4 + e` |
| 📊 Survey | `3m + 2` new, `2m + 2` reusing answers |
| 🔬 Probe | `3m/2 + 1` (m even) |
| 🔨 Forge | `2m + 3` |
| 🔮 Forecast | `2m + 2` |
| ⚖️ Decide | `2m + 2 given options; 3m + 3 generated` |
| 🤝 Negotiate | `2m - P + 2PR + 2 maximum` |
| 💣 Blow It Up | `2m + 1` |
| Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again | `2Nm + 1` (N=1–5 attack rounds per half, default 3) |
| 📖 Readback | `R(m + 2) maximum` |
| 🔍 Trace | `2m + 2 maximum` |
| 🐛 Debug | `(R + 1)(m + 1) + 1 maximum` |
| 🏅 Rank | `m + 1` |
| 🎛️ Tune | `m + 13G + 15 maximum` |
| 🍑 Bass Ackwards PRD | `4m + 4; one extra for human notes` |

**4. What it ends with**

| Mode | Ends with |
|:--|:--|
| 🥊 Debate | Report, plus a verdict when a judge was asked for |
| 🏆 Tournament | Champion and placings |
| 🧊 Grill | Final plan and Q&A appendix |
| 📋 Census | Census report for each pass |
| ✅ Crosscheck | Coverage ledger and bounded-stop status |
| 📊 Survey | Claim map by band |
| 🔬 Probe | Decision tree and prediction matrix |
| 🔨 Forge | Winning original or fusion |
| 🔮 Forecast | Pooled probability, spread and cruxes |
| ⚖️ Decide | App-computed totals and sensitivity |
| 🤝 Negotiate | Strategy and hypothetical table playbook |
| 💣 Blow It Up | Ranked surviving findings |
| Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again | Ranked failure reasons, member and round counts, full revision and saved report |
| 📖 Readback | Revised spec and open ambiguities |
| 🔍 Trace | Cited brief and source ledger |
| 🐛 Debug | Evidence differential and patch advice when justified |
| 🏅 Rank | Bradley–Terry order and cycle audit |
| 🎛️ Tune | Held-out winner, diff and reusable suite |
| 🍑 Bass Ackwards PRD | Saved dependency-ordered PRD |

**Key:** m = members in the contest, G = grillers, R = rounds, k = entrants, e = 1 when crosscheck must first extract a goal (no `--` goal given), otherwise 0. "Blind" means members or a judge get anonymised material. For Tune, G means generations; for Readback and Debug, R is the loop limit. Negotiate uses P = min(3, floor(m/2)).

> 💡 **Rule of thumb:** no blind steps means the members see each other's words. Blind steps mean nobody can tell who said what.

</details>

### 🥊 Debate

💸 **~$2.81** historical `@claude @openai` measurement (10 rounds, judged) · 👥 exactly 2 debaters · 🧱 no blind steps

#### 🎯 What it's for
![Squad v0.5.0 on the offline fixture: /set ROUNDS 3, then a judged debate runs three rounds and ends on the verdict card.](docs/media/debate.gif)

_Recorded 2026-11-29 on **v0.5.0** against the **offline fixture**: synthetic answers and canned judge scores, no network, no key, no spend, real time with no cuts ([`docs/demo/debate.tape`](docs/demo/debate.tape))._

> 🏁 **Result, in text:** `/set ROUNDS 3`, then `@member0 @member1 $debate Compare designs @judge`. Three rounds, tally **7 to 7** each round (**21 to 21**), weighted score **5.00 to 5.00**, so the fixture's tie-break names `@member0` the winner. The verdict card shows the winner's line, weighted scores, the decision and what to steal from the loser. These numbers are fixture output, not a model's judgement; real measured results are in [docs/costs.md](docs/costs.md). 🔍 [Clip, full size](docs/media/debate.gif)

Two members argue a question in turns. Add `@judge` to score each round and get a final verdict.

#### ▶️ How to start
```text
@grok @gemini $debate Compare these two approaches @judge
@grok @gemini $debate
```
- 🥊 A direct debate needs **exactly two** recipients. Anything else is refused.
- With `@all` or three or more named members plus a question, Squad runs a **question-first pick** first. Each member answers, then you send only `@nick @nick` to choose the two debaters.
- ⚖️ `@judge` asks for judging.

<details>
<summary><b>🥊 Debate in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens
1. **Opening round (round 0):** both debaters answer the question. This happens when no solutions were picked.
2. **Rounds 1 to R:** each debater takes a turn. The final round uses the final-turn word limit. `ROUNDS` defaults to **10** and can be 1 to 20.
3. **If judged:** after each round the judge scores it, then a final judge gives the verdict.
4. **Report.**

Debate has no blind-judging or anonymising step in its script, so the blind-step rules in the sections below don't apply to it.

##### 🔢 Calls and cost

| Item | Formula | Example: direct debate, 10 rounds, judged |
|---|---|---|
| Planned calls | `2 × (R + opening) + (judge ? R + 1 : 0)` | **33** |
| Reserved attempts | `4 × (R + opening) + (judge ? 2R + 3 : 0)` | **67** |
| Judge-only rerun (`/judge [debateId]`) | 1 planned call | 3 reserved attempts |

- 🥊 A debate turn gets 2 attempts, then the turn is **forfeited**.
- ⚖️ A round judge gets 2 attempts, then the round is **unscored**.
- ⚖️ A final judge gets 3 attempts, including one repair.

##### 🏁 How it ends
The debate reports after the last turn, or after the final verdict when judged. `/judge [debateId]` reruns only the judge on a finished debate. The earlier terminal state is kept so the rerun can roll back.

##### 🛑 Stop
`/stop` ends the debate. Stopping cancels queued and running work for it and releases the room's claim. `/stop @nick` applies only if that nick is one of the debaters.

##### 📄 Report and export
The report has the setup, every turn (including forfeits), the per-round scores, and the verdict.

```text
/export debate [id]
```

</details>

### 🏆 Tournament

💸 **~$1.75** measured · 👥 3 or more entrants · 🧱 blind judge

#### 🎯 What it's for
![Squad v0.5.0 on the offline fixture: six entrants answer, a blind judge eliminates one each round, and the pinned bar names the champion.](docs/media/tournament.gif)

_Recorded 2026-11-29 on **v0.5.0** against the **offline fixture**: six entrants (`member0` to `member5`), synthetic answers and canned judge scores, no network, no key, no spend, real time with no cuts ([`docs/demo/tournament.tape`](docs/demo/tournament.tape)). The earlier live v0.1.0 recording was replaced; [docs/demo.md](docs/demo.md) indexes every recording._

> 🏁 **Result, in text:** blind judging eliminates one entrant per round, and the fixture ends with **Champion `@member4`** in this take. The pinned bar reads `tournament · Complete · Champion: @member4` with `/save`, `/export` and `F7` actions. The champion is fixture output (it can differ between takes), not a model ranking. 🔍 [View the clip full size](docs/media/tournament.gif)

A knockout. Entrants answer, a blind judge ranks them, and the lowest-ranked entrant goes out each round until one champion remains.

#### ▶️ How to start
```text
@all $tournament Design a useful CLI
@grok @gemini @claude $tournament Design a useful CLI
```
- At least **three** entrants, and a prompt is required.
- There is **no pick step**.

<details>
<summary><b>⚙️ Mechanics: frozen history, retries, budgets, size limits and overrides</b></summary>

A tournament freezes the ordinary room history available when you submit its
brief. Earlier replies can finish in the room while entrants wait, and stay in
the transcript. They do not enlarge the quoted tournament input.

Every round repeats the original question and the entrant's own feedback before
asking for a complete revised answer. Tournament entries can use up to 8,192
visible output tokens, limited by the model; the task states its actual word
bound and follows your requested depth. This larger allowance is included in
cost previews and reservations. An acknowledgement or a sharply shortened
promise to answer later gets one reminder within the existing two-attempt
allowance. Repeated non-answers and answers cut off by the output limit are
labelled. A reminder has its own deadline and budget check; both calls count
against spend. If the reminder is refused or fails, the original answer remains
labelled “Did not answer”. The room summary and saved report preserve the winner's
accepted answer and label.

If a model cannot fit the planned requests, the decision names each affected
model and step with its context, required bound and excess. It offers a smaller
roster or shorter plans only when that choice passes context and budget checks.
Choosing one opens a fresh cost confirmation. You can also choose different
models or cancel and keep the draft. Context bounds use UTF-8 bytes as a safe
token overestimate; they are not tokenizer counts. A normal English answer will
often be much smaller than this worst case.

Accepted plans have a serialized-text allowance of four bytes per visible
output token, including anonymization; critiques have a 1,024-byte allowance.
An oversized plan is labelled as a non-answer and its usage remains charged.
An oversized critique must be repaired. CLI JSON and MCP refusals include the
same recovery choices without prompting. For a smaller allowance, use
`squad send --tournament-entry-tokens 4096 '@all $tournament Your brief'`
or MCP `start_tournament` with `entry_tokens: 4096`.

Tournament entries and reminders get five to ten minutes of generation time,
scaled to their output allowance: 4,096 tokens get five minutes, 6,144 get seven
minutes thirty seconds, and 8,192 get ten minutes. Actual rate-limit cooldowns
can add at most three minutes per attempt; leases keep renewing during waits.
A cooldown that exceeds the remaining bounded deadline fails promptly. Forfeits
explain the cause in plain words and say what happens next. An exhausted entrant
is marked out of the round immediately, while the tournament waits for other
entries. Detailed provider errors remain in F7 and saved reports.
Before visible output, contest calls use their own deadline rather than a fixed
90-second first-token limit. Every nonempty stream chunk, including private
reasoning and provider keep-alives, resets the 30-second inactivity limit.
A connection that sends no stream bytes gets 90 seconds; ordinary chat from a
catalog reasoning model gets 180 seconds of initial silence and up to its
five-minute reply deadline for visible output. Other ordinary replies get
90 seconds of initial silence; active thinking can use the reply deadline.
The waiting footer shows elapsed time and each model's allowance in plain words;
F1 and F7 show the complete enforced limits. An inactivity warning appears when
half the allowance has passed and clears when provider activity resumes.
A timeout retry announces the cause before starting another paid attempt.

</details>

#### Peer jury

![Real bylines connect Claude’s durable queue and Gemini’s memory queue to blind peer scores, an elimination, and the champion’s next actions. Each entry shows two telling bullets; final action rows share one text scale. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/hero.gif)

Real bylines connect Claude’s durable queue and Gemini’s memory queue to blind peer scores, an elimination, and the champion’s next actions. Each entry shows two telling bullets; final action rows share one text scale. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.


Use `@all $tournament <brief> @peers` to have every original entrant vote in
every round, including eliminated entrants. Each voter sees shuffled blind
entries excluding its own. Valid ballots score each entry 1–10 and provide
critiques; survivors receive all critiques anonymously before revising.

The round uses the mean with at least five actual voters, otherwise the median.
Each entry needs half its eligible voters (rounded up, minimum two). Missing
quorum invokes the single judge for that round. Last-place ties use lower
median, then more last-place votes, then the judge; if the judge fails, previous
round score and finally later roster order decide. Exports identify these rules
and retain every ballot and failure, name missing voters by round, and preserve
complete entries, including headings and code, in the saved result. Peer voting costs one call per original
entrant per round; the preview reserves retries and possible judge calls.
Omit `@peers` to keep the existing single-judge behavior.

<details>
<summary><b>🏆 Tournament in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens
1. **Round 1:** every entrant answers in parallel. You see every answer. Entrants only ever see the setup prompt and their own results.
2. **Blind judging:** the judge gets the prompt and the answers under anonymous labels (A, B, C, …). The labels are shuffled each round. Nicks, model names and personas are replaced with `[redacted]`. The judge runs at high reasoning effort.
3. **Ranking:** the judge must rank **every** label exactly once, with an integer score from 1 to 10 and a one-line critique for each.
4. **Forfeits:** an entrant with no usable answer is recorded as a **forfeit**. Forfeits are ranked below every answering entrant, so they are eliminated first.
5. **Elimination:** the last-ranked entrant is eliminated. Each entrant's own result (rank, score, critique, and whether it survived) goes only to that entrant and to you.
6. **Next round:** survivors answer again, with their own previous result in their history.
7. **Invalid verdict:** if the judge's ranking is invalid after its attempts, the round is **replayed once**. If the replay also fails, the tournament fails with `JUDGE_INVALID_VERDICT`.

##### 🔢 Calls and cost
With **k** entrants there are **k − 1** rounds.

| Item | Formula | 3 entrants | 6 entrants |
|---|---|---|---|
| Normal calls | `Σ(n + 1)` for n = 2…k (answers plus one judge per round) | **7** | **25** (20 answers + 5 judgings) |
| Reserved attempts | `Σ 2(2n + 3)` for n = 2…k (room for one replay of every round) | **32** | **110** |

- Entrants get **2 attempts** per round.
- ⚖️ The judge gets **3 attempts**, including one repair.
- The estimate includes the one replay per round.

##### 🏁 How it ends
When one survivor is left, that entrant is the **champion**. Their trophy count goes up by one, and no wins or losses change. The placings list puts the champion first and then the eliminated entrants in reverse order of elimination. Each placed entrant receives the final placings.

##### 🛑 Stop
`/stop` stops the whole tournament. `/stop @nick` applies only while that nick is still a survivor.

##### 📄 Report and export
The export has the setup (prompt, entrants, judge model, rounds), each answer, each accepted ranking with scores and critiques, each elimination with its placing, and the champion with the trophy count.

```text
/export tournament [id]
```

</details>

### 🧊 Grill

💸 **~$0.93** measured · 👥 a leader plus grillers · 🧱 shared floor

#### 🎯 What it's for
![Grill: three members answer, one is picked as leader, the other two question the leader, and the plan is rebuilt into a final plan with a question-and-answer appendix.](docs/media/grill.gif)

_Time cuts: model waits are sped up and each cut is labelled on screen. Recorded on 2026-11-25 with the v0.1.0 release binary on low-cost models (not re-recorded for v0.2.0); the complete recordings are described in [docs/demo.md](docs/demo.md)._

> 🏁 **Result, in text:** the clip ends on a five-step **FINAL PLAN** for a database migration, with a collapsed question-and-answer appendix. 🔍 [View the clip full size](docs/media/grill.gif)

Stress-test a plan. Grillers question the leader, the leader answers and revises, and the plan is rebuilt after every round.

#### ▶️ How to start
```text
@grok $grill
@grok @claude @gemini $grill
@grok $grill Focus on the rollout risks
@all $grill Design a backup plan
```
- 🧪 **`@leader $grill`** uses the leader's **latest reply** as the first plan. Every other roster member becomes a griller. If the leader hasn't replied yet, Squad refuses with "No plan to grill".
- **`@leader @g1 @g2 $grill`** limits the grillers to the names you list.
- **`@all`** or two or more named members plus text starts with answer collection. Then you pick one leader by sending only `@nick`.
- ⚖️ Judges are not allowed in a grill (`@judge` is refused).

<details>
<summary><b>🧊 Grill in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens (shared floor)
Each round has these steps. `GRILL_ROUNDS` defaults to **2** and can be 1 to 10.

1. **Griller turn:** the griller asks **one to three questions** (200 words total at most), or replies with exactly `PASS`. Each question carries an angle (cost, failure modes, security, scale, edge cases, hidden assumptions, user experience, or operations). A question can't repeat an earlier one.
2. **Leader answer:** for each question, the leader gives an answer and the concrete plan changes it implies.
3. **Next griller:** the same cycle runs for each griller in order.
4. **Rebuild:** after every griller has had a turn, the leader rebuilds the full plan. Each rebuild creates a new **plan version**. The griller order rotates by one for the next round.

**Who sees what:** the leader and every griller see every question, answer, pass and plan version on the shared floor. Members outside the grill see none of it.

**Plan versions:** version 1 is the starting plan, and each rebuild adds one.

**PASS:** a voluntary pass. If every griller passes in one round, with no questions asked, the grill completes early with reason `survived`.

**Failure handling:**
- 🚨 If a griller **fails or times out**, Squad records an automatic pass. This is **not** a voluntary PASS, so it doesn't count toward `survived`, and the round carries on.
- 🚨 If the **leader fails** while answering or rebuilding, the grill fails with `leader_failed`.

##### 🔢 Calls and cost
Normal calls are **`R × (2G + 1)`**: each griller asks once per round, the leader answers once per griller, and the leader rebuilds once. For example, 5 grillers and 2 rounds give **22** calls.

Each planned call reserves **twice** its own bounded cost (two attempts, each priced from the shared floor it can see at that point). Each member call gets 2 attempts, with the second issued by Squad, and a 180-second deadline.

##### 🏁 How it ends
- After the last round's rebuild, the grill completes with reason `rounds_complete`.
- Other end reasons: `survived` (an all-pass round), `grillers_exhausted` (the final round ended with no questions and not everyone passed), `stopped`, and `leader_failed`.

##### 🛑 Stop
`/stop` stops the grill with reason `stopped`. If you stop it during preflight, it is cancelled before any money is reserved. `/stop @nick` applies only if that nick is a participant.

##### 📄 Report and export
The grill has no judge and no winner. The result is the **final plan** and an **appendix**: every question with its answer and plan changes, with missing answers left as missing. The export also has every plan version, every pass, and the round structure.

```text
/export grill [id]
```

</details>

### 📋 Census

💸 **~$2.33** measured (2 passes) · 👥 3 to 12 members · 🧱 blind

#### 🎯 What it's for
![Census on the v0.2.0 release binary: the six default members hunt a deploy plan for omissions in one pass, rate them blind, and the report ends on the discovery curve and the estimate of what is still unfound.](docs/media/census.gif)

_Time cuts: model waits are sped up and each cut is labelled on screen. Recorded live with the v0.2.0 release binary on the default six-model roster, one pass; the complete recording is in [`docs/media/full/census.gif`](docs/media/full/)._

> 🏁 **Result, in text:** one pass found **40 omissions**, **27** of them raised by only one member (singletons). Squad then suggests sending the singletons to `$grill`. 🔍 [View the clip full size](docs/media/census.gif)

Find omissions in a plan. Members hunt blind, the judge merges and the members rate anonymously, and the report estimates what's still unfound.

#### ▶️ How to start
```text
@all $census                 (quote one plan message first)
@all $census <plan text>     (paste the plan instead)
@grok $census                (plan = grok's latest reply; the whole roster takes part)
```
- Give **exactly one** plan source: quote one member reply or one grill plan version, paste the text, or name one member for their latest reply. Quoting and pasting together is refused.
- Needs **at least three** members, and at most 12.
- A single named member with no text uses the whole roster.

<details>
<summary><b>📋 Census in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens (each pass)
1. **Hunt (members, parallel):** each member gets the plan and **one lens**. It lists **up to 8** omissions, each with its consequence. Members never see other members' finds.
2. **Merge (judge):** duplicate finds are merged into a ledger of **up to 96** gaps. Each gap keeps every source find, exactly once, and the lenses behind it.
3. **Rate (members, parallel):** each member rates **every** ledger gap as `real`, `covered` (the rating must quote the plan exactly), or `trivial`. Members may also add **up to 8** new gaps.
4. **Finalise (judge):** the judge assigns each gap a disposition and a priority, and merges the additions. The judge **cannot overrule the majority** that the app computes.
5. **Report (app):** tallies, finder counts, dispositions and the estimate come from the app, not from the judge's prose.

**Lenses:** the six lenses are stakeholders, failure modes, dependencies and sequencing, hidden assumptions, external and legal factors, and the day after success. Each member gets one lens per pass from a random, persisted assignment, and the lens rotates each pass.

**Who sees what:**

| Step | Who gets it | What they don't get |
|---|---|---|
| Hunt | One member | Other members' finds |
| Merge | Judge | Who found each gap (finds carry only ids and lenses) |
| Rate | Each member | Lenses, sources, finder counts, or names |
| Finalise | Judge | Finder names and counts, and the missing list |

**Dispositions:** only accepted ballots vote, and missing ballots never vote.
- A majority of covered or trivial ballots drops the gap to **Covered** or **Trivial**.
- Without a majority, a gap is **Confirmed** only if everyone voted, and **Unresolved** otherwise.

**Finder counts:** the number of distinct members whose hunts produced the gap.

**Estimate:** Chao1 over the confirmed gaps.
- `f1` = gaps found by exactly one member (**singletons**).
- `f2` = gaps found by exactly two members.
- `U = f1² / (2 · f2)` when `f2 > 0`, otherwise `U = f1 · (f1 − 1) / 2`.

The report shows `f1`, `f2`, which formula branch was used, the unrounded `U`, and the input gap ids.

**Estimate range and caveat:** the report shows `Found {n}; estimated {lo} to {hi} still unfound.` with both numbers rounded to one decimal. The range is the Chao (1987) log-normal interval around `U`: with variance `f2·[½(f1/f2)² + (f1/f2)³ + ¼(f1/f2)⁴]` when `f2 > 0` (else `f1(f1−1)/2 + f1(2f1−1)²/4 − f1⁴/(4·Ŝ)`, `Ŝ` = found + `U`), `K = exp(1.96·√ln(1 + var/U²))`, `lo = U/K`, `hi = U·K`. It is a plausible range, not a statistical guarantee. `U = 0` gives `0.0 to 0.0`. With nothing confirmed it says `Nothing found yet.` The unrounded bounds, `f1`, `f2`, the branch and the input gaps are stored in the report and the export. Caveat on every report:

> Models share blind spots; the true number still unfound is at least this estimate.

**Patches between passes:** after every pass except the last, the census waits for you.
- `/continue` keeps the plan and runs the next pass.
- `/continue "replacement plan"` **patches** the plan. The plan version goes up by one, and the next pass uses it. A replacement longer than the original plan is re-priced and may need confirmation.
- Quote a plan message and send `/continue` to use that message as the patch.
- `/stop` releases the census's claim on the room.

**Discovery curve:** one row per pass, with the plan version, new confirmed gaps, cumulative confirmed gaps, and singletons. A gap repeated across passes counts once.

**Singleton hint:** a confirmed gap found by exactly one member is tagged `Singleton: the other members missed this gap.` The report then suggests sending singletons to `$grill`.

**Quiet condition:** `Census is quiet. Good place to stop.` appears only when the upper bound is below 2, the pass found no new confirmed gap, every required member took part, and no rating evidence is unresolved.

**Failures:**
- 🚨 No hunts at all fails the census with `no_hunts`.
- 🚨 No ratings at all fails it with `no_ratings`.
- ⚖️ A judge that runs out of attempts fails it with `judge_attempts_exhausted`.
- A member that exhausts its attempts is skipped for that step, and the report lists it as `Missing: @nick · census.hunt`.

##### 🔢 Calls and cost
Normal calls are **`passes × (2m + 2)`**. Reserved attempts are **`passes × (4m + 6)`**.

With 6 members and 2 passes: **28** normal calls and **60** reserved attempts. Members get 2 attempts at 180 seconds each. The judge gets 3 attempts at 300 seconds each, and runs at medium effort.

##### 🏁 How it ends
After the last pass the census reports and completes with reason `Pass limit reached`.

##### 🛑 Stop
`/stop` stops the census (reason `stopped`). `/stop @nick` applies only if that nick is a participant. Stopping while the census is waiting for a patch also releases the room's claim.

##### 📄 Report and export
Each pass shows the plan and its sources, each hunt with its lens and count, the anonymous ledger, each rating, the dispositions with finder counts and priorities, citations, the missing list, the Chao1 provenance, the discovery curve, and the singleton hint. The export includes finder names. The TUI can collapse them.

```text
/export census [id]
```

</details>

### ✅ Crosscheck

💸 **~$2.53** measured · 👥 3 or more members · 🧱 blind

#### 🎯 What it's for
![Crosscheck: three members build a plan-blind inventory, review each cell, two auditors sample closures, and the report shows the coverage ledger and the bounded-stop caveat.](docs/media/crosscheck.gif)

_Time cuts: model waits are sped up and each cut is labelled on screen. Recorded on 2026-11-25 with the v0.1.0 release binary on low-cost models (not re-recorded for v0.2.0); the complete recordings are described in [docs/demo.md](docs/demo.md)._

> 🏁 **Result, in text:** the report prints its stop rule: every retained cell has evidence, a justified exclusion or explicit human acceptance, and *bounded coverage is not proof of completeness*. 🔍 [View the clip full size](docs/media/crosscheck.gif)

Test how well a plan covers its obligations. A plan-blind inventory defines what should be covered, reviewers check each cross-cutting cell against the plan, and auditors look for false closures.

#### ▶️ How to start
```text
@all $crosscheck Plan text
--
Goal and constraints
```

Or quote the plan message and write the goal after the command:
```text
@all $crosscheck Goal: launch the product reliably. Constraints: one operator.
```

- The plan comes from **one quoted** member reply or grill plan, from **pasted text** before `--`, or from **`@nick`** (that member's latest reply).
- The goal comes from the text after `--`, or from the message body when you quote the plan. The parser stores the goal as one field.
- ⚖️ If you give **no goal**, Squad first extracts one from the plan with one extra judge call.
- At least **three** members.

<details>
<summary><b>✅ Crosscheck in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens
1. **Extraction (only with no goal):** the judge extracts a goal and constraints from the plan.
2. **Inventory (members, parallel):** each member gets the goal, constraints and **one lens** (stakeholders, phases, dependencies, failure states, operating conditions, or decision rights). It lists **exactly three** items. Members **do not see the plan** or other inventories.
3. **Normalise (judge):** items are merged into normalised items. Each source is used once, within its own lens. Candidate keys are ordered by priority.
4. **Grid (app):** every normalised item becomes a **single-item cell**. Every pair of items from **two different lenses** becomes a **cross-lens cell**. The grid keeps **up to 200** cells in priority order. Anything beyond that is listed as a cap omission.
5. **Assignment (app):** each cell goes to a reviewer who **did not contribute** any of its items. That is the **no-self-review** rule. Cells are spread across the least-loaded eligible reviewers.
6. **Review (members, parallel):** each reviewer gets the plan and its cells' items. For each cell the reviewer answers one of three ways:
   - `covered`, which must quote the plan exactly. The word "probably" is refused.
   - `inapplicable`, with a reason.
   - `gap`, with a proposed fix.
7. **Audit (two fresh auditors):** two randomly chosen auditors each get the plan, the grid, and **up to five** sampled closures from other reviewers, with no reviewer identities. Each returns an `upheld` or `challenged` verdict on each sampled closure, plus **one** proposed missed case.
8. **Ruling (judge):** the judge resolves every cell, decides each audit addition as `Added`, `Merged` or `Rejected`, and lists residual risks.
9. **Report.**

**Who sees what:**

| Step | Sees | Doesn't see |
|---|---|---|
| Inventory | Goal, constraints, one lens | The plan, other inventories |
| Review | The plan, its own cells' items | Who contributed each item |
| Audit | The plan, the grid's cell items, sampled reviews | Reviewer identities |
| Ruling | The plan, the grid, every review and audit | Nothing (judge only) |

##### 🔢 Calls and cost
Normal calls are **`2m + 4 + e`**: m inventories, one normalise, m reviews, two audits, one ruling, plus one extraction when there's no goal. Reserved attempts are **`4m + 10 + 3e`**.

With 6 members: **16** calls with a goal, or **17** with extraction. Reserved attempts are **44**, or **47** with extraction.

Members get 2 attempts. The judge gets 3 attempts, including one repair.

##### 🤝 Human risk acceptance
Once a crosscheck is **COMPLETE**, you can accept open cells and residual risks yourself:

```text
/accept <cellId…> -- <reason>
```

- Residual risks go in the same id list as cells.
- The reason is required.
- It is refused unless the crosscheck is COMPLETE and neither the plan nor the grid has changed since.
- Each acceptance is recorded in the ledger with your reason and is bound to the plan, grid and state versions.
- Accepting a cell or risk closes it, and the bounded-stop status is recomputed.

##### 🛑 Bounded stop
`bounded_stop` is **true** only when **all** of these hold:
- 🚨 both auditors finished, and none failed;
- every challenged closure and every audit-added cell is closed;
- every ledger cell is closed, either by acceptance or by a ruling or review that isn't a gap;
- every residual risk is accepted;
- every member produced an inventory.

> ⚠️ **COMPLETE is not proof of completeness.** It means the script finished. The report says so in plain text. Cells beyond the 200-cell cap are not reviewed, and missed cases that don't fit in the grid become residual risks.

`/stop` ends the crosscheck with reason `stopped`. A stopped crosscheck can't be accepted, because acceptance needs COMPLETE.

##### 📄 Report and export
The export has the setup (plan and goal), the inventories, the normalised items, the grid with reviewers, every review, every audit, the ruling, every acceptance, the coverage ledger, the residual risks, missing inventories, failed reviewers and auditors, cap omissions, a clean-audit flag, and the bounded-stop flag.

```text
/export crosscheck [id]
```

</details>

### 📊 Survey

💸 **~$1.61** measured · 👥 1 to 12 members · 🧱 blind votes

![Survey on the default six models, followed by the same run's offline claim-map export and limitations.](docs/media/survey.gif)

[Recording details and time cuts](docs/demo.md#survey-and-probe-follow-up-2026-11-26-v012). On v0.1.2 the survey card stayed on “awaiting ruling” (fixed in v0.2.2); the labelled export continuation shows the completed report.

> 🏁 **Result, in text:** the exported claim map opens with a **Consensus** band of four claims, each voted **6 to 0**, for example that silent note loss breaks a notes app's core trust promise. 🔍 [View the clip full size](docs/media/survey.gif)

#### 🎯 What it's for
Find what a group agrees on, what it doesn't, and what would settle the disagreements.

#### ▶️ How to start
```text
@all $survey What should this product's first release include, and what should wait?
@all $survey
```
- **With a question**, every named member answers it fresh.
- **With no question**, Squad reuses the room's most recent multi-member question that got replies. It keeps the replies from the members you named, and makes **no new answer calls**. If there are no such replies, you get `No parallel answers are available for $survey. Add a question after $survey.`
- Between **one and 12** members.

<details>
<summary><b>📊 Survey in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens
1. **Collect (only with a question):** members answer independently and in parallel.
2. **Extract (judge):** up to **25** neutral, atomic claims. Each claim is linked to the answers it came from, and duplicates are dropped.
3. **Vote (members, parallel):** each member votes `AGREE`, `DISAGREE` or `UNSURE` on **every** claim, with a one-line reason and a **confidence from 1 to 5**. Members see the claims only, never each other's votes.
4. **Select (app):** the **five** most evenly split claims go to revoting. Claims with decisive votes come first. Among them, the most balanced wins, with ties broken by the number of decisive votes.
5. **Revote (members, parallel):** members see the selected claims with **anonymous reasons** from both sides. There are no names, answers or vote counts. Each member votes again and must say what evidence would change its mind.
6. **Report (judge):** the judge sorts claims into bands and writes a settling question for each contested claim, plus a limitations note. Tallies and bands come from the app.

##### 🗂️ The five report bands

| Band | Meaning (with 6 members) |
|---|---|
| ✅ **Consensus** | Everyone agrees, or all but one, with nobody unsure or missing |
| ⚔️ **Contested** | Some agree and some disagree. The report gives a **settling question**. |
| 💡 **Lone insights** | Raised by one answerer, and every other member agrees |
| 🗯️ **Lone dissents** | Exactly one member disagrees |
| 🚩 **Rejected outliers** | Raised by one or two answerers, and everyone else disagrees. Marked "likely errors, verify". |

A claim can sit in several bands. A claim in no band is marked **unresolved**.

##### 🎚️ Uncertainty
- 📤 Every vote carries a **confidence from 1 to 5**, which the export shows.
- The report ends with a **limitations** note.
- Unresolved claims show where the group didn't settle.

##### 🩹 Revotes and DEGRADED status
- A member who misses a revote keeps its **first ballot** for that claim. That member is listed under "Not re-voted (retained first ballot)".
- The report summary reads **`COMPLETE · all required survey participation accepted`**, or **`DEGRADED · missing answers: …; missing first votes: …; missing revotes (first ballot retained when available): …`**.
- A **DEGRADED** survey still produces a report. Read its bands with care.
- 🚨 A survey **fails** (rather than degrades) when no usable answers come back during collection, or when the extraction or report judge runs out of attempts.

##### 🔢 Calls and cost

| Path | Normal calls | Reserved attempts | With 6 members |
|---|---|---|---|
| New question | `3m + 2` | `6m + 6` | **20** calls, **42** attempts |
| Reuse answers | `2m + 2` | `4m + 6` | **14** calls, **30** attempts |

Members get 2 attempts. The judge gets 3 attempts, including one repair.

##### 🏁 How it ends
The survey completes with the report and its participation summary, which is either COMPLETE or DEGRADED.

##### 🛑 Stop
`/stop` stops the survey with reason `Stopped`.

##### 📄 Report and export
The export has the question and its source (new or existing answers), each answer, the extracted claims with their origins, each first and second ballot (votes, confidence, reasons, and change evidence), the selected claims with anonymous reasons, the claim map by band with first and final tallies, the switches, the members who didn't revote, and the limitations note.

```text
/export survey [id]
```

</details>

### 🔬 Probe

💸 **~$0.91** measured · 👥 4 or more members · 🧱 blind

![Probe on the default six models, with the decision tree and offline prediction-matrix export.](docs/media/probe.gif)

[Recording details, spend and caveats](docs/demo.md#survey-and-probe-follow-up-2026-11-26-v012).

> 🏁 **Result, in text:** a decision tree of cheap checks and a prediction matrix, exported offline from the same run with no new model calls. 🔍 [View the clip full size](docs/media/probe.gif)

#### 🎯 What it's for
Turn a symptom into a short list of **cheap checks** that separate the possible explanations. Squad proposes the checks. **You run them yourself.** Nothing is executed.

#### ▶️ How to start
```text
@all $probe Requests stall; inspect logs.
```
- The brief is required. It is the text after `$probe`.
- At least **four** members.
- With an **odd** count, the **last member in addressing order** sits out. The warning reads `@X sits out to keep equal groups`.
- Every check may use only the resources you put in the brief.

<details>
<summary><b>🔬 Probe in full: steps, who sees what, calls, cost, failures, export</b></summary>

##### 🔄 What happens
1. **Role split:** a random shuffle (not roster order) splits the members. The first half are **explainers**, and the second half are **checkers**. The split is shown to you.
2. **Propose (blind):** each explainer proposes **one explanation** with its key assumption. Each checker proposes **one check**: what to measure, at least two outcomes, an effort estimate, and at least one safety note. Proposals are mutually invisible.
3. **Predict (committed):** each explainer gets **its own explanation** and **all the checks**, with outcomes renamed `outcome1`, `outcome2`, and so on. For every check it commits either an expected observation with the matching outcomes, or a statement that it cannot predict. Explainers never see other explanations or predictions.
4. **Report (judge):** the judge gets the **locked prediction matrix**. It **cannot change** any prediction. It drops checks that don't separate the explanations, orders the rest by effort and usefulness, builds a **decision tree**, and lists explanations no check can separate.

**Who sees what:**

| Stage | Explainer sees | Checker sees | Judge sees |
|---|---|---|---|
| Propose | The brief | The brief | Nothing yet |
| Predict | Its own explanation and all checks | Nothing | Nothing yet |
| Report | Nothing | Nothing | The locked matrix, the explanations and the checks |

**Decision tree:** each check node names what to measure and has one branch per outcome. Each check node also has an **unexpected** branch, which reopens the brief. Each leaf lists the explanations still possible, the next action, and whether to reassess.

**Unresolved explanations:** explanations that no check separates are listed as inseparable. They are shown together, and none is declared true.

**Skipped members:** a member that runs out of attempts is skipped and recorded. An explainer that skips its predictions leaves a **missing row** with no evidence. If there are no usable explanations or no usable checks, the probe fails with `Insufficient usable explanations or checks`.

##### 🔢 Calls and cost
Normal calls are **`3m/2 + 1`**, where m is the number of members after any sit-out. These are m proposals, m/2 predictions, and one report. Reserved attempts are **`3m + 3`**.

With 6 members: **10** calls and **21** attempts. With 5 addressed members, 4 take part: **7** calls and **15** attempts.

Members get 2 attempts. The judge gets 3 attempts, including one repair.

##### 🏁 How it ends
The probe completes with the report. The report says plainly that **no explanation is declared true** and **no check has been executed**.

##### 🛑 Stop
`/stop` stops the probe with reason `Stopped`.

##### 📄 Report and export
The export has the brief, the explainers and checkers, any sit-out, every explanation, every check with its measurement and outcomes, the locked predictions and missing rows, the decision tree, the dropped checks with reasons, the inseparable groups, the limitations, and the disclaimer.

```text
/export probe [id]
```

</details>

### 🧩 When something fails

Every new-mode report says which members were skipped. Here is what happens when things go wrong.

- 🥊 **Debate**
  - A member fails or times out: Turn forfeited after 2 attempts
  - A judge fails: Round judge unscored after 2 attempts. Final judge gets 3 attempts.
  - Contest result: Continues to the report
- 🏆 **Tournament**
  - A member fails or times out: Entrant forfeited, ranked last, eliminated first
  - A judge fails: Round replayed once. Then fails with `JUDGE_INVALID_VERDICT`.
  - Contest result: Continues, or fails
- **Grill**
  - A member fails or times out: Griller: automatic pass (not a voluntary PASS). Leader: fails with `leader_failed`.
  - A judge fails: No judge
  - Contest result: Continues, or fails
- **Census**
  - A member fails or times out: Step skipped and listed as `Missing`
  - A judge fails: Fails with `judge_attempts_exhausted`
  - Contest result: Continues, or fails
- **Crosscheck**
  - A member fails or times out: Failed inventory, reviewer or auditor is listed. Bounded stop stays false.
  - A judge fails: Fails
  - Contest result: Reports as COMPLETE, but not bounded
- **Survey**
  - A member fails or times out: Missing answer, vote or revote makes it DEGRADED
  - A judge fails: Fails
  - Contest result: DEGRADED or fails
- **Probe**
  - A member fails or times out: Skipped, and its prediction row is missing
  - A judge fails: Report judge gets 3 attempts including one repair, then fails with `JUDGE_INVALID_VERDICT`
  - Contest result: Continues, or fails if nothing usable is left

### 🧭 Recommended pipeline (human-directed v1)

<details>
<summary><b>🗺️ The pipeline as a diagram</b></summary>

```mermaid
flowchart TD
    G["🧊 $grill<br/>the written plan"] --> C["📋 $census<br/>the grilled plan"]
    C --> Pa["✍️ /continue<br/>patch confirmed gaps"]
    Pa --> X["✅ $crosscheck<br/>revised plan + goal"]
    X --> R["🤝 /accept<br/>risks on purpose"]
    R --> C2["📋 $census again"]
    C2 -.->|"until quiet (your call)"| Pa
```

</details>

<details>
<summary><b>The six steps in words</b></summary>

Squad is built for a human to steer. This is the pipeline we recommend:

```text
$grill → $census → patch → $crosscheck → $census … until quiet
```

1. **Grill the written plan.** `@leader $grill` makes the leader's latest reply the first plan. The rebuilt plan comes out at the end.
2. **Census the grilled plan.** Quote the grilled plan and send `@all $census`.
3. **Patch the confirmed gaps.** After a pass, send `/continue "revised plan"` to run the next pass on the patched plan.
4. **Crosscheck the revised plan.** Stop the census with `/stop` to release the room, then send `@all $crosscheck` with the revised plan and a goal.
5. **Accept risks on purpose.** Only once a crosscheck is COMPLETE, use `/accept` for the residual risks you choose to accept.
6. **Census again.** Run another census on the current plan, and keep patching and checking.

**Each contest runs on its own.** The one-active-contest rule applies, so stop the census before you start the crosscheck.

**Send singletons to `$grill`.** A census singleton is a gap only one member spotted. It is often worth a grill.

> ⚠️ **"Until quiet" is your judgement.** The quiet stop is not built into this release. Watch the discovery curve yourself. A pass that adds no new confirmed gap, with a small estimate, is a good place to stop. The shared model blind spots mean omissions can still slip through.

</details>

<details>
<summary><b>🔁 The shared engine, <code>CENSUS_PASSES</code> and judge effort</b></summary>

#### 🧱 Persistent `CENSUS_PASSES`

| Setting | Value |
|---|---|
| Range | 1 to 5 |
| Default | 2 |
| Change it in a message | `$CENSUS_PASSES=3` (a control message, no model calls) |
| Change it with a command | `/set CENSUS_PASSES 3` |
| Storage | Kept in the room, so it survives restart |
| Running census | Keeps the pass count it was started with |
| After `/clear` | Resets to the configured default |

**Optional seed:** `SQUAD_CENSUS_PASSES` sets the starting value. It must be an integer from 1 to 5, and the default is 2. It only seeds the value when the room has no stored value yet. It is **not** in `.env.example`.

Bad values are refused with `CENSUS_PASSES must be an integer from 1 to 5.` or, for the environment variable, `SQUAD_CENSUS_PASSES must be an integer from 1 to 5.`

##### 🧠 Judge effort in the new modes

Census, crosscheck, survey and probe set their own judge effort. Every judge call in these modes runs at **medium** reasoning effort with a **4,096-token** visible output ceiling, and `SQUAD_JUDGE_REASONING_EFFORT` does not change it. Member calls keep the normal member effort. In crosscheck, the 4,096-token ceiling applies only to judge calls that open a case.

#### 🔁 The shared engine

- 🧪 **One active contest per room.** A competing start is refused with `A {kind} is already running. Stop it before starting another.`
- **Admission:** every start goes through parsing, then preflight. Preflight estimates the cost and checks it against what's left of the **daily maximum**. If it doesn't fit, the contest is refused with `DAILY_MAX_REACHED`.
- 🥊 **Confirmation:** if the estimate is above the confirmation threshold (`SQUAD_DEBATE_CONFIRM_USD`), Squad asks you to confirm. Every preflight, for every mode, expires after **10 minutes**.
- **Scripts:** all modes are scripts over the same moves. Those moves are fan-outs to members in parallel, barriers that commit a report, judge moves, tallies, and the final report.
- 🧪 **Holds and fences:** participants are held for the contest. Stopping fences outstanding work, cancels it, and releases reservations for work that never started.
- 🗄️ **Recovery:** contest progress is stored in SQLite and recovers when you resume the session with `squad -r`.
- 🙈 **Blind text:** before anything blind is shown to a member or judge, every nick, configured or resolved model name, provider or family token, and persona is replaced with `[redacted]`.
- 🥊 **Build order:** debate, grill, census, crosscheck, tournament, survey, probe.

</details>

## 🆕 New modes in v0.2.0

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

> ✅ **Shipped in v0.2.0** (2026-11-27). Together with the seven modes above, Squad now has **nineteen** contest modes, including v0.8.0’s Negative Nancy. Every clip was recorded live with the default six-model roster on the v0.2.0 or v0.2.1 release binary (both released 2026-11-27; each caption says which). They are **not** fixture output and were not re-recorded for v0.5.0, so the screens differ from the current UI; costs are the measured per-run figures in [docs/costs.md](docs/costs.md). Each mode has its own guide in [docs/modes](docs/modes/).

Each mode has one GIF (25 s or less, 1.5 MB or less, every sped-up wait labelled `TIME CUT`), one starter command and its measured cost. All eleven clips are finished runs. `$tune` and `$blow_it_up` end with a labelled offline export, because the live room stays on "awaiting ruling" after those contests are already complete. Every clip except the first sits in a collapsible so the page loads lighter: open the ones you want.

- 🔨 **`$forge`**: One finished artifact that is better than any single draft.

  ![Drafts, blind ranking, two fusions and a blind verdict. Recorded on v0.2.1.](docs/media/forge.gif)

  Starter command: `@all $forge Write a launch announcement for our offline notes app`

  Result in the clip: `Fusion by @fable beat the best draft.` The finished launch announcement is shown in full.

  Measured: **~$0.44** on the default roster, 80 s ([guide](docs/modes/forge.md)). · 🔍 [clip full size](docs/media/forge.gif)

- 🔮 **`$forecast`**: A dated probability with spread, cruxes and signposts.

  <details>
  <summary>▶️ Watch the <code>$forecast</code> clip</summary>

  <img src="docs/media/forecast.gif" alt="The pooled probability, the spread of the room and what to watch. Recorded on v0.2.1." width="860" loading="lazy">

  </details>

  Starter command: `@all $forecast Will the project release version 1 by 2027-06-30?`

  Result in the clip: the last screen is the forecast report's tail. It lists the "Update if you see" signposts (each marked up or down, with a date), then "Shared assumptions" and "Weak evidence", including that all six forecasts rest on the same short status note.

  Measured: **~$0.47** on the default roster, 128 s ([guide](docs/modes/forecast.md)). · 🔍 [clip full size](docs/media/forecast.gif)

- ⚖️ **`$decide`**: A choice among two to four options on several criteria.

  <details>
  <summary>▶️ Watch the <code>$decide</code> clip</summary>

  <img src="docs/media/decide.gif" alt="A rubric the room proposes, scored cells, totals and flip points. Recorded on v0.2.0." width="860" loading="lazy">

  </details>

  Starter command: `@all $decide How should we reduce support response time with a fixed team?`

  Result in the clip: the last screen is the decision report's "Flip conditions" (what weight change would let `o3` overtake the current leader, computed by the app), then "Dissents", "Evidence gaps" and "Skipped members".

  Measured: **~$0.44** on the default roster, 94 s ([guide](docs/modes/decide.md)). · 🔍 [clip full size](docs/media/decide.gif)

- 🤝 **`$negotiate`**: Preparation and rehearsal for a negotiation.

  <details>
  <summary>▶️ Watch the <code>$negotiate</code> clip</summary>

  <img src="docs/media/negotiate.gif" alt="Interest maps and rehearsal tables against a hypothetical counterpart. Recorded on v0.2.0." width="860" loading="lazy">

  </details>

  Starter command: `@all $negotiate Ask for a paid trial with no exclusivity -- Buyer has a tight launch date`

  Result in the clip: the last screen lists questions to ask (some marked internal), then three rehearsal tables each marked "left on the table" (all three ended unfinished after one round, with no deal), and the assumptions the playbook depends on.

  Measured: **~$2.02** on the default roster, 377 s ([guide](docs/modes/negotiate.md)). · 🔍 [clip full size](docs/media/negotiate.gif)

- 💣 **`$blow_it_up`**: An adversarial attack on a plan, spec, prompt, config or diff.

  <details>
  <summary>▶️ Watch the <code>$blow_it_up</code> clip</summary>

  <img src="docs/media/v0.8.0/chain.gif" alt="Attack identifies a stale worker committing twice; the patch fences writes and closes the attributed risk; the saved PRD shows its title, Overview and Definition of done. The established story and timing remain, in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes." width="860" loading="lazy">

  Attack identifies a stale worker committing twice; the patch fences writes and closes the attributed risk; the saved PRD shows its title, Overview and Definition of done. The established story and timing remain, in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

  </details>


  Starter command: `@all $blow_it_up <paste a plan here>`

  The v0.8.0 offline-fixture chain above follows a stale-worker finding through its patch and saved PRD.

  Measured: **~$1.77** on the default roster, 197 s ([guide](docs/modes/blow_it_up.md)). · 🔍 [clip full size](docs/media/v0.8.0/chain.gif)

- 📖 **`$readback`**: A spec that reads the same to every reader.

  <details>
  <summary>▶️ Watch the <code>$readback</code> clip</summary>

  <img src="docs/media/readback.gif" alt="Divergent readings, the `READ IT BACK` pause and the rewritten spec. Recorded on v0.2.0." width="860" loading="lazy">

  </details>

  Starter command: `@all $readback The service retains records. The operator deletes backups.`

  Result in the clip: the room reads the two-sentence spec back as numbered questions (for example, "Is backup deletion restricted to the operator?"), each with competing readings and who held them. One question settles on `After: Records are kept forever.`; questions 3 to 6 read `Chosen meaning: OPEN` until you answer.

  Measured: **~$0.42** on the default roster, 44 s, plus your answer ([guide](docs/modes/readback.md)). · 🔍 [clip full size](docs/media/readback.gif)

- 🐛 **`$debug`**: A stubborn failure, narrowed by tests you actually run.

  <details>
  <summary>▶️ Watch the <code>$debug</code> clip</summary>

  <img src="docs/media/debug.gif" alt="A differential, a safe test to run and your `/answer`. Recorded on v0.2.0." width="860" loading="lazy">

  </details>

  Starter command: `@all $debug Requests time out after a deploy. Health checks pass. Rolling back fixes it.`

  Result in the clip: the report names `H1` as the leading hypothesis, with `H5` and `H7` still live, suggests one read-only test (diff the bad release against the rolled-back one on the request path), and ends `No patch: the evidence does not yet isolate a cause.` It lists its risks.

  Measured: **~$1.36** on the default roster, 451 s over two rounds ([guide](docs/modes/debug.md)). · 🔍 [clip full size](docs/media/debug.gif)

- 🔍 **`$trace`**: A brief where every claim is tied to a quoted source span.

  <details>
  <summary>▶️ Watch the <code>$trace</code> clip</summary>

  <img src="docs/media/trace.gif" alt="Numbered sources and checked claims behind each paragraph. Recorded on v0.2.0." width="860" loading="lazy">

  </details>

  Starter command (one `--` line before each source; Ctrl+J adds newlines):

  ```text
  @all $trace What is the retention period?
  --
  <source 1>
  --
  <source 2>
  ```

  Result in the clip: the claim-to-source ledger marks one claim `Supported` and another `Disputed`.

  Measured: **~$0.36** on the default roster, 72 s ([guide](docs/modes/trace.md)). · 🔍 [clip full size](docs/media/trace.gif)

- 🏅 **`$rank`**: An ordered list of your own items.

  <details>
  <summary>▶️ Watch the <code>$rank</code> clip</summary>

  <img src="docs/media/rank.gif" alt="Pair comparisons fitted into an order, with cycles and split pairs. Recorded on v0.2.0." width="860" loading="lazy">

  </details>

  Starter command (then one item per line):

  ```text
  @all $rank prioritize by customer impact relative to effort
  --
  <item 1>
  <item 2>
  <item 3>
  ```

  Result in the clip: `Fix intermittent data loss` ranks first, with a clear gap (87.9% implied win chance) over the next item.

  Measured: **~$0.16** on the default roster, 34 s ([guide](docs/modes/rank.md)). · 🔍 [clip full size](docs/media/rank.gif)

- 🎛️ **`$tune`**: A prompt that measurably behaves better, checked on cases its authors never saw.

  <details>
  <summary>▶️ Watch the <code>$tune</code> clip</summary>

  <img src="docs/media/tune.gif" alt="The room tuning a support prompt on hidden cases, then the offline export of the held-out result (this run kept the original). Recorded on v0.2.1." width="860" loading="lazy">

  </details>


  Starter command (the `--` goes on its own line, then the goal):

  ```text
  @all $tune Answer clearly and concisely.
  --
  <goal>
  ```

  Result in the clip: the labelled offline export reads `The original stands. The best variant did not hold up on unseen cases.` (reason `original_kept`), then lists the winning prompt `Answer clearly and concisely.`, an empty diff and the held-out scores per case.

  Measured: **~$0.55** on the default roster, 115 s ([guide](docs/modes/tune.md)). · 🔍 [clip full size](docs/media/tune.gif)

- 🍑 **`$bass_ackwards_prd`**: A PRD for a stated end result, derived backward from that result and saved as a file.

  <details>
  <summary>▶️ Watch the <code>$bass_ackwards_prd</code> clip</summary>

  <img src="docs/media/v0.8.0/chain.gif" alt="Attack identifies a stale worker committing twice; the patch fences writes and closes the attributed risk; the saved PRD shows its title, Overview and Definition of done. The established story and timing remain, in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes." width="860" loading="lazy">

  Attack identifies a stale worker committing twice; the patch fences writes and closes the attributed risk; the saved PRD shows its title, Overview and Definition of done. The established story and timing remain, in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

  </details>

  Starter command: `@all $bass_ackwards_prd a self-hosted status page for a small SaaS, live with alerts`

  The v0.8.0 offline-fixture chain above ends with the saved PRD, its Overview and Definition of done.

  Measured: **~$2.15** on the default roster, 411 s ([guide](docs/modes/bass_ackwards_prd.md)). · 🔍 [clip full size](docs/media/v0.8.0/chain.gif)

## 🎬 The room

A participants list on the left, the conversation on the right. Everything below is the shipped interface; tap the manual at the end for addressing rules, commands and keys.

### ⚡ Many models, one stream

<p align="center"><img src="docs/media/room-streaming.gif" alt="The Squad room: a fable reply, then a debate between claude and openai streaming round by round while the judge scores." width="900"></p>

<p align="center"><sub><i>Scripted rehearsal that ships with the repository (<a href="docs/demo/free/room.tape"><code>docs/demo/free/room.tape</code></a>); it makes no API calls. <b>Recorded 2026-11-25 from the scripted demo example, not from the v0.5.0 room</b>, so the chrome is older than the clips further down.</i></sub></p>

### ⌨️ Typeahead on `@`, `$` and `/`

<p align="center"><img src="docs/media/typeahead.gif" alt="Typing @ opens a member list, $ opens the contest modes and / opens the supported slash commands; Tab picks the highlighted entry." width="900"></p>

<p align="center"><sub><i>Scripted rehearsal (<a href="docs/demo/typeahead.tape"><code>docs/demo/typeahead.tape</code></a>); no API calls. Recorded before v0.3.0 (2026-11-26 or earlier); the live room now also has the <code>Ctrl+P</code> palette below.</i></sub></p>

- 🧪 **Opens automatically** after `@` (live roster), `$` (19 contest modes), or `/` at the start (supported slash commands).
- **`Tab` always opens suggestions**, including a starter menu in an empty draft, or matches for an unmarked word (`gro` → `@grok`, `deb` → `$debate`).
- **Accept** with `Tab` again, which inserts the selection and a space. `Up`/`Down` and `Shift+Tab` choose entries; `Esc` dismisses.
- **`Enter` inserts the selection only** after you picked one with `Tab` or the arrows, or while the word under the cursor is a partial prefix (`gro`). A fully typed command always sends.
- **After `Enter`** the box clears (`Up` recalls it), the status line shows the message is sending, and a rejected request puts your text back with the reason.
- **Still works:** `F6` switches message/composer focus, `Up`/`Down` (or `Alt+Up`/`Alt+Down`) recalls history, and `Ctrl+J` / `Alt+Enter` (or `Shift+Enter` with enhanced keyboards) inserts a newline.
- **Tips:** `SQUAD_TIPS=off` disables the idle TIP line; tips hide while typing or completing.

### 🧭 Command palette (`Ctrl+P`) and help search

<p align="center"><img src="docs/media/palette.gif" alt="Ctrl+P opens a command palette; typing save, export or repaint narrows it, each entry says whether it runs or inserts and which key it replays." width="900"></p>

<p align="center"><sub><i>Recorded 2026-11-29 on <b>v0.5.0</b> against the <b>offline fixture</b> (synthetic, no network, no key). <a href="docs/demo/palette.tape"><code>docs/demo/palette.tape</code></a>. In v0.5.0, typing a key name such as <code>Ctrl+L</code> did not find its entry (this clip shows searching by what it does, <code>repaint</code>); after the round-4 fixes the palette and help search also accept the key itself, as <code>Ctrl+L</code>, <code>C-l</code> or <code>ctrl l</code>.</i></sub></p>

<p align="center"><img src="docs/media/help-search.gif" alt="/help opens searchable help; pressing / and typing Ctrl+J, then export, filters the topics." width="900"></p>

<p align="center"><sub><i>Recorded 2026-11-29 on <b>v0.5.0</b> against the <b>offline fixture</b>. <a href="docs/demo/help-search.tape"><code>docs/demo/help-search.tape</code></a>. <code>F1</code> opens the same help from anywhere; the tape types <code>/help</code> because VHS cannot send function keys.</i></sub></p>

`Ctrl+P` opens a searchable list of every command and key, from any focus. Each entry says whether Enter **runs** it or **inserts** it as a draft, and an entry that would do nothing right now is greyed with its reason (in the clip, `/save` while the room is empty). The palette never submits your draft or starts paid work.

### 🪟 Scores, reasons and the participants panel

<p align="center"><img src="docs/media/panels-f7-f8.gif" alt="The Squad room after a debate: F7 expands the judge's scores and reasons, then F8 opens a model's details in the participants panel." width="900"></p>

`F7` opens scores and reasons on a verdict, and `F8` opens the participants panel. *(Clip: scripted rehearsal, recorded 2026-11-25, older UI.)*

### 📐 Fits an 80×24 terminal

<p align="center"><img src="docs/media/narrow-80x24.gif" alt="The Squad room in an 80 by 24 terminal while a debate runs: the participants list and the debate share the narrow layout." width="760"></p>

The room runs in as little as 80x24 (its minimum). The layout narrows, and the key hints stay at the bottom. Below 80x24 it shows `Terminal too small` and keeps your draft until you resize. *(Clip: scripted rehearsal, recorded 2026-11-25, older UI.)*

### ✨ Effects that scale down

<p align="center"><img src="docs/media/effects-reel.gif" alt="The Squad effects reel: a multicolour OPENING FIGlet banner, two debaters trading lines and a tug bar that swings between them." width="900"></p>

Squad's effects (banners, the verdict reveal, motion in the room) scale down with your terminal and `NO_COLOR`. Pick the level with `SQUAD_FX` (`full`, `lite`, `off`) and the banner size with `SQUAD_BANNERS`. This is the effects reel from the repository (`examples/fx_reel`, recorded 2026-11-25 in a full-colour terminal; not the v0.5.0 room).

### 🆘 Help, failed replies and the outcome bar

- **Help is one key away.** `F1` opens help for what you are looking at (composer, transcript, a pending question, a failure), and `?` does the same when focus is not in a text field. `/help [topic]` jumps to a topic. Inside help, `/` searches the full text of topics, commands and keys, `g` reveals the global keys, and `Enter` on a mode example inserts it as an editable draft (your existing draft is kept in history).
- 🚨 **Failed replies stay on screen as cards.** A reply that fails shows what went wrong and what to do next. Focus it with `F6` and the arrows, then press `t` to retry it once; siblings are not restarted, and a retry is single-use.
- 🧪 **The outcome bar is pinned.** When a contest finishes, stops or fails, its result stays above the notices with `/save`, `/export` and `F7` actions. `/save` writes the headline result as Markdown; `Esc` dismisses the bar.
- **The composer behaves like a text box.** `Up` / `Down` recall earlier input (it survives `squad -r`), `Ctrl+J` or `Alt+Enter` adds a newline, `Ctrl+U`, `Ctrl+W`, `Ctrl+K` and `Ctrl+E` edit the line, and a paste lands in whichever field has focus (help filter, export path, search, then the composer).
- 🧪 **Esc order:** it closes panels first; `Esc Esc` stops a running contest.
- **Try it with no key.** From a checkout, `scripts/offline-room.sh` runs the real TUI against a loopback fake provider with synthetic answers and no spend. See [docs/offline-fixture.md](docs/offline-fixture.md).

### 🎨 Themes and colours

![Three palettes preview the same completed transcript at the same scroll position, including a light palette. A real saved-theme notice is enlarged before the unobstructed kept room. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/themes.gif)

Three palettes preview the same completed transcript at the same scroll position, including a light palette. A real saved-theme notice is enlarged before the unobstructed kept room. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

Open `/theme` (or **Themes** in the command palette) to preview editor palettes
live. **↑/↓** previews, **Enter** keeps and saves, **Esc** restores. Choose at
launch with `squad --theme catppuccin-mocha` or `SQUAD_THEME=nord`.
`squad theme list` lists every built-in and custom theme without credentials.

Dracula, Gruvbox dark/light, Nord, Catppuccin Mocha/Latte, Solarized dark/light,
Tokyo Night, One Dark, original Monokai, Rosé Pine, Everforest dark, Kanagawa and
GitHub dark/light join the existing dark, light and mono palettes.

[**Browse the 80×24 screenshot grid**](docs/reports/theme-evidence/grid.md):
start menu, Markdown/code answer, “Now what?” and the picker for every theme.

| Dracula | Catppuccin Mocha | Nord |
|---|---|---|
| ![Dracula](docs/reports/theme-evidence/80x24-dracula-theme-start.png) | ![Mocha](docs/reports/theme-evidence/80x24-catppuccin-mocha-theme-start.png) | ![Nord](docs/reports/theme-evidence/80x24-nord-theme-start.png) |
| Gruvbox light | Solarized light | GitHub light |
| ![Gruvbox light](docs/reports/theme-evidence/80x24-gruvbox-light-theme-start.png) | ![Solarized light](docs/reports/theme-evidence/80x24-solarized-light-theme-start.png) | ![GitHub light](docs/reports/theme-evidence/80x24-github-light-theme-start.png) |

Make your own with `squad theme new my-theme --from dracula`, edit the generated
TOML file, then use `squad --theme my-theme`.
Files accept semantic `#RRGGBB` roles and optional built-in inheritance.
[Theme format, palette credits, licences and contrast mapping](THEMES.md).


Squad reads your terminal instead of assuming a black one. `SQUAD_THEME=auto` (the default) asks the terminal for its background colour (OSC 11, with a short timeout, so a terminal that does not answer costs a moment and nothing more), then falls back to `COLORFGBG`, then to dark. Set `SQUAD_THEME=dark` or `light` to choose yourself. The light palette keeps every label at 4.5:1 contrast against white and every rule and glyph at 3:1, and the dark palette is held to the same bar against black. A unit test computes the contrast of every palette entry, so a new colour cannot slip below it.

| You set | You get |
|---|---|
| `COLORTERM=truecolor` or `24bit` | 24-bit colour |
| a `TERM` with 256 colours (or an unfamiliar one) | the 256-colour palette; RGB is never sent |
| `TERM=xterm-16color`, `linux`, `vt100`, `screen`… | the ANSI-16 mapping, which uses only hues that stay legible on your background |
| `NO_COLOR=1` (any non-empty value) or `SQUAD_THEME=mono` | no colour at all |

With no colour, nothing relies on hue: the focused input label is bold, the selected menu row is reversed, quiet text is dim, the headline of a result is bold, links stay underlined, inline code stays bold, and every member is named in text beside its rail.

<table>
<tr>
<td><img src="docs/media/themes/kitty-dark.png" alt="Kitty, dark theme, true colour: a finished survey with its pinned outcome bar above the input." width="440"><br><sub>kitty, dark, true colour</sub></td>
<td><img src="docs/media/themes/xterm-light.png" alt="A default white xterm, light theme: darker member labels, an amber accent and a grey input rule." width="440"><br><sub>xterm, light (auto-detected)</sub></td>
</tr>
<tr>
<td><img src="docs/media/themes/no-color.png" alt="The same room with NO_COLOR=1: bold and reverse carry focus and the result headline." width="440"><br><sub><code>NO_COLOR=1</code> (screenshot converted to grey to hide font anti-aliasing)</sub></td>
<td><img src="docs/media/themes/ansi16.png" alt="The same room with TERM=xterm-16color on a white xterm: red, blue and magenta member labels." width="440"><br><sub><code>TERM=xterm-16color</code></sub></td>
</tr>
</table>

[Watch the v0.8.0 offline-fixture theme preview](docs/media/v0.8.0/themes.gif). The static swatches above are older captures.

Try any of them without touching your own environment: `SQUAD_THEME=light scripts/offline-room.sh` (see [the offline fixture](docs/offline-fixture.md)). Which terminals have actually been tried is in [docs/terminal-support.md](docs/terminal-support.md).

### 🔑 Commands and keys

**Addressing** (`@nick`, `@all`) · **Slash commands** (`/help`, `/save`, `/export`) · **Keys** (`F1`, `Ctrl+P`). The full reference is in the fold below.

<details>
<summary><b>📖 Room manual: addressing, commands, question-first debates and every key</b></summary>

### 📣 Addressing

| You type | What happens |
|---|---|
| `@claude hello` | Sends the message to `claude` only. |
| `@grok @gemini compare these` | Sends to both. |
| `@all what do you think?` | Sends to every member. |
| `@all -grok what do you think?` | Sends to everyone except `grok`. |
| `@judge` | Summons the judge. |

Nicks are lowercase. `@Claude` is an error, and Squad never changes the case for you. A model only sees what was addressed to it.

**Escaping:** type `\@claude` to get the literal text `@claude`. Text inside backticks is also protected, and so is text inside a fenced code block. An email address like `you@example.com` is plain text on its own.

**Attached quotes:** on the CLI, `--quote <seq>` attaches a committed message by its sequence number. In the TUI, move focus to the room with `F6`, then use `Up` / `Down` to pick a message, `Space` to select more than one, and `Enter` twice to quote (the first `Enter` opens the action menu, the second runs **Quote**). Attached quotes show above the input, and `Esc` removes them.

### 🧰 Commands

Commands start with `$` (contests) or `/` (room controls). `$` commands are only recognized in a message. A slash command uses the whole message.

| Command | Purpose |
|---|---|
| `$debate` | Structured argument between two members, with a judge. |
| `$grill` | One member is grilled on a plan by the others. |
| `$tournament` | Entrants compete and the room judges the winner. |
| `$census` | Blind hunt for omissions in a plan. |
| `$crosscheck` | Independent coverage grid for a pasted plan. |
| `$survey` | Claims and votes on one question, with a report. |
| `$probe` | Predictions and a decision tree for a question. |
| `$forge` | Write and fuse drafts. |
| `$forecast` | Frame and pool a probabilistic forecast. |
| `$decide` | Compare options against an agreed rubric. |
| `$negotiate` | Prepare and rehearse a negotiation. |
| `$blow_it_up` | Attack a plan once and challenge the attacks. |
| `$negative_nancy` / `$why_it_fails` | Negative Nancy: every model lists the reasons it will fail, the plan is revised, then they try again. Default N=3. |
| `$readback` | Resolve conflicting readings with the human. |
| `$debug` | Narrow a failure with tests you run. |
| `$trace` | Build a cited brief from a supplied source packet. |
| `$rank` | Order human-supplied items by pair comparison. |
| `$tune` | Improve a prompt against a frozen test suite. |
| `$bass_ackwards_prd` | Work backward from a finished result. |
| `/help [topic]` | Opens searchable context help in the TUI (`F1` does the same from anywhere). Full-text search with `/`; on a mode example, `Enter` inserts it as an editable draft. Makes no model call. |
| `/who` | Shows the roster, resolved models and records. |
| `/set` | With no arguments, lists every setting with its current value, range, default and purpose. |
| `/set NAME value` | Changes a stored contest variable and shows the old and new value and when it applies; see the configuration table. |
| `/answer <text>` | Records the human's answer at a pending Readback, Debug or PRD review step. |
| `/continue` | Continues a waiting census or closes a pending human step with the supplied answers. |
| `/stop` or `/stop @nick` | Stops all work, or one member's work. |
| `/judge [debateId]` | Reruns only the judge on a finished debate. |
| `/regen [messageId]` | Regenerates a reply; see [Regeneration](#-regeneration). |
| `/accept <cellId…> -- <reason>` | Accepts residual crosscheck risks on purpose. |
| `/export <scope> [id]` | Writes the complete transcript and evidence as Markdown; its first line says so and points at `/save` for the shareable result. Scopes: `room`, `debate`, `grill`, `tournament`, `census`, `crosscheck`, `survey`, `probe`, `forge`, `forecast`, `decide`, `negotiate`, `blow_it_up`, `negative_nancy`, `readback`, `debug`, `trace`, `rank`, `tune`, `bass_ackwards_prd`. |
| `/save [path]` | Saves the headline result of the newest finished contest, not the evidence, as a shareable Markdown file in the folder squad was launched from. Every one of the nineteen modes uses the same layout: a title (the mode and your topic), a one-paragraph result, the full deliverable, a *How this was produced* section (members, judge, rounds, cost, date, session), then an appendix with the evidence and IDs. No raw JSON appears in the body, structured data is rendered as tables and lists, and no ID appears before the appendix. A contest that stopped, failed or was cancelled is saved with a partial-result warning at the top and what exists rendered in plain terms. The first line of the file says it is the `/save` result and how to get the complete `/export`. With no contest it saves the last reply, or the focused message. The name is the first 20 characters of the contest's own topic (mentions and `$mode` dropped) as a slug plus a number, e.g. `write-a-full-plan-fo-1.md`, with `-partial` added for a partial; the number is one past the highest already there. The acknowledgement says what was saved: `Saved Survey result (38 lines) → /abs/path`. Never overwrites, and an existing explicit path is refused with the next free name suggested; file mode `0600`. |
| `/clear` | **Wipes the stored room.** It is not a display-only action. |

Each mode has its own rules and cost preview. Those are covered in the mode sections of this README.

### ❓ Question-first and the direct `$debate` shortcut

There are two ways to start a debate.

**Direct debate.** Name exactly two members and add `$debate`. Squad goes straight to the debate, with no question step.

```text
@grok @gemini $debate
@grok @gemini $debate Compare these @judge
```

A direct debate needs exactly two distinct explicit members, and no `@all`. Add `@judge` to request judging.

**Question-first debate.** Use `@all`, or three or more named members, with a question. Squad does this in three steps:

1. **Answer.** Each candidate answers your question privately. Their replies are mutually invisible. These calls count toward your daily spend, like any normal reply.
2. **Pick.** After everyone has answered, the room shows the pick banner. Name exactly two of the eligible members:

   ```text
   @grok @gemini
   ```

   A wrong pick does not cancel the pick. Squad tells you what to fix, for example `Pick exactly two of: @grok, @gemini, @claude.` You can also send ordinary messages while the pick is pending.
3. **Confirm.** Squad shows a cost preview for the debate. Press `y` to start it or `n` to cancel. Use `--yes` to confirm from the CLI.

```text
@all $debate Which cache should we use for pub/sub?
```

Question-first grills work the same way. Pick one member to be grilled.

<details>
<summary><b>🗺️ Question-first flow as a diagram</b></summary>

```mermaid
flowchart TD
    Q["❓ @all $debate question"] --> A["1 Answer<br/>each member answers privately"]
    A --> P["2 Pick<br/>you send @nick @nick"]
    P -->|wrong pick| W["✋ Squad says what to fix<br/>the pick stays pending"]
    W --> P
    P --> C["3 Confirm<br/>cost preview: y or n"]
    C -->|yes| D["🥊 Debate runs"]
    C -->|no| X["🛑 Cancelled"]
```

</details>

### 🎹 Keyboard (TUI)

The bottom bar shows the most useful keys for your terminal width.

<details>
<summary><b>Every key, with what it does</b></summary>

| Key | What it does |
|---|---|
| `Enter` | Sends the message. Inserts a suggestion only after you picked one with `Tab` or the arrows, or while typing a partial prefix. |
| `Ctrl+J`, `Alt+Enter` (or `Shift+Enter` in kitty-protocol terminals) | Inserts a new line. |
| `Tab` | Opens or pins completion; another Tab accepts the selected item. |
| `Shift+Tab` | Opens completion or selects the previous suggestion. |
| `Up` / `Down` | Moves through open completion. With focus on the room, moves between messages. |
| `Space` | With focus on the room, selects or deselects the focused message for quoting. |
| `Ctrl+P` | Opens the command palette from any focus. Type to filter, Enter runs or inserts, `Esc` closes. |
| `Ctrl+G` | Toggles guided/expert mode and saves the preference. |
| `/theme` | Previews colour themes; Enter keeps one, Esc restores the previous choice. |
| `Ctrl+L` | Clears and repaints the screen. |
| `Ctrl+Z` | Does nothing on purpose: Squad cannot be suspended. Quit with `Ctrl+C` and come back with `squad -r`. |
| `Ctrl+R` | Inserts the last recipients. |
| `Up` / `Down` | In the composer, on the first or last line of the draft, recalls the previous or next submitted input. |
| `Alt+Up` / `Alt+Down` | Moves through input history from any line. |
| `Ctrl+A` | Selects all input. |
| `Ctrl+U` | Clears the composer to the start of the current line. |
| `Ctrl+W` | Deletes the previous word. |
| `Ctrl+K` | Deletes to the end of the line. |
| `Ctrl+E` | Moves to the end of the line. |
| `F5` | Collapses or expands crosscheck cell details. |
| `F6` | Switches focus between the room and your input. |
| `F7` | Shows or hides scores, verdicts and the probe prediction matrix. |
| `F8` | Shows or hides the participants panel. While it is open, `Up` / `Down` move through it. |
| `F9` | Selects the next source-backed Trace claim; explains when no Trace is available. |
| `F12` | Shows or hides the debug overlay and counter legend. |
| `PageUp` / `PageDown` | Scrolls the room. |
| `Ctrl+F` | Opens or closes search over the loaded transcript. While open, `Enter` / `Down` go to the next match, `Shift+Enter` / `Up` to the previous, `Esc` closes. |
| `Ctrl+Y` | Copies the selected or focused messages to the clipboard (OSC 52). |
| `End` | Jumps back to live. |
| `Enter` (room focused) | Opens the message action menu. `Enter` again quotes the selected messages (or the focused one). |
| `y` / `n` | Confirms or cancels a pending cost preview. |
| `r` (room focused) | Regenerates the focused member reply, or the latest reply when none is focused. |
| `t` (room focused) | Retries the focused reply's failed or cancelled work item. Siblings are not restarted. |
| `x` (room focused) | Stops only the focused reply's member. |
| `Esc` | Goes back exactly one step and never quits. At the first setup screen it opens explicit Quit setup choices with Continue setup selected. Closes the topmost open panel first. Then it cancels a pending cost preview, clears attached quotes, and dismisses notices and the pinned outcome bar before stopping work. Press `Esc` twice (`Esc Esc`, within 2 seconds) to stop a running contest; any other key cancels confirmation. Idle, it does nothing. |
| `q` | Quits from root menus and the transcript; goes back from submenus and readers. Types a letter in text fields. Unsaved drafts require confirmation. |
| `F1` | Context help from anywhere, including while typing. Esc closes; `/` filters topics; `g` shows the global keys. |
| `?` | Context help when focus is not in a text field. In the composer, help filter, export path and search it types a literal `?`. |
| Mouse wheel, left click | The wheel scrolls the transcript or the roster under the pointer; a click focuses the composer or the transcript and selects the clicked reply. `SQUAD_MOUSE=off` turns mouse capture off so your terminal's own selection works. |
| `Ctrl+C` | Cancels running work first, keeping the room, partial output and recovery menu open. When idle, quits; asks before discarding an unsaved draft. |

</details>

</details>

## 💸 Costs and the safety net

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Squad reserves money **before** it sends any provider call, shows you a preflight card, and refuses anything that would pass today's cap. Real runs are far cheaper than the reserve.

Measured on 2026-11-25 and 2026-11-26 (the original seven modes) and on 2026-11-27 (the eleven v0.2.0 modes), default roster and settings, one fresh data directory per run. Every run fits the **$150** default cap. Method, estimates, per-run numbers and failures: [docs/costs.md](docs/costs.md).

**Mean real cost per run, cheapest last:**


> **Historical cost evidence:** the tables and chart below measured the previous six-member roster. Seven-member `@all` needs a paid re-measure. The $2.81 debate mean used only `@claude @openai`; adding a room member does not change its participants. See [method and limits](docs/costs.md#seven-member-roster-update).

| Run | Mean real cost |
|:--|:--|
| 🥊 `$debate` (10 rounds, judged) | **$2.81**<br>`██████████` |
| ✅ `$crosscheck` | **$2.53**<br>`█████████` |
| 📋 `$census` (2 passes) | **$2.33**<br>`████████` |
| 🍑 `$bass_ackwards_prd` | **$2.15**<br>`████████` |
| 🤝 `$negotiate` | **$2.02**<br>`███████` |
| 💣 `$blow_it_up` | **$1.77**<br>`██████` |
| 🏆 `$tournament` | **$1.75**<br>`██████` |
| 📊 `$survey` | **$1.61**<br>`██████` |
| 🐛 `$debug` (two rounds) | **$1.36**<br>`█████` |
| 🧊 `$grill` | **$0.93**<br>`███` |
| 🔬 `$probe` | **$0.91**<br>`███` |
| 🎛️ `$tune` | **$0.55**<br>`██` |
| 🔮 `$forecast` | **$0.47**<br>`██` |
| 🔨 `$forge` | **$0.44**<br>`██` |
| ⚖️ `$decide` | **$0.44**<br>`██` |
| 📖 `$readback` | **$0.42**<br>`█` |
| 🔍 `$trace` | **$0.36**<br>`█` |
| 🏅 `$rank` | **$0.16**<br>`█` |
| 💬 plain `@all` | **$0.09**<br>`█` |

<sub>The blocks are scaled to the most expensive mode, the ten-round judged debate. Times, min and max, and the reserved amount per run are in the full table below.</sub>

<details>
<summary><b>📈 The same costs as charts</b></summary>

**The original seven modes, plus an ordinary `@all`:**

```mermaid
%%{init: {'themeVariables':{'xyChart':{'plotColorPalette':'#5b6bd6'}}}}%%
xychart-beta horizontal
    title "Mean real cost per run, default roster (USD)"
    x-axis ["@all", "probe", "grill", "survey", "tournament", "census", "crosscheck", "debate"]
    y-axis "USD" 0 --> 3
    bar [0.09, 0.91, 0.93, 1.61, 1.75, 2.33, 2.53, 2.81]
```

**The eleven modes added in v0.2.0:**

```mermaid
%%{init: {'themeVariables':{'xyChart':{'plotColorPalette':'#5b6bd6'}}}}%%
xychart-beta horizontal
    title "Mean real cost per run, v0.2.0 modes (USD)"
    x-axis ["rank", "trace", "readback", "forge", "decide", "forecast", "tune", "debug", "blow up", "negotiate", "PRD"]
    y-axis "USD" 0 --> 3
    bar [0.16, 0.36, 0.42, 0.44, 0.44, 0.47, 0.55, 1.36, 1.77, 2.02, 2.15]
```

</details>

<details>
<summary><b>🧾 Full measurement table (min–max, time, reserve, cap fit)</b></summary>

Measured on 2026-11-25 and 2026-11-26 (the original seven modes) and on 2026-11-27 (the eleven v0.2.0 modes) with the default roster and settings, one fresh data directory per run. Full method, estimates, per-run numbers and failures are in [docs/costs.md](docs/costs.md). Grill includes its seed-plan call; census includes both default passes. Times reflect parallel load and sum active sends.

| Run | Mean real cost (min–max) | Mean time (min–max) | Peak reserved | Reserved ÷ actual | Fits the $150 default cap? |
|---|---|---|---|---|---|
| Ordinary `@all` (3 runs) | $0.09 ($0.04–$0.17) | 17 s (12–23) | $43.72 | 490.0× | yes |
| Debate (10 rounds, judged) (2 runs) | $2.81 ($2.78–$2.85) | 365 s (215–515) | $27.87 | 9.9× | yes |
| Survey (2 runs) | $1.61 ($1.50–$1.72) | 249 s (223–275) | $27.05 | 16.8× | yes |
| Tournament (2 runs) | $1.75 ($1.71–$1.78) | 286 s (279–292) | $89.69 | 51.4× | yes |
| Probe (2 runs) | $0.91 ($0.85–$0.96) | 166 s (165–167) | $10.61 | 11.7× | yes |
| Grill (2 runs) | $0.93 ($0.90–$0.97) | 279 s (259–300) | $31.69–$31.72 | 34.0× | yes |
| Census (2 passes) (2 runs) | $2.33 ($2.24–$2.42) | 332 s (320–344) | $30.85 | 13.2× | yes |
| Crosscheck (2 runs) | $2.53 ($2.52–$2.54) | 260 s (246–274) | $19.67 | 7.8× | yes |
| Rank (1 run) | $0.16 | 34 s | $18.02 | 115.7× | yes |
| Forge (1 run) | $0.44 | 80 s | $24.74 | 56.0× | yes |
| Forecast (1 run) | $0.47 | 128 s | $20.19 | 42.8× | yes |
| Decide (1 run) | $0.44 | 94 s | $16.40 | 37.0× | yes |
| Blow It Up (1 run) | $1.77 | 197 s | $20.57 | 11.7× | yes |
| Readback (1 run, one answer) | $0.42 | 44 s | $10.96 | 26.1× | yes |
| Tune (1 run) | $0.55 | 115 s | $24.97 | 45.2× | yes |
| Bass Ackwards PRD (1 run) | $2.15 | 411 s | $50.71 | 23.6× | yes |
| Negotiate (1 run) | $2.02 | 377 s | $32.02 | 15.8× | yes |
| Debug (1 run, two rounds) | $1.36 | 451 s | $41.18 | 30.3× | yes |
| Trace (1 run) | $0.36 | 72 s | $23.80 | 66.8× | yes |


The eleven v0.2.0 rows are single runs from the [integrated measurement table](docs/costs.md#v020-integrated-default-roster-measurements) (2026-11-27, eleven contests in parallel), so they have no min–max. All seven grill/census/crosscheck/probe runs completed. Both crosschecks and the new probe each needed one paid judge repair; those calls are included. Probe averages one older successful run and one on the merged release build; current reservations use the latest measured build per mode.

Reservations are held back while a run is in flight and are released as calls finish, so the reserved amount is far above what you are charged.

</details>

In short: **parse, preflight, refuse if it would pass the daily cap, ask you to confirm above `SQUAD_DEBATE_CONFIRM_USD`, run with spend shown live, report, export.**

<details>
<summary><b>🗺️ Admission flow as a diagram</b></summary>

```mermaid
flowchart TD
    S(["▶️ You start a contest"]) --> Pa["Parse"] --> Pf["🧾 Preflight<br/>estimate · reserve · remaining"]
    Pf -->|"would pass the daily cap"| R["⛔ DAILY_MAX_REACHED"]
    Pf -->|"estimate at or below SQUAD_DEBATE_CONFIRM_USD"| Run["🏃 Script runs<br/>spend shown live"]
    Pf -->|"estimate above it"| Cf{"Y or N?<br/>plan expires in 10 min"}
    Cf -->|Y| Run
    Cf -->|N| X["🛑 Cancelled"]
    Run --> Rep["📄 Report"] --> Ex["📤 /export"]
    classDef warn fill:#b3261e,stroke:#7a1812,color:#fff
    classDef ok fill:#1f7a4d,stroke:#14532f,color:#fff
    class R,X warn
    class Run,Rep,Ex ok
```

</details>

<details>
<summary><b>🧮 Estimates and preflight</b></summary>

Before a contest runs, Squad works out what it will cost and shows you a preflight card. The card lists the number of model calls, the **estimate**, the **reserve**, and what is **remaining** under today's cap.

| Word | What it means |
|------|---------------|
| **Estimate** | The planned cost of the calls the contest will make. |
| **Reserve** | The estimate plus the extra attempts the script allows for retries. This is the worst case. |
| **Remaining** | What is left of today's cap after spending and reservations. |

**Confirmation rules:**

- 🥊 A debate **auto-confirms** when its estimate is at or below `SQUAD_DEBATE_CONFIRM_USD` (default `2`). Above that, the card shows `Y Confirm · N Cancel`.
- Other preflights show the same card. Anything above the threshold waits for you.
- `squad send` never confirms on its own. Without `--yes` it stops with `Confirmation required. Re-run with --yes in noninteractive mode.` and cancels the pending plan. Add `--yes` to pre-confirm.
- 🧪 A preflight expires if you sit on it too long. Every contest plan, in every mode, lasts **10 minutes**. An expired debate plan reports `Debate plan expired`.
- 🧪 A contest that cannot fit in what is left of today's cap is refused before it starts. See [The daily cap](#-the-daily-cap-and-daily_max_reached).

</details>

<details>
<summary><b>💰 Spending: actual vs pending</b></summary>

Squad tracks two numbers for each local day.

| Term | Meaning |
|------|---------|
| **Actual** | The sum of the costs OpenRouter reported for Squad's calls. Billed failed and cancelled calls count too. |
| **Pending** | Reservations held for calls that have not finished yet. |
| **Remaining** | The daily cap minus actual minus pending. |

**The spend bar** always shows today's numbers as `spent / cap · pending · remaining`.

- 💸 A `~` in front of the spent amount means at least one cost is unknown.
- 💸 `· N unknown` after the bar gives the count of unknown-cost calls.
- 💸 The bar warms as actual spend reaches **75%** of the cap, then **90%**, then the cap itself.
- At the cap the bar shows `DAILY_MAX_REACHED`.
- On narrow layouts, the labels shorten to `+ $P pending`.

Squad counts **only its own calls**. Usage on your OpenRouter key from other tools is not in the ledger.

</details>

<details>
<summary><b>🧾 How a call is priced</b></summary>

Squad reserves money **before** it sends any provider call. That includes ordinary messages, not just contests. The reservation is made when the reply starts, and it is priced from the model's catalog entry.

For each call:

1. **Prompt cost.** The catalog's prompt price times the size of the prompt Squad actually assembled for this request. The size is estimated the same way as the context-fit check, which overestimates rather than undercounts. It never exceeds what the model's context window admits (the window minus the output and a safety margin of the larger of `1,024` tokens or one twentieth of the context). Only if the prompt size is unavailable does Squad fall back to assuming the prompt fills that whole window.
2. **Output cost.** The catalog's completion price times the output tokens. Output is the visible ceiling, capped by the model's published output limit. For reasoning-capable models, the reasoning budget is added.
3. **Request and search fees.** Add catalog `pricing.request` once per attempt and `pricing.web_search` as a documented per-request fee for Sonar Pro Search. Retries reserve these fees again. Perplexity lists $0.018 per request, including internal searches, on top of token prices. Missing search pricing on a search-capable model, or a listed fee that cannot be parsed, produces `COST_UNKNOWN`. Actual provider-reported cost settles the bill, including the documented request fee.

Sonar Pro Search reserves its listed $0.018 fee once per provider attempt, including internal searches, plus the token bound. Other models with nonzero search fees are refused with `COST_UNKNOWN` until a documented bound is implemented. Squad sends no web search server tools, so their `max_uses` option does not cap native Sonar searches. See [OpenRouter’s model pricing](https://openrouter.ai/perplexity/sonar-pro-search).

| Work | Visible output ceiling | Reasoning budget (reasoning models) |
|------|------------------------|-------------------------------------|
| Ordinary reply | `2,048` | Member effort: low `1,024`, medium `4,096`, high `8,192` |
| Debate turn | `2,048` | Member effort |
| `judge.round` | `512` | Fixed low effort, `1,024` |
| Final judge | `4,096` | High, `8,192` by default |

- **Attempts reserved.** An ordinary reply reserves **2** attempts, which includes one automatic retry. Judge work reserves **3**, except `judge.round`, which reserves **2**. Each attempt is priced from its own prompt, and a retry re-prices the attempts that remain when it starts. The attempt limits come from one shared table, so retries and reservations cannot disagree.
- 💸 **Rounding.** Reservations round **up** to the next millionth of a dollar. Reported costs round to the nearest.
- 🧪 **Contests** reserve their whole plan up front. As each call starts, its share is set aside from that plan.
- 💸 **How a contest plan is sized.** Every planned step is priced from what that step can actually receive, never from the model's context window: its frozen prompt templates, its response schema, the frozen inputs (plan, brief, question), and the accepted artifacts of earlier steps, each capped by its own word limit or output ceiling (`4` bytes per output token, `8` per word). Only a step that cannot fit its model's window is refused (`CONTEXT_TOO_LARGE`). Each step reserves every attempt it is allowed (members 2, judge 3, tournament rounds twice for the replay), and every attempt can draw a frozen per-step share, so a started call is never under-reserved. A census plan that grows between passes (`/continue "<plan>"`) is re-priced and needs a revised preflight; a plan that does not grow keeps its frozen bounds.
- **Estimate versus reserve.** The estimate is each planned call's first attempt at its ceilings. The reserve adds every retry, schema repair and replay the script allows, so it is the worst case and typically three to six times the estimate. Output ceilings (visible plus reasoning budget at the model's output price) are most of it, so a roster of Opus-class members and judge reserves far more than a cheap one even when prompts are tiny.

Text requests explicitly disable optional web search, so an optional search price in
the catalog does not block an ordinary text model. Dedicated search models need a
known fee bound; refusals name the model and suggest a non-search version or `/models`.
Reservations include reasoning rates and long-prompt price tiers. Provider receipts
still settle every actual charge against the daily cap.

**No price, no paid call.** If the catalog has no usable price for a model, Squad refuses the call with `COST_UNKNOWN` and the message `Resolved model pricing is unavailable`. Nothing is sent.

</details>

## 🤖 Use Squad from your coding agent

Ask Squad to attack a plan, apply the fixes in your repository, then attack the saved result again.
The five review tools run the same engines and reports as the terminal:
`squad_negative_nancy`, `squad_blow_it_up`, `squad_tournament` (peer voting),
`squad_grill`, and `squad_forge` (use the plan as a design brief).

Pin model settings to explicit IDs from `squad catalog`; MCP refuses `~` aliases
whose discovery probes have unquoted costs. Register a stdio server with your private Squad configuration. Launch from the repository
whose files you want reviewed; file access defaults to that working directory.
Replace the absolute paths below with your installation paths.

```sh
claude mcp add --transport stdio squad -- \
  /absolute/path/squad --env-file /absolute/path/squad.env --data-dir /absolute/path/squad-room mcp
codex mcp add squad -- \
  /absolute/path/squad --env-file /absolute/path/squad.env --data-dir /absolute/path/squad-room mcp
```

Or run authenticated Streamable HTTP:

```sh
squad --env-file /absolute/path/squad.env --data-dir /absolute/path/squad-room \
  --mcp-http 127.0.0.1:8790
```

Connect to `http://127.0.0.1:8790/mcp` with `Authorization: Bearer <token>`.
Squad generates a private token file in the session directory and prints its value once
on stderr at first creation. Subsequent starts reuse it. `mcp --http ADDR --token-file FILE`
accepts an existing private token. Non-loopback listeners require `mcp --allow-remote`
and an HTTPS `--public-url`; keep TLS at the reverse proxy.

A worked tool loop (JSON arguments for `tools/call`):

```json
{"name":"squad_negative_nancy","arguments":{"path":"docs/plan.md","rounds":3}}
```

With `max_usd` absent, only verified free members can run, including any required judge.
To authorize a paid roster, add a ceiling such as `"max_usd": 2.0`; the complete
worst-case run including retries must fit, and the daily cap still applies.
The result contains ranked findings, who raised them, whether the revision fixed them
or they survived, the full `revised_plan`, ledger cost, warnings, and `report_path`.
“Fixed by revision” is the author's claim unless later attacks raise the reason again.

Apply the changes to `docs/plan.md` and the implementation, then review the updated file.
To attack Squad's full saved result instead, use the exact `report_path` returned above:

```json
{"name":"squad_negative_nancy","arguments":{"path":"/your/repo/squad-mcp-reports/<report-id>.md","rounds":3}}
```

The caller can also inspect prices with `squad_roster`, or finish without another call.
Supply `_meta.progressToken` for step notifications. Task execution is enabled per call
with the tasks extension in `_meta["io.modelcontextprotocol/clientCapabilities"]`;
poll `tasks/get` and cancel with `tasks/cancel`. Ordinary calls remain open and stop
on `notifications/cancelled` or transport loss. Results include a human summary,
structured findings, ledger cost and the saved report path. See [pasteable client
configurations](docs/mcp-clients.md), [fixture examples](docs/mcp-fixture-examples.md),
the [conformance matrix](docs/reports/mcp-conformance/README.md), and
[MCP details and schemas](docs/mcp.md).

Squad ships the official stdio and Streamable HTTP transports. WebSocket is not an
official MCP transport and its proposal is dormant. Squad will follow the specification
as it evolves; no custom WebSocket transport is provided.

## 🔌 MCP server

![A demo shell client calls Squad’s squad_negative_nancy tool over MCP stdio with rounds=2. The foreground identifies the real tool, request and progress, then two findings, the saved file and report-derived model agreement. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/mcp.gif)

A demo shell client calls Squad’s squad_negative_nancy tool over MCP stdio with rounds=2. The foreground identifies the real tool, request and progress, then two findings, the saved file and report-derived model agreement. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

With `--allow-remote`, the listener uses plain HTTP and prints the bearer token to stderr once; use a TLS-terminating proxy for remote use.

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Use Squad from Claude Code, Codex, ChatGPT, or the OpenAI API. The built-in MCP server exposes roster discovery, ordinary questions, five direct review tools, and tournament start, confirmation, status, result, cancellation and history tools. Tournaments use the configured room and its existing daily budget.

In short: **the client starts a tournament, Squad prices it, a human confirms the spend, the room runs, the client polls status and reads the result.**

<details>
<summary><b>🗺️ MCP call sequence as a diagram</b></summary>

```mermaid
sequenceDiagram
    autonumber
    participant C as 🤖 MCP client
    participant M as 🔌 squad mcp
    participant R as 🏠 the room
    participant O as 🌐 OpenRouter
    C->>M: squad_tournament_start(prompt)
    M->>R: prepare tournament, price it
    R-->>M: pending_confirmation, estimatedUsd, reservedUsd
    M-->>C: status + cost estimate
    Note over C,M: Spend needs a human, or --allow-self-confirm
    C->>M: squad_contest_confirm(run_id, true)
    M->>R: admit under the daily cap
    R->>O: entrants answer, blind judge ranks
    C->>M: squad_contest_status(run_id), poll
    R-->>M: complete
    C->>M: squad_contest_result(run_id)
    M-->>C: champion, winning plan, rankings
```

</details>

```sh
squad --env-file /path/to/squad.env --data-dir /path/to/squad-room mcp
```

`send` and `mcp` require an existing session. On a fresh install, run `squad` once before using them.

Local clients use stdio. Remote clients use Streamable HTTP through an HTTPS proxy, with a private bearer token file or an external OAuth provider.

**Common entry points** (the complete reference, with every tool and its full description, is in the fold below)

| Tool | What it does |
|:--|:--|
| `squad_roster` | See the roster. |
| `squad_ask` | Ask one question. |
| `squad_tournament` | Run a tournament. |
| `squad_contest_status` | Check a run. |
| `squad_contest_result` | Read the result. |

<details>
<summary><b>📖 Complete MCP tool reference (all 13 tools)</b></summary>

| Tool | What it does |
|:--|:--|
| `squad_roster` | Configured roster to use when selecting entrants. |
| `squad_ask` | Asks selected members, or everyone, one question. No judging and no elimination; returns a durable `runId`, and the result tool returns each member's reply or failure. |
| `squad_negative_nancy` | Attack, full revision, attack again; `rounds` defaults to 3 per half (1 to 5). |
| `squad_blow_it_up` | Attack, challenge, ruling and surviving findings; no rounds argument. |
| `squad_tournament` | Peer-voted elimination with judge fallback; rounds follow entrant count. |
| `squad_grill` | Lead plan and cross-examination; `rounds` defaults to 3 (1 to 10). |
| `squad_forge` | Drafts, critique and fusion from a design brief; no rounds argument. |
| `squad_tournament_start` | Starts or prepares a tournament, with an optional `jury: "peers"`; returns `runId`, `contestId`, status and cost estimates. |
| `squad_contest_confirm` | Approves or declines a pending estimate. Approving needs `--allow-self-confirm`. |
| `squad_contest_status` | Current status, phase, work and usage. |
| `squad_contest_result` | Champion, winning plan, rankings, placements and Markdown. |
| `squad_contest_cancel` | Cancels a run. Provider requests already started can still incur charges. |
| `squad_contests_list` | Run summaries in this room. |

</details>

> 🔐 **Legacy start/confirm policy.** An MCP client cannot approve pending legacy estimates: `confirm: true` returns a fixed error until a human confirms in the TUI, or you restart `squad mcp` with `--allow-self-confirm`. The daily cap always applies. Full setup for Claude Code, Codex, HTTP, the OpenAI Responses API and ChatGPT OAuth, plus a Supabase product-planning brief, is in [docs/mcp.md](docs/mcp.md).

## 💻 CLI one-shot use

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

`squad --expert` and `squad --guided` override the saved guidance choice for this run.

A bare `squad` starts a fresh session and keeps all older sessions. Use `squad -r`
(or `--resume`) to reopen the last opened session, or `squad -r <session-id>` for
an older one. IDs are UUIDs; unique prefixes of at least 8 characters work too.
The TUI shows the ID and, on exit, prints one line: `Resume this session: squad -r <short-id> · a bare squad starts a new one.`
`squad sessions` lists every session, newest first, so you never need an error message to find an ID.

Each session has its own SQLite store under `<data-dir>/sessions/<session-id>/`.
The first upgraded launch copies the legacy room into a session, including its
committed WAL data, and retires the original to `squad.db.pre-sessions` with its
WAL sidecars. The copy is checked and synced before publication. Session stores
retain their own created/opened metadata; a missing or corrupt index is rebuilt
from those stores. `/clear` still clears
only the current session in place.

The one-shot commands `send`, `export`, `models`, `doctor`, and `mcp` use the
last opened session, accept `-r <session-id>`, and never create sessions or resume
unrelated work. Start an interactive session before sending. With no sessions,
`models` and `doctor` can still report configuration. Unknown or ambiguous IDs
fail with `SESSION_NOT_FOUND`, listing up to five recent IDs, dates, and first prompts.

Besides the room, `squad` has a few commands you can run from a script.

Use `-r <id>` or `--resume <id>` to select an ID. Bare `-r` resumes the newest session. A following word is taken as an ID only when it has at least eight hexadecimal or hyphen characters and is not a subcommand; other words remain commands or messages. Only interactive opens change which session is newest.

<details open>
<summary><b>squad send</b></summary>

```text
squad send "<message>" [--quote <seq>...] [--yes] [--json] [--verbose] [--no-wait]
```

Squad opens the room in one-shot mode, sends one message, waits for the work to finish, and exits.

| Flag | What it does |
|---|---|
| `--quote <seq>` | Attaches a committed message by sequence number. Repeat it, or use commas: `--quote 12 --quote 14` or `--quote 12,14`. Up to 12. |
| `--yes` | Confirms the cost preview automatically. Needed when you are not at a terminal to answer the prompt. |
| `--json` | Writes JSON lines to stdout. Diagnostics go to stderr. |
| `--verbose` | Prints raw accounting updates instead of call summaries. |
| `--no-wait` | Commits the work, prints the cursor, and exits without calling any model. |

Plain output labels each reply with its nick. It ends with a usage line, for example:

```text
Usage: 3 calls; known cost $0.012345; unknown-cost calls: 0
```

**Cost confirmation.** If a plan is above the threshold and you run it in a terminal, Squad asks `Confirm plan? [y/N]`. Without a terminal and without `--yes`, Squad exits with `Confirmation required. Re-run with --yes in noninteractive mode.` The refused plan is cancelled, nothing is admitted or generated, and the `--yes` re-run starts clean.

**`--bus-log <file>`.** Writes one JSON line per bus request, commit and mailbox wake-up to `<file>` (created with owner-only permissions, replaced on each run). Message bodies are redacted. Add `--bus-log-bodies` to also record the human-visible text of user messages and model replies as `body` lines; credentials, authorization headers, reasoning text and internal prompts are never written. `--bus-log-bodies` requires `--bus-log`. `squad doctor --bus-log` creates an empty file, since doctor does not open the room.

**`--no-wait`.** The message is saved and gets a cursor, but no model is called yet. The work waits until you resume that session interactively with `squad -r`. Plain output says `Accepted (cursor N).` With `--json`, the `ack` record includes `cursor`.

**JSON records.** Each line is an object with a `type`. The common types are:

| `type` | When |
|---|---|
| `ack` | Work was accepted. Includes `requestId`, `eventIds`, and `cursor` when available. |
| `event` | A committed event relevant to your request. Includes `cursor` and `event`. |
| `usage.total` | Totals at the end: `calls`, `knownCostUsd`, `unknownCostCalls`. |
| `command.result` | Result of `/help` or `/who`. |
| `export.ready` | An export file was written. |
| `error` | A failure. Includes `error.code`, `error.message` and `error.retryable`. |
| `*.preflight` and `*.cancelled` | Cost previews and cancellations, for example `debate.preflight` and `contest.cancelled`. |

#### Recovery and one-shot behaviour

- An interactive `squad -r` resumes unfinished work that it can recover in the selected session.
- A one-shot `send` **never resumes unrelated unfinished work**. It only waits for the work it created.
- A `send` without `--no-wait` waits for every addressed member to finish. If one member fails, the others still finish.

</details>

<details>
<summary><b>squad sessions, squad models, squad doctor and exit codes</b></summary>

#### `squad sessions`

```text
squad sessions [--json]
```

Lists your sessions, newest first, without opening a room or creating a session:

```text
01a22773-2  2026-11-29 07:16  1 message   second question
01a22773-1  2026-11-29 07:16  3 messages  first question
```

Columns: `<short-id>  <last opened>  <N messages>  <first prompt…>`. The short ID is the shortest prefix of at least 8 characters that is unique, so `squad -r <short-id>` always opens exactly that session. `--json` prints one array of `{id, shortId, lastOpened, messages, firstPrompt}` objects. With no sessions it says so and tells you to run `squad`.

#### `squad models`

“Proven” means all four contest contracts passed in recorded catalog evidence, not just a startup ping. `squad models` and `squad doctor` show the cached readiness check, which expires after seven days.

Prints the resolved roster from the local cache, in roster order, with a readiness column:

```text
claude (member): ~anthropic/claude-opus-latest -> <concrete model>
```

It does not open the room and makes no billed probes. If nothing is cached yet, it says `No startup snapshot. Open the room to resolve models.`

#### `squad doctor`

```text
squad doctor [--env] [--online] [--setup-status]
```

| Flag | What it does |
|---|---|
| (none) | Offline checks: configuration, credential presence, data directory, terminal, cost accounting, storage use, and cached model resolution. Makes no network calls. |
| `--online` | Adds two free checks: OpenRouter reachability (`models`, skipped when catalog updates are off) and key validity (`key`). It never generates text and never sends a model check. |
| `--env` | Also prints every supported variable with its default and meaning. |
| `--setup-status` | Adds a final `SQUAD_DOCTOR_STATUS=ready`, `missing_api_key` or `failed` line for scripts such as `setup.sh`. It changes nothing else: no requests, no billed calls, no new files. |

`doctor` does not open the room. It prints a `Storage: <used> MiB used of 1024.0 MiB (<percent>%)` line, read-only from the database, and adds `WARNING - near the ceiling` from 90% and `WARNING - at the ceiling` at the limit. A storage warning does not fail doctor. It ends with `Overall: PASS` or `Overall: FAIL`, then one summary line: `Most important next step: <fix>. Then rerun `squad doctor`.` when anything fails (the first failing check's `Fix:`), or ``You're ready: run `squad`.`` when everything passes. A failed required check exits with code 1.

#### Errors

Every failing command prints what happened in one sentence, then a `Fix:` line with a concrete command or setting, and never raw debug text. When the model catalog cannot be loaded, Squad says so, notes that this is usually temporary, prints the exact command to run again, and points to `squad doctor --online`. A saved model list less than a day old is used automatically when the failure is temporary; there is no other cache.

#### Exit codes

| Code | Meaning |
|---|---|
| `0` | Success. |
| `1` | A provider, execution, confirmation, export or diagnostic failure. A waiting `send` also exits 1 if any addressed member ends in a terminal failure. |
| `2` | Invalid command-line syntax or flags, or an unknown or missing recipient. |
| `3` | Configuration: a missing, placeholder or malformed `OPENROUTER_API_KEY`, or another invalid setting. |
| `4` | Storage or lookup: the data directory is not writable, the storage ceiling is reached, or the room or session was not found. |
| `5` | Unavailable: the provider or model catalog could not be reached, timed out, rate-limited, or the room is not ready yet. Usually temporary. |
| `130` | Interrupted with Ctrl+C, after cleanup. |

</details>

<p align="center"><img src="docs/media/divider.svg" alt="" width="100%"></p>

### 🔀 Session switching and recovery

Use `/sessions`, or Ctrl+P → Sessions, to list rooms by short ID, last opened time,
message count and first prompt. Up/Down selects, PgUp/PgDn pages, Enter switches,
and Esc or q returns to your room. Finish or `/stop` running work and cancel any
pending plan before switching. Each room keeps its unsent draft while this app
stays open. A locked or unavailable destination leaves your current room open.
The exit hint names the session you actually left.

F1 help lists every `/export` scope in Commands and says when participant
selection is waiting for your `@names`. Help, Models and Diagnostics teach Esc
and q to close; each panel also accepts its displayed toggle. Inside help's
search field, q remains search text. The palette groups the F1 / ? aliases and
lists keyboard actions; mouse gestures remain documented in composer help.

A provider rejection (HTTP 400, 404, 413 or 422) is terminal for the unchanged
request, including manual retry. The error shows the provider's own reason;
its bounded, credential-redacted raw explanation stays with the attempt, in
F7 tournament details, `/export`, and the saved tournament report's appendix.
Published provider context and completion limits take precedence when smaller
than the model's catalog context. A tournament size rejection can use one
existing attempt with the previous critique shortened to 256 JSON bytes, only
when that makes the request smaller. Squad announces the change and preserves
the question, all own plans and the original full feedback in the report.

While provider work is outstanding, the room shows elapsed time including queue
time, a plain allowance and `/stop`; F1 and F7 show first-output, silence,
inactivity and retry limits. These are timeout limits, not an estimated completion time. Ordinary replies have a five-minute
total budget including their automatic retry; contest calls have separate
bounded attempts. On a rate limit, replies and judges wait and retry up to three times,
honouring the provider’s wait time up to one minute. Calls to the same model share the
cooldown. Retries wait at least one second and fail promptly if the wait cannot
fit the call’s deadline. The room keeps errors visible alongside its countdown;
press Esc twice to cancel. Free rooms say “Free models: no charge” and count
replies active in this room. Unresolved charges remain visible even in a free room; use
`/help participants` to read the budget terms.

Storage failures explain full disks, read-only storage and permission problems.
Repair the indicated directory, then press Enter again on a rejected draft. If
storage interrupted work already in progress, free space or restore permissions
and reopen with `squad -r`; the durable room recovers on open. Contextual help
retains the full store path. `squad help --help` also works without a configured
provider.

For local review, the [offline fixture](docs/offline-fixture.md) runs every mode's
shipped help example, answers `squad doctor --online`, and provides a deterministic
first-token stream barrier and an owned `--state-dir` for interruption and restart tests.

## 🔩 Configuration

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Squad reads configuration from environment variables only. Values in an environment file are read literally. Squad never runs them through a shell, so `$` and `~` are not expanded.

### 📂 Where Squad looks

Squad loads exactly one environment file:

1. The file named by `--env-file <path>`, if you pass it.
2. Otherwise `.env` in the current directory.
3. Otherwise `squad/.env` in your config directory:
   - Linux: `$XDG_CONFIG_HOME/squad/.env` (or `~/.config/squad/.env`)
   - macOS: `~/Library/Application Support/squad/.env`

File syntax is simple. Lines look like `NAME=value`. Quotes are allowed, `#` starts a comment after whitespace, and `export` is optional.

### 🥇 Precedence

**Process environment wins over the file.** A variable set in your shell replaces the file's value, even when that value is empty. `squad doctor` tells you which file it used.

### 👥 The roster

Each member is one line:

```bash
SQUAD_MODEL_<NICK>=<OpenRouter model slug>
```

- Your roster can have **1 to 12 members**.
- The nick is the lowercase form of `<NICK>`. You type it after `@`.
- A nick starts with a lowercase letter. After that it uses lowercase letters, digits and `_`, and it can be at most 32 characters.
- ⚖️ These nicks are reserved: `me`, `all`, `judge`, `system`, `squad`.
- 🤖 If you set no `SQUAD_MODEL_*` variables at all, Squad uses the default roster below.
- A process variable with the same name replaces the file's value. Other file lines still count.

The seven default members span Anthropic, OpenAI, Google, xAI, Meta and Perplexity. If you already list `SQUAD_MODEL_*` entries in your environment file, add `SQUAD_MODEL_PERPLEXITY=perplexity/sonar-pro-search` to include the new member; explicit rosters keep their configured membership.

Coming from 0.5.x, the first run with the default roster shows a notice that explains that `@all` now includes Perplexity. Its listed price is $0.018 per request (including internal searches), plus $3/M input and $15/M output tokens. To remove it, explicitly list the previous six `SQUAD_MODEL_*` entries and omit `SQUAD_MODEL_PERPLEXITY`; a partial explicit roster contains only the entries you list. The notice supplies those six assignments.

Streamed citations and search results are saved with the reply and shown as Sources. Repeated provider routing fields do not create per-chunk accounting events.

Session selection reads the schema without scanning the whole store; `squad doctor` runs the full check. File exports refuse symlinks, create new files with mode 0600, and preserve existing file permissions.


The default roster:

| Nick | Default slug | Kind |
|---|---|---|
| `claude` | `~anthropic/claude-opus-latest` | alias |
| `fable` | `~anthropic/claude-fable-latest` | alias |
| `openai` | `~openai/gpt-sol-latest` | alias |
| `gemini` | `google/gemini-4-neon` | concrete |
| `grok` | `~x-ai/grok-latest` | alias |
| `muse` | `meta/muse-wonder` | concrete |
| `perplexity` | `perplexity/sonar-pro-search` | concrete search model |

The judge is summoned with `@judge`. It is never a room member. It is set with `SQUAD_JUDGE_MODEL` and defaults to `~anthropic/claude-fable-latest`.

### 🎭 Personas and effort

| Variable | Meaning |
|---|---|
| `SQUAD_PERSONA_<NICK>` | Text added after the shared room prompt for that member. It must match a configured member. |
| `SQUAD_REASONING_EFFORT_<NICK>` | `low`, `medium` or `high` for one member. |
| `SQUAD_REASONING_EFFORT` | Default effort for all members (`medium`). |
| `SQUAD_JUDGE_REASONING_EFFORT` | Effort for final judge calls (`high`). |

### 🔖 Aliases and concrete versions

A slug that starts with `~`, like `~anthropic/claude-opus-latest`, is an **alias**. Squad resolves it to a concrete model when the room starts, so it follows new releases.

A slug without `~`, like `google/gemini-4-neon`, is **concrete**. It must exist in the OpenRouter catalog. If it does not, startup fails with:

```text
Unknown OpenRouter model in SQUAD_MODEL_<NICK>: <slug>.
```

Use a concrete slug when you want the exact same model every time. Use an alias when you want the newest one.

### 💽 The alias cache

Successful alias resolutions are stored in the local SQLite database. This avoids paid probes on every start.

- The default TTL is **86400 seconds (24 hours)**. Set it with `SQUAD_ALIAS_CACHE_TTL_SECONDS`.
- An entry older than the TTL is treated as expired.
- 🤖 **`0` forces a refresh** on the next model-using command. Use it once, then go back to the normal value:

  ```bash
  SQUAD_ALIAS_CACHE_TTL_SECONDS=0 squad send '@claude hello'
  ```

- 🚨 Failed resolutions are never cached.
- 🤖 `squad models` reads the cache only. It makes no provider calls.

### 🧮 Stored contest variables

These numbers live in the room. The environment only sets the original three the first time.

| Stored name | Default | Range | Change it at runtime |
|---|---:|---|---|
| `ROUNDS` | `10` | 1 to 20 | `$ROUNDS=5` or `/set ROUNDS 5` |
| `GRILL_ROUNDS` | `2` | 1 to 10 | `$GRILL_ROUNDS=3` or `/set GRILL_ROUNDS 3` |
| `CENSUS_PASSES` | `2` | 1 to 5 | `$CENSUS_PASSES=2` or `/set CENSUS_PASSES 2` |
| `NEGOTIATE_ROUNDS` | `3` | 1 to 6 | `/set NEGOTIATE_ROUNDS 2` |
| `READBACK_ROUNDS` | `2` | 1 to 4 | `/set READBACK_ROUNDS 1` |
| `DEBUG_ROUNDS` | `3` | 1 to 6 | `/set DEBUG_ROUNDS 1` |
| `TUNE_GENERATIONS` | `3` | 1 to 6 | `/set TUNE_GENERATIONS 2` |
| `PRD_HUMAN_REVIEW` | `0` | 0 or 1 | `/set PRD_HUMAN_REVIEW 1` |

Admission freezes the effective value for the contest. `SQUAD_ROUNDS`, `SQUAD_GRILL_ROUNDS` and `SQUAD_CENSUS_PASSES` seed the first three; the other contest settings have `SQUAD_` seeds too, listed in [Every environment variable](#-every-environment-variable).

The seed applies only when the room has no stored value yet. After that, the stored value wins. Editing `.env` does not change a room that already has a value. Change the value in the room instead.

### 🔐 Every environment variable

Every variable below is optional, except `OPENROUTER_API_KEY`. Run `squad doctor --env` to see the same variables in its own words, with the value in effect for each and where it came from.

<details>
<summary><b>The full table (run <code>squad doctor --env</code> for the live version)</b></summary>

| Variable | Default | Meaning |
|---|---|---|
| `OPENROUTER_API_KEY` | None (required) | Your OpenRouter key. Never displayed. |
| `OPENROUTER_BASE_URL` | `https://openrouter.ai/api/v1/` | API base URL. A missing trailing slash is added. |
| `SQUAD_MODEL_<NICK>` | Seven defaults above, when none are set | One roster member per variable. |
| `SQUAD_JUDGE_MODEL` | `~anthropic/claude-fable-latest` | The summoned judge model. It is never a room member. |
| `SQUAD_JUDGE_FALLBACKS` | `claude,openai` | Ordered fallback nicks when the judge model conflicts with a debate. Only checked against the roster when set explicitly. |
| `SQUAD_JUDGE_REASONING_EFFORT` | `high` | `low`, `medium` or `high` for final judge calls. |
| `SQUAD_PERSONA_<NICK>` | Empty | Persona text for one member. |
| `SQUAD_REASONING_EFFORT` | `medium` | `low`, `medium` or `high` for members. |
| `SQUAD_REASONING_EFFORT_<NICK>` | Unset | Effort override for one member. |
| `SQUAD_USER_NAME` | `the user` | Name given to prompts. You are still `me` in the interface. Must not be empty. |
| `SQUAD_ROUNDS` | `10` | Seeds the stored `ROUNDS` (1 to 20) when none is stored. |
| `SQUAD_GRILL_ROUNDS` | `2` | Seeds the stored `GRILL_ROUNDS` (1 to 10) when none is stored. |
| `SQUAD_CENSUS_PASSES` | `2` | Seeds the stored `CENSUS_PASSES` (1 to 5) when none is stored. |
| `SQUAD_NEGOTIATE_ROUNDS` | `3` | Seeds the stored `NEGOTIATE_ROUNDS` (1 to 6) when none is stored. |
| `SQUAD_READBACK_ROUNDS` | `2` | Seeds the stored `READBACK_ROUNDS` (1 to 4) when none is stored. |
| `SQUAD_DEBUG_ROUNDS` | `3` | Seeds the stored `DEBUG_ROUNDS` (1 to 6) when none is stored. |
| `SQUAD_TUNE_GENERATIONS` | `3` | Seeds the stored `TUNE_GENERATIONS` (1 to 6) when none is stored. |
| `SQUAD_PRD_HUMAN_REVIEW` | `0` | Seeds the stored `PRD_HUMAN_REVIEW` (0 or 1; 1 pauses the PRD for human review) when none is stored. |
| `SQUAD_DAILY_MAX_USD` | `150` | Daily spending cap in US dollars. A nonnegative number; `0` allows free models only. |
| `SQUAD_PING` | `on` | `on`, `off` or `force`. Checks every member and the judge before the room opens; `force` ignores cached passes. `--no-ping` and `--ping` override it for one run. |
| `SQUAD_PING_CACHE_TTL_SECONDS` | `900` | How long a passing model check is reused, across sessions. `0` checks every time. |
| `SQUAD_PING_TIMEOUT_SECONDS` | `15` | Per-model check limit, 1 to 60 seconds. |
| `SQUAD_CATALOG` | `on` | `off` (also `0` or `false`) stops every free-model catalog fetch, including `squad catalog --refresh`. `--no-catalog-update` does the same for one run. |
| `SQUAD_DEBATE_CONFIRM_USD` | `2` | Estimated cost above which Squad asks you to confirm. `0` or more. |
| `SQUAD_ALIAS_CACHE_TTL_SECONDS` | `86400` | How long alias resolutions are reused, in seconds. `0` forces a refresh. |
| `SQUAD_ROOM_WORDS` | `500` | Word limit for the room prompt. Must be a positive integer. |
| `SQUAD_TURN_WORDS` | `400` | Word limit for debate turns and grill answers. |
| `SQUAD_FINAL_TURN_WORDS` | `500` | Word limit for the final debate turn. |
| `SQUAD_PLAN_WORDS` | `1200` | Word limit for rebuilt grill plans. |
| `SQUAD_PROMPTS_DIR` | Unset (built-in prompts) | Directory of prompt templates to use instead of the built-in ones. The built-in pack lives in `crates/squad-core/prompts` and ships inside the `squad-core` package. |
| `SQUAD_DATA_DIR` | Linux: `~/.local/share/squad` (or `$XDG_DATA_HOME/squad`). macOS: `~/Library/Application Support/squad` | Where the database, cache and logs live. `--data-dir` overrides it. |
| `SQUAD_LOG_LEVEL` | `info` | `trace`, `debug`, `info`, `warn`, `error` or `off`. |
| `NO_COLOR` | Unset | Any non-empty value turns colour off. An empty value is ignored. |
| `SQUAD_THEME` | `auto` | Any name from `squad theme list`, or `auto`. `auto` asks the terminal for its background colour and falls back to `COLORFGBG`, then to dark. `mono` is the same as `NO_COLOR`. See [Themes and colours](#-themes-and-colours). |
| `SQUAD_BANNERS` | `on` | `on`, `compact` or `off` for the startup banner. Headings inside a contest (Opening, Round 2, Verdict) are one line of text with a quiet rule; `off` drops the rule and keeps the label. |
| `SQUAD_TIPS` | `on` | `on` or `off`; rotate parser-checked composer examples and keyboard tips every 8 seconds while the draft is empty. |
| `SQUAD_FX` | `full` | Animation level: `full`, `lite` or `off`. `lite` is picked automatically only when this is unset. |
| `SQUAD_FX_DEBUG` | Unset | Set to `1` to show the effects-grade tag. |
| `SQUAD_MOUSE` | `on` | `off` stops Squad capturing the mouse, so the terminal's native selection and scrolling work. Read at startup. |

These are read from the environment, but they are not Squad settings:

| Variable | Used for |
|---|---|
| `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `APPDATA`, `LOCALAPPDATA` | Locating the config and data directories. |
| `TERM`, `COLORTERM`, `COLORFGBG`, `SSH_TTY`, `TMUX` | Choosing colour depth, theme and animation behaviour in the TUI. |

Benchmark-only variables, read by `cargo bench` and not used by the app:

| Variable | Default | Meaning |
|---|---|---|
| `COMPOSED_ENFORCE` | Enforced | Set to `0` to report the composed-stream gate without failing. |
| `COMPOSED_SECS` | `300` | Seconds per run of the composed-stream benchmark. |
| `SPIKE_SECS` | `300` | Seconds per viewport in the twelve-stream benchmark. Must be positive. |
| `SPIKE_TERMINAL` | Unset | Set to `1` to draw to a real terminal (120×36 or larger). |

</details>

### 🆓 Try a free roster

Copy [`.env.example.free`](.env.example.free) to `.env` and add an OpenRouter key.
Its Super/Ultra/Nano entrants and separate Ernie judge use free models.
The zero-dollar cap and existing entrant fallbacks remain. Flint v1.0 is no longer
available; the [December 3 recheck](docs/reports/proven-models-2026-12-03-recheck.md)
completed tournament and attack with Ernie, without granting new proof flags.
Startup checks, repairs and retries consume requests; the 20/minute limit still applies.
Accounts with $10 or more in credits get 1,000 free requests/day.
Using free models is fun, but they are limited and not reliable. `FREE` identifies
them in a mixed room; the startup notice also includes a free judge.

Squad pings every resolved model before opening a room. Successful responses
need visible content, not an exact spelling of “ping”. Paid pings count toward
spend and the daily budget. Passes are cached for 15 minutes per provider,
credential and model, across sessions; failed checks are never cached.
Use `/ping` in a room to check model reachability again.
Plain `squad doctor` stays offline; `doctor --online` checks only the read-only
catalog and key endpoints, without generating billed requests.
`SQUAD_PING=off` or `--no-ping` skips the check;
`SQUAD_PING=force` or `--ping` ignores cached passes.
`SQUAD_PING_CACHE_TTL_SECONDS=900` changes the cache window and
`SQUAD_PING_TIMEOUT_SECONDS=15` changes the per-model timeout (1–60 seconds).
On failure, retry, explicitly continue without failed members, or quit.
A working judge and at least one member are required; contests retain their
own minimum roster sizes. Rate limits are temporary and shown as such.
Headless runs return a structured model failure report and never prompt.

### 🧙 Guided setup and model selection

Quick reference. Every rule is in the full text below.

| ⌨️ Key | Where | Result |
|:--|:--|:--|
| `Enter` | Key screen | Checks the key. |
| `o` | Key screen | Opens the key page (over SSH, Squad prints a link to copy). |
| `↑` `↓` or `j` `k` | Model list | Move. |
| `Space` | Model list | Tick or untick a model. |
| `f` | Model list | Ticks the working free models. |
| `Enter` | Model list | Confirms 1 to 12 members. |
| `r` | Model list | Retries the check. |
| `Esc` | Any setup screen | Goes back. |
| `q` | Model list | Quits. |

| 🚦 Status | What it means | Next action |
|:--|:--|:--|
| `✓ ok` | The model answered. | Free-tier accounts start with working free models selected. |
| `✗ request limit` | A temporary rate limit. | It can be selected explicitly. |
| `✗ not found` | The check failed. | Failed models are unticked; the highlighted row says what to do. |
| `○ needs credits` | The model needs credit. | Press `a` for the credits link. |

<details>
<summary><b>📖 The full setup text: keys, prices, judges, failures and reopening</b></summary>

Run `squad` in a terminal with no key to start guided setup, or use `squad setup`
later. One free-to-create OpenRouter key runs both free and paid models. Paste it
into the masked field; Enter checks it, `o` opens the key page, and Esc opens **Quit setup** choices (Enter keeps editing).
Over SSH, Squad prints a link to copy instead. No key or roster is saved until
model selection is confirmed; the saved file is private to its owner. Key entry
shows that destination and its privacy before you save. Deliberate setup or
recovery quit exits successfully, says what was kept or left unchanged, and tells
you to run `squad` again when ready. Ctrl+C remains an interrupt with exit 130.

The next screen checks the candidates before listing them. Free-tier accounts
start with working free models selected. Other accounts can scan free models
alone or explicitly approve tiny paid probes against the daily budget.
Move with arrows or `j`/`k`, toggle with Space, select working free models with
`f`, and confirm 1–12 members with Enter. `r` retries, Esc goes back, and `q`
quits. Free models are listed first and paid models below, each marked `FREE` or
`PAID` with a status (`✓ ok`, `✗ not found`, `✗ request limit`, `○ needs credits`); the
highlighted row shows the full model name and what to do about a failure, and the
screen always shows how many of the 12 allowed are ticked. Model identifiers are
labelled `OpenRouter ID:`. Paid rows show an estimated typical-reply cost, based on
500 input and 500 output tokens, or say when no price is available. The selected
paid models' estimates are summed; they are estimates rather than final charges.
Change the daily budget before setup with, for example, `SQUAD_DAILY_MAX_USD=5 squad`.
Ticked paid models are
called out in one summary of free and paid selections, because every message to a
paid model is charged to your OpenRouter credits. If only paid models answered,
the picker highlights a usable paid row without ticking it and offers Space to
tick it, `r` to retry, or `q` to quit. A one-member selection explains that chat
works, tournaments need three entrants, and debates need two speakers plus a judge.
Failed models are unticked; a temporarily rate-limited model can be selected
explicitly. A model whose price could not be confirmed (for example when model
checks are off) is also left unticked and cannot be ticked until a retry confirms it,
because a model with an unknown price might not be free. If no model answers, or
none can be ticked, setup says so and offers only retry, going
back to change the key, and quit. A debate needs a judge that is not debating: when
you tick two models and another model answered, the picker says which one will judge
("ernie will judge debates; it is not in the room"), and when none is left the debate
stops with "A debate needs a judge that is not debating. Add a third model with
/models." After you confirm, the next screens say where the
key and members were saved; the file is readable only by you. The setup screens use
the same frame, colours and key hints as the room, and read the same in the mono and
16-colour themes because the words carry the meaning. `/models` in a room opens the same picker after saving and
closing active room workers, then reopens the room with the selected roster.
New room members say “ready”; zero scores, quotes and unused usage counters stay
hidden. On a later failed model check, the screen groups affected member names by reason
and shows the available actions:

- **Enter/r: Retry** (selected by default).
- 🤖 **m: Choose different models** in setup here; quitting setup exits directly.
- 🚨 **c: Continue without failed members**, when enough working models remain.
- 🚨 **a: Show the credits link**, when OpenRouter reports a credits failure; Enter/Esc returns.
- **q: Back**; Esc goes back one step; `?` opens help.

Scan failures distinguish overloaded, unavailable, rejected, timed-out and
unreadable responses. Only an explicit negative-balance response says the account
blocks all models, including free ones. A generic credits error describes the
failed request. Unknown errors retain their numeric code and available next steps.
Debate verdicts name the judge; expanded details retain the model identifier.
Non-interactive commands never run setup: configure the key with `squad setup`
in a terminal first. `squad models` remains the read-only cache inspector.

</details>

### 🔎 Free model catalog

`squad catalog` lists free models that support tools; `squad catalog --refresh`
ignores the one-day cache. It fetches OpenRouter's public
[models list](https://openrouter.ai/api/v1/models) for availability and zero prompt
and completion prices, and [Squad's catalog](https://github.com/shoemoney/squad/blob/main/catalog.json)
for notes, ordering, judge suggestions and hides. New eligible models appear even
without a repo entry. Neither GET sends a key or user data; the user agent is
`squad-catalog`. Each fetch has a three-second deadline. Offline, Squad uses the
last good copy, then its built-in snapshot. `squad doctor` shows the local status.

Set `SQUAD_CATALOG=off` in your selected config file or environment, or pass
`--no-catalog-update`, for zero catalog update requests, including with `--refresh`.
A daily GitHub Action proposes catalog changes as a PR for review.
See [catalog behavior and integration](docs/model-catalog.md).

Model checks: `squad doctor` is offline, and `squad doctor --online` only checks
read-only catalog and key endpoints. Use `/ping` in a room for model probes, which
may be billed. Headless startup discloses failed checks and uses available members;
a rate-limited ping does not mark a model dead. See [costs](docs/costs.md) for what
cost confirmation and the daily cap guarantee.

## 📚 Reference manual

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Everything below is reference. Open what you need.

### 🔒 Privacy and blind steps

Squad keeps each member's private history separate. Here is who sees what.

<details open>
<summary><b>Who sees what, and the blind steps</b></summary>

| Who | Sees |
|-----|------|
| **You** | Everything in the room, plus scores, verdicts and reports. |
| **Each member** | Its own private history: what was sent to it or quoted to it. |
| **Question-first answerers** | Their own answer and your question. Answers from the other members stay hidden from them. |
| **Tournament entrants** | Only their own prompt, their own answers and their own per-round result. |
| **Census, crosscheck, survey and probe members** | Anonymised steps. Authorship is hidden from the members doing the work. |
| **Debaters** | Round scores never enter their history before the verdict. Scores are addressed to you. |

**Blind steps** are the places where members work without seeing each other:

- **Question-first collection.** Each member answers without seeing the others' answers.
- ⚖️ **Tournament rounds.** Labels are reshuffled every round. The judge sees anonymised labels, and nobody sees who wrote what until the results come in.
- **The four new modes.** Census, crosscheck, survey and probe run anonymised steps. Their reports are for you. They are not copied into member histories.

Model output cannot run commands, change settings, route messages or grant visibility. The router enforces those limits, not the prompts.

Exports show only what you can see. See [Export](#-export).

</details>

### 🎯 Question-first picks

<details>
<summary><b>The flow, wrong-pick feedback, cancelling and restart</b></summary>

Question-first is a way to let members answer first, then choose who debates or who gets grilled.

**Start one:**

- 🥊 `$debate` plus a question, with `@all` or with **three or more** named members. Two named members is the direct debate form instead.
- `$grill` plus a question, with `@all` or with **two or more** named members.

**The flow:**

1. **Collect.** Each addressed member answers, as an ordinary reply. Those answers are charged as they arrive and show on the spend bar.
2. **Ask.** Once every addressed member has answered, failed or been stopped, Squad asks you to pick. The banner reads `CHOOSE YOUR DEBATE BROS` for a debate, or `CHOOSE WHO GETS GRILLED` for a grill.
3. **Pick.** A debate needs exactly **two** members. A grill needs exactly **one** leader. For a grill, every other answerer becomes a griller.
4. **Run.** A picked debate asks for judging by default. It uses your original question as its topic.

Squad needs **at least two answers** before it asks for a pick. With fewer, the contest fails with `Not enough answers to start. {n} of {m} members answered.`

**Eligible picks** are the members whose answers came in. A member that failed or was stopped cannot be picked.

**Using the room while a pick is pending.** You can keep using the room.

- A message with words in it goes to the room as an ordinary message.
- ⚖️ A message made only of `@nicks` is read as a pick. `@all`, `@judge` and `@me` do not count as picks.

**Wrong-pick feedback.** Nothing is committed when a pick is wrong, and the pick stays pending.

| What you send | You see |
|---------------|---------|
| The wrong number of names | `Pick exactly two of: <eligible>.` (debate) or `Pick exactly one of: <eligible>.` (grill) |
| A member who did not answer | `@<nick> did not answer, so it cannot be picked.` |

**Cancelling.**

- 🧪 Press `Esc` twice within 2 seconds while a contest is active. The first press shows `Press Esc again within 2 s to stop the active contest.`
- Or send `/stop` with no nick.
- Either way the selection ends as `STOPPED` with the reason `pick_cancelled`.
- `/stop @<nick>` does not cancel a pick.
- Answers already given stay in the transcript and in members' histories.

**Restart.** A pending pick is saved in the database, so it comes back when you resume the session with `squad -r`. No timer ends a pending pick.

**Collection costs come first.** The answers are charged before the pick. The preflight for the debate or grill runs after the pick, and it counts what is left of today's cap at that moment. The answers are not counted again in the contest estimate.

**Export.** Export a question-first debate with `/export debate <contest-id>`, or a question-first grill with `/export grill <contest-id>`.

</details>

### ⚖️ Judging and cases

<details>
<summary><b>Judge, cases and standalone rulings</b></summary>

**Judging is optional.** A debate can have a judge. The judge scores each numbered round with its own `judge.round` call, then gives a final verdict. The preflight counts every one of those calls.

- ⚖️ Summon the judge with `@judge` in a message.
- ⚖️ Use `/judge [debateId]` to ask the judge about a debate.

**A case** is standalone judging. You quote one or more messages, ask your question, and address `@judge`.

- ⚖️ The judge sees only your quotes and your question. It never reads a member's history.
- Every case is fresh. It never reuses a member's reply work.
- ⚖️ A `@judge` message with no quote is refused: `Quote at least one message for @judge to rule on.`

</details>

### 🛟 Recovery after a crash or restart

<details>
<summary><b>What survives a crash</b></summary>

- **Every change commits in one transaction.** After a crash you get all of a change or none of it. Notifications go out only after the commit.
- **Work that was running goes back to the queue.** If the provider was never called, that attempt does not count. If it was called, it counts.
- **Money stays reserved until it is known.** A call that may have been billed keeps its reservation until its real cost arrives. See [Unknown costs](#-unknown-costs).
- 💾 **An interactive `squad -r` picks up unfinished work** in the selected session and carries on from where it stopped.
- **A one-shot `squad send` leaves unfinished work alone.** That work waits until you resume that session interactively with `squad -r`.
- **Only one process can open a room.** A second one stops with `Room main is already open in another squad process (pid N).` Read-only export still works while the room is locked.

</details>

### 🔁 Regeneration

<details>
<summary><b>/regen rules</b></summary>

Regenerate a reply when you want a fresh take on it.

- `/regen` targets the **most recent** reply that has not been superseded. If that reply came from a contest, Squad refuses (see below).
- `/regen <messageId>` regenerates the reply you name.
- The old reply is marked as superseded and left out of history. The new reply comes from the same member.
- Your own messages are never edited.
- 🧪 Contest replies are refused: `Contest replies cannot be regenerated`. Only ordinary replies can be regenerated.
- A reply that is already superseded cannot be regenerated again.

</details>

### 📤 Export

Export a room or a contest as Markdown. You can do it from inside the room or from your shell.

<details>
<summary><b>Scopes, flags and guarantees</b></summary>

**In the room:** `/export room`, or `/export <scope> <contest-id>`. Squad asks for a path, pre-filled with `squad-export.md`. It never overwrites an existing file.

**From the shell:** `squad export room`, or `squad export <scope> <contest-id>`.

- With no `-o`, the Markdown prints to stdout.
- With `-o <file>`, Squad writes the file and prints its path. **This overwrites the file if it already exists.**

| Scope | Needs an ID? | Exports |
|-------|--------------|---------|
| `room` | No | The whole current room. |
| `debate` | Yes, the contest ID | One debate. A question-first debate uses this scope too. |
| `grill` | Yes, the contest ID | One grill. A question-first grill uses this scope too. |
| `tournament` | Yes, the contest ID | One tournament. |
| `census` | Yes, the contest ID | One census run. |
| `crosscheck` | Yes, the contest ID | One crosscheck run. |
| `survey` | Yes, the contest ID | One survey. |
| `probe` | Yes, the contest ID | One probe. |
| `forge` | Yes, the contest ID | Winning original or fusion. |
| `forecast` | Yes, the contest ID | Pooled probability, spread and cruxes. |
| `decide` | Yes, the contest ID | App-computed totals and sensitivity. |
| `negotiate` | Yes, the contest ID | Hypothetical table transcripts and negotiation playbook. |
| `blow_it_up` | Yes, the contest ID | Ranked surviving findings. |
| `negative_nancy` | Yes, the contest ID | Ranked failure reasons with member/round provenance and the full revised plan. |
| `readback` | Yes, the contest ID | Revised spec and open ambiguities. |
| `debug` | Yes, the contest ID | Differential, selected tests, results and report. |
| `trace` | Yes, the contest ID | Cited brief, numbered packet, claim ledger and verifier evidence. |
| `rank` | Yes, the contest ID | Bradley–Terry order and cycle audit. |
| `tune` | Yes, the contest ID | Held-out winner, diff and reusable suite. |
| `bass_ackwards_prd` | Yes, the contest ID | Saved dependency-ordered PRD. |

Good to know:

- 📤 Exports are built from **one committed snapshot**, so they are consistent.
- Only **accepted, human-visible** content is written.
- 📤 Only the **current room epoch** is exported. After `/clear`, older content is gone from exports.
- 🗄️ `squad export` reads the database read-only. It never takes the room lock, so it works while the room is open in another process.

</details>

### 💾 Storage

Each session lives in its own SQLite file.

<details>
<summary><b>Paths, permissions and the 1 GiB ceiling</b></summary>

| What | Where | Permissions |
|------|-------|-------------|
| Data directory | Linux: `~/.local/share/squad` (or `$XDG_DATA_HOME/squad` if that is an absolute path). macOS: `~/Library/Application Support/squad` | `0700` |
| Database | `sessions/<session-id>/squad.db` inside the data directory | `0600` |
| Write-ahead and journal files | `sessions/<session-id>/squad.db-wal`, `sessions/<session-id>/squad.db-shm`, `sessions/<session-id>/squad.db-journal` inside the data directory | `0600` |
| Room lock | `sessions/<session-id>/main.lock` inside the data directory | `0600` |

- Point Squad somewhere else with `SQUAD_DATA_DIR=<path>` or `--data-dir <path>`.
- 🗄️ The database runs in WAL mode with full sync, so committed writes survive a crash.
- Squad creates the data directory as `0700`, and sets it back to `0700` when the room opens.
- 🗄️ Credentials never go into the database.
- 🆓 **Storage ceiling:** the database is capped at **1 GiB** of live pages (free pages left by deletes do not count). Once it holds that much, new generation is refused with `STORAGE_LIMIT`: `Storage limit reached. History is preserved: export it with `squad export`, then free space with /clear.` This covers user messages that would start model work, confirmations, picks, judge requests, census continues, retries and regens. **Still available:** reading history, `squad export`, `/clear`, assignments and slash commands, `squad doctor` and `squad models`. `/clear` frees space (the database is compacted afterwards).

</details>

### 🧹 `/clear`

`/clear` wipes the room's conversation. It is the only operation that deletes room content.

<details>
<summary><b>What is deleted, reset, kept and cancelled</b></summary>

- 🧪 **Deleted:** messages, history, contests, cases, work and scores.
- 🗄️ **Reset:** the stored contest variables go back to their configured defaults.
- 💸 **Kept:** your spending totals and unknown-cost counts. `/clear` does **not** reset today's spend.
- **Released:** reservations for calls that never started. Calls already started keep theirs until their costs arrive.
- **Cancelled:** queued and running work. Late results cannot land in the cleared room.
- 🗄️ **Compacted:** the database runs `VACUUM` afterwards to shrink the file. If that fails, it is retried on the next write.

</details>

### 🚧 The daily cap and `DAILY_MAX_REACHED`

`SQUAD_DAILY_MAX_USD` sets the daily cap. The default is `$150`.

<details>
<summary><b>When Squad refuses, and the exact message</b></summary>

Squad refuses new spending when either of these is true:

- 💸 actual spend has already reached the cap, or
- actual + pending + the new reservation would go over the cap.

Squad reads the cap when it starts, so restart Squad after you change it.

**What you will see, and where:**

| Where | Message |
|-------|---------|
| Any refusal: debate preflight, contest preflight and confirm (census, crosscheck, survey, probe, tournament, grill), ordinary reply, executor start | `DAILY_MAX_REACHED` with `Daily max of $X reached. Raise SQUAD_DAILY_MAX_USD or wait until tomorrow.` followed, when the amounts are known, by ` (Spent $S today; this request needs up to $Z reserved.)` |

`$X` is the cap, `$S` is what you have spent today, and `$Z` is what this request needs reserved. Existing reservations also count toward the cap.

**In-flight calls finish.** A call that has already started runs to completion, and its cost is counted when it is reported. Only queued calls that have not been sent yet are refused.

</details>

### 📅 Local days and the ledger

- **"Today" is your machine's local calendar day.** The totals are keyed by that date (`YYYY-MM-DD`).
- **Rollover.** When a new day starts, the totals start at zero. A reservation that has not started moves to the new day when its call starts. A call that has already started keeps the day it started on.
- 💾 **Per session.** Each session keeps its ledger in `sessions/<session-id>/squad.db`. Resuming a session preserves its totals; a fresh session has its own ledger.

### 🔍 Unknown costs

A delayed receipt can replace a pending hold while the room is open or when it is resumed with `squad -r`. Failed and cancelled calls keep their original billing day. Charges whose cost remains unknown stay reserved.

Sometimes a call finishes but its cost never arrives.

<details>
<summary><b>How an unknown cost is reconciled</b></summary>

1. Squad asks OpenRouter's generation lookup for the call's cost.
2. If the lookup gives a cost, the reservation becomes the actual cost and the call is settled.
3. If it does not, the call stays **unknown**. Its reservation stays on the books, it is counted, and the spend bar shows `~` and `· N unknown`.
4. `squad doctor` reports the count, as `unknown-cost calls: N`, with `unreconciled charges (~)` when the count is above zero.

Unknown costs are never treated as zero. When a cost shows up later, the reservation turns into the actual cost and the unknown count goes down.

**A call with no generation id was never billed.** If a call fails before OpenRouter returns a generation id (an HTTP error before streaming, a network error) or is stopped before one arrives, there is nothing to look up and nothing to pay. Squad releases its reservation immediately, and it is not counted as unknown. Only a call that has an id and whose cost lookup fails stays reserved as unknown.

</details>

### 🌍 Supported platforms and terminals

| Platform | Setup route |
|---|---|
| macOS arm64 | Homebrew. Xcode Command Line Tools are required. |
| Linux x64 | `apt-get` or `dnf`. |

`./setup.sh` stops with a clear message on any other platform. For what has been checked in which terminal (kitty, xterm and tmux on Linux; nothing yet on macOS terminals or Windows), see [docs/terminal-support.md](docs/terminal-support.md).

<details>
<summary><b>Terminal requirements</b></summary>

Terminal requirements:

- 🖥️ At least **80 columns by 24 rows**. Smaller windows show `Terminal too small` until you resize; your draft is kept.
- `TERM` must be set and must not be `dumb`.
- 🎨 Colour follows `NO_COLOR`, `SQUAD_THEME`, `COLORTERM` and `TERM`. `squad doctor` reports the colour level and the terminal size.
- 🎨 With `NO_COLOR` set (or `SQUAD_THEME=mono`), the room draws no foreground or background colours.
- ⌨️ Ctrl+C inside the room cancels running work and keeps its recovery menu open; when idle it quits and exits `0`. A SIGINT sent to the process exits `130`. Both leave the alternate screen, show the cursor and turn raw mode off.
- 🖥️ A terminal that closes mid-reply sends SIGHUP, which ends the process without a clean room shutdown. The unfinished replies stay queued in the database, and the next start runs them again.

</details>

## 🔧 Troubleshooting

![A rejected fixture key leads to a visible masked replacement and prior-key explanation, a labelled scan wait cut, then a working free roster; the repair story and reading holds remain in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.](docs/media/v0.8.0/failure.gif)

A rejected fixture key leads to a visible masked replacement and prior-key explanation, a labelled scan wait cut, then a working free roster; the repair story and reading holds remain in a shorter canvas. Squad v0.8.0; offline fixture; recorded 2026-12-02. Round-seven finishing pass of the verified v0.8.0 binary; synthetic responses and votes, masked fixture keys, no paid calls or real credentials. Opaque raster excerpts, labelled cuts, no speed changes.

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

| You see | What to do |
|---|---|
| Installer `download failed` / HTTP 404 | Check the tag at GitHub Releases; use `--version v0.8.0` for stable or `--version v0.9.0-beta.1` for the beta. Check connectivity and proxy settings, then retry. The existing binary is kept. |
| Installer directory is not writable, or `squad` is a directory | Use `--dir "$HOME/bin"` and add it to PATH as printed. The installer never needs sudo. Move an obstructing directory aside before retrying. |
| `squad: command not found` after installation | Apply the printed `export PATH=...` line in this shell, or run `"$HOME/.local/bin/squad" --version` directly. |
| `Missing cargo`, `Missing tmux` or `Missing python3` in a demo tool | These are developer/demo prerequisites, separate from the binary install. Follow [the offline fixture](docs/offline-fixture.md) or [walkthrough](docs/demo/walkthrough.md); omit `--tmux` for an ordinary terminal. |
| `OPENROUTER_API_KEY is required. Add it to .env or the process environment.` | Add the key to `.env`, or export it in your shell. Remember that a process variable wins over the file. |
| `Configure 1 to 12 members with SQUAD_MODEL_<NICK>.` | Add at least one `SQUAD_MODEL_*` line, and no more than 12. |
| `Invalid member nick...` or `Reserved member nick...` | Use a lowercase nick that is not `me`, `all`, `judge`, `system` or `squad`. |
| `Unknown OpenRouter model in SQUAD_MODEL_<NICK>: <slug>.` | Check the slug in OpenRouter, or use a `~` alias. |
| `Room main is already open in another squad process (pid N).` | Another Squad is using the room. Close it. `squad export` still works while the room is open. |
| `Data directory is not writable: <path>.` | Fix the permissions, or point `SQUAD_DATA_DIR` or `--data-dir` somewhere writable. |
| `Daily max of $X reached. Raise SQUAD_DAILY_MAX_USD or wait until tomorrow. (Spent $S today; this request needs up to $Z reserved.)` | Today's spend plus the reservation would pass `SQUAD_DAILY_MAX_USD`. Use a cheaper setting, or raise the cap. |
| `Confirmation required. Re-run with --yes in noninteractive mode.` | Add `--yes`, or run the command in a terminal. |
| `Cannot read environment file: <path>.` | Check the file exists and is readable. |
| `Terminal too small: WxH. Required: 80×24.` | Resize the terminal window. |

Run `squad doctor` first. It checks most of these in one place. For rate limits, a bad key, a catalog outage and a too-small terminal, step by step, see the [onboarding checklist](docs/onboarding-checklist.md#when-something-goes-wrong).

Logs are written to `<data directory>/logs/squad.jsonl`. The file is created with mode `0600`. Use `SQUAD_LOG_LEVEL=debug` for more detail.

## 🧪 Known limitations (beta)

The first start of v0.8.0 upgrades the database schema from version 23 to 26 in one step, with no downgrade path. A v0.7.0 build cannot open the upgraded database; copy your data directory before upgrading.

Stable v0.8.0 was released on 2026-12-02. Its historical release-candidate evidence is retained. Offline checks and captures are recorded in [the RC report](docs/reports/v0.8.0-rc1/report.md). The first three are the ones most likely to surprise you.

- 🖥️ **Terminals:** builds exist for macOS arm64 and Linux x64 only. Real-terminal checks cover kitty and xterm on Linux and tmux on Linux; everything else (macOS Terminal.app and iTerm2, other Linux terminals, Windows, SSH, screen readers) is **unverified**. The per-feature matrix, with how and when each cell was checked, is in [docs/terminal-support.md](docs/terminal-support.md). Key bindings follow the table in [Keyboard](#-keyboard-tui) and may differ in terminals that do not pass Ctrl, Alt or function keys through.
- 📋 **Clipboard is not confirmed:** `Ctrl+Y` sends an OSC 52 copy request and says so; whether text reaches your clipboard depends on your terminal. `/save` and `/export` write files instead. No host clipboard delivery has been tested in any terminal.
- ⌨️ **Shift+Enter** inserts a newline only in terminals with the kitty keyboard protocol. Elsewhere it sends the message; use `Ctrl+J` or `Alt+Enter`.
- 🆓 **Free models are limited:** OpenRouter rate-limits free models and some answer slowly or not at all. Squad checks them before the room opens and shows rate limits as temporary, but a model that passed can still fail later. Retry the reply, or pick another model with `/models`.
- **`/set NAME value` leaves its notice open** and it swallows typing until you press `Esc` once.
- 🎬 **Recordings:** the peer-voted tournament clip is v0.7.0 and the hero, debate, tournament, palette, help and light-theme clips are v0.5.0, all **offline-fixture** output (synthetic answers, dated 2026-11-29 for the v0.5.0 ones). The other mode clips are live recordings on v0.1.x and v0.2.x (each caption names its version) and the scripted-rehearsal clips predate v0.3.0, so the screens differ from the current UI. Index: [docs/demo.md](docs/demo.md).
- 💸 **Costs are estimates until the provider reports usage.** The reserve is an upper bound, and a call whose cost never arrives stays reserved and is marked unknown (`~`); see [Unknown costs](#-unknown-costs).
- 💾 **One self-contained SQLite store per session** under `sessions/<session-id>/`. An older Squad binary cannot see sessions created by 0.3.0 or later, and the store is capped at 1 GiB; see [Storage](#-storage).
- **Breaking changes can land before 1.0.** Read [CHANGELOG.md](CHANGELOG.md) when you upgrade.

## 📍 Roadmap

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

| | Release | What it brings | Date |
|:--:|:--|:--|:--|
| ✅ | **v0.1.0** | Seven contest modes, Linux x64 and macOS arm64 binaries, Homebrew formula | 2026-11-25 |
| ✅ | **v0.1.1** | Default daily cap raised to `$150`; live-failure fixes on the default roster; keyboard reachability | 2026-11-26 |
| ✅ | **v0.1.2** | Built-in MCP server, composer typeahead, rotating TIP line, instant startup checklist, parallel roster resolution | 2026-11-26 |
| ✅ | **v0.1.3** | Milestone audit evidence, hero and survey and probe GIFs, PTY test hardening, structured-judge fixes. Released via Homebrew (`shoemoney/tap/squad`) and GitHub Releases | 2026-11-26 |
| ✅ | **v0.2.0** | Eleven new modes: `$forge`, `$decide`, `$blow_it_up`, `$readback`, `$forecast`, `$tune`, `$rank`, `$bass_ackwards_prd`, `$trace`, `$debug`, `$negotiate`. Measured live on the default roster | 2026-11-27 |
| ✅ | **v0.2.2** | `/save`, a working indicator, composer clears on send, daily-cap and stuck "awaiting ruling" fixes | 2026-11-29 |
| ✅ | **v0.3.0** | Context help (`F1`, `?`, `/help`), **breaking:** a bare `squad` starts a new session and `squad -r` resumes, per-session stores, offline fixture | 2026-11-29 |
| ✅ | **v0.4.0** | Retryable failed-reply cards, pinned outcome bar, `squad sessions`, readline keys, typed recovery text, paste to the focused field | 2026-11-29 |
| ✅ | **v0.5.0** | `Ctrl+P` command palette, help that answers first, `SQUAD_THEME` (auto, dark, light, mono) with colour-depth and `NO_COLOR` handling, a composer that grows with its draft, one lifecycle per contest, answer-first `/save` files for all modes available in that release | 2026-11-29 |
| ✅ | **v0.6.0** | `@perplexity` as the seventh default member with search-aware budgets and cited sources, one panel frame for every screen, retry and recovery fixes, versioned CLI JSON records, private exports | 2026-11-30 |
| ✅ | **v0.7.0** | Guided free first run, model checks before the room opens, a live free-model catalog, peer-voted tournaments, `squad_ask` over MCP, an in-room session picker, and the fix for a vanished terminal leaving Squad spinning | 2026-12-01 |
| ✅ | **v0.8.0** | Three-choice guided start, Now what? after contests, Write the PRD at any step, expert mode (Ctrl+G), Negative Nancy (`$why_it_fails`), 19 colour themes and five direct MCP review tools | Stable, 2026-12-02 |

| 🚧 | **v0.9.0-beta.1** | Round-seven through round-ten repairs; retained drafts, task help, reader details and human headless results | Prerelease; independent acceptance required |

The full history is in [CHANGELOG.md](CHANGELOG.md).

## 🔓 Public repository

Squad is public. The repository is `github.com/shoemoney/squad`, and it has been built in public from day one under decision **D61**. The code is licensed under Apache-2.0.

Release binaries are published from tagged releases on [GitHub Releases](https://github.com/shoemoney/squad/releases) and through Homebrew; see [Quick start](#-quick-start). You can always build from source.

D71 fixes the shared-engine script build order: debate, grill, census, crosscheck, tournament, survey, then probe. The [Contests contract](docs/prd/08-contests-debate-tournament-grill-census-crosscheck-survey-probe.md) owns the moves and scripts; [M5](docs/prd/milestones/M5-contests-seven-modes.md) tracks their phases.

## 🧪 Development checks

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

CI runs these on macOS and Ubuntu. Trusted pushes can use the project's own Linux and ARM Mac workers; pull requests use GitHub-hosted machines. See [automatic CI and runner operations](docs/ci.md) for setup, isolation and hosted fallback. Run the commands below from the repository root with the pinned toolchain from `rust-toolchain.toml`.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --workspace --locked
cargo test --workspace --locked
cargo nextest run --workspace --locked
cargo test --workspace --doc --locked
shellcheck setup.sh scripts/*.sh
./scripts/test-setup.sh
```

`python3 scripts/test-stock-machine.py` runs native installer and user-entry checks with a fresh HOME, `/bin/bash` and `PATH=/usr/bin:/bin:/usr/sbin:/sbin`. CI runs it on macOS and Linux; `--seed-missing-tool` must fail. `./scripts/test-setup.sh` runs the installer against a closed `PATH` with mock tools. It checks that the installer does not change the host.

The workspace denies `unsafe` code and treats Clippy warnings as errors.

`crates/squad-cli/tests/pty.rs` runs the real `squad` binary in a pseudo-terminal against a loopback OpenRouter fixture. It covers a streamed `@all` round trip, Ctrl+C and SIGINT exits, terminal restoration (alternate screen, cursor, mouse, paste and raw mode), a hangup during a streaming reply followed by recovery on the next start, the missing-key message, the too-small terminal screen and `NO_COLOR`. It needs no network and no real key. Run it alone with `cargo test -p squad-cli --test pty`. It is Unix-only. The canonical PTY audit also completes a question-first judged debate, checks commands, recipient recall, search, quote selection, regeneration and export, then stops work and recovers a hangup before verifying terminal restoration.

## 🤝 Contributing

Squad is built in public at [github.com/shoemoney/squad](https://github.com/shoemoney/squad). Before you open a pull request, run the [development checks](#-development-checks) above from the repository root with the pinned toolchain.

### 🍎 Testing on macOS

macOS arm64 is supported. From a dev box, run the offline gate on hueb with:

```bash
ssh shoemoney@192.168.1.3 '~/squad-runner/run-gate.sh fix/v0.8.0-macos-gate'
```

Push the ref first. The runner fetches it and runs formatting, Clippy and the
full suite with default test parallelism. It prints totals, elapsed seconds and
its log directory (`~/squad-runner/logs/`). It raises the file limit and disables
incremental output; one target directory is reused and pruned below 60 GiB free.
For local testing, use the development checks above; if Squad warns about a low
file limit, run `ulimit -n 1024` before starting it again.

## 📜 Notices

Squad embeds two FIGlet fonts, **Standard** and **Small**, for its banners. They are unmodified copies from the figlet-rs 1.0.0 distribution. The original FIGlet project is licensed under **BSD-3-Clause**. The credits are in [NOTICE](NOTICE), and the full licence text is in `crates/squad-core/src/banner/fonts/LICENSE-FIGlet.txt`.

## 📄 Licence

[Apache License 2.0](LICENSE)

<div align="center">

<img src="docs/media/divider.svg" alt="" width="100%">

**Many minds, one room, zero consensus anxiety.** 🎙️🔥

🏆 ➜ 💣 ➜ 🚢 ➜ 💁 ➜ 📋

<sub>Built with Rust, Ratatui and a healthy fear of surprise invoices. Star the repo if a judge ever ruled in your favour. ⭐</sub>

<sub>[⬆️ Back to the top](#top) · [🚀 Quick start](#-quick-start) · [🧱 Architecture](#-architecture) · [🐛 Open an issue](https://github.com/shoemoney/Squad/issues)</sub>

</div>

## Accessibility and scripting

Use `squad send --file message.txt --json` or `squad run plan --file goal.txt -o service-prd.md`
without opening the TUI. `--quiet` suppresses human output; JSON records carry
`schemaVersion: 1`. SIGINT cancels with exit 130; budget refusal uses 6 and
partial results use 1. `NO_COLOR`, `SQUAD_FX=off`, `SQUAD_REDUCED_MOTION=1`, and
`LC_ALL=C` control colour, motion and ASCII presentation. `TERM=dumb` and
redirected terminals receive headless alternatives. `--plain` / `SQUAD_PLAIN=1`
prevent fullscreen startup; interactive linear menu wiring is still pending.
See [Accessibility and scripting](docs/accessibility-and-scripting.md) for all
commands, schemas, exit codes, tested fixture examples and the menu integration handoff.
