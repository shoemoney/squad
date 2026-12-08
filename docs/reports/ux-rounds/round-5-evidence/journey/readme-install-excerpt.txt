> 🏁 **What the clip shows, in text** (the terminal is small on a phone): `squad --version` and `squad doctor` pass; `@all` gets six replies; `@member0 @member1 $debate Compare designs @judge` finishes with a verdict card (the fixture scores it 5.00 to 5.00, a tie-break win for `member0`, which is synthetic, not a model's opinion); `/save` writes `Saved Debate result (79 lines) → …`; `/export room` writes `squad-export.md`; quitting prints `Resume this session: squad -r <id>`; `squad -r` brings the room back with the result bar restored.
> 🔍 [View the clip full size](docs/media/squad-demo.gif) · 📋 [Onboarding checklist](docs/onboarding-checklist.md) · 🖥️ [Terminal support](docs/terminal-support.md)

### 🛫 Install in one line

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

No `curl`? Use `wget`:

```bash
wget -qO- https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

It downloads the latest release for your platform, verifies its SHA-256 checksum, and puts `squad` in `~/.local/bin`. No `sudo`, and nothing else is touched. It needs `tar` and `xz`, and supports **macOS on Apple silicon** and **Linux x64** (glibc 2.35 or newer; not Alpine). If `~/.local/bin` is not on your `PATH`, it prints the exact line to add.

Then three steps:

1. **Set your key.** Create an [OpenRouter key](https://openrouter.ai/keys), put some credit on it, and save it as `OPENROUTER_API_KEY` ([copy-paste blocks for Linux and macOS](#key-update)).
2. **Check the setup:** `squad doctor`
3. **Open the room:** `squad`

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
bash install.sh --version v0.6.0
bash install.sh --dir ~/bin
```

Piped, pass options after `bash -s --`:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh \
  | bash -s -- --version v0.6.0
```

`--dry-run` prints what it would do and changes nothing. `bash install.sh --uninstall` removes the binary and leaves your key, config and sessions alone. `bash install.sh --help` lists every option.

</details>

> 🚧 **Honest status:** Squad is an **early beta** (**v0.6.0 is out**; see the banner at the top). All **eighteen** contest modes, the seven originals and the [eleven added in v0.2.0](#-new-modes-in-v020), run end to end against OpenRouter. You need your own [OpenRouter key](https://openrouter.ai/keys) with credit on it. Every cost is measured and sourced in [docs/costs.md](docs/costs.md).

**Jump to:** [Install](#-quick-start) · [Contest modes](#-the-arena-eighteen-contest-modes) · [New modes](#-new-modes-in-v020) · [The room](#-the-room) · [Costs](#-costs-and-the-safety-net) · [MCP](#-mcp-server) · [CLI](#-cli-one-shot-use) · [Config](#-configuration) · [Architecture](#-architecture) · [Manual](#-reference-manual) · [Troubleshooting](#-troubleshooting) · [Known limitations](#-known-limitations-beta) · [Roadmap](#-roadmap)

## 📟 Squad at a glance

> 📱 **On a phone?** Wide commands and tables scroll sideways in this part: swipe → to read the whole line.

Squad is a terminal chat room for several LLMs at once, through [OpenRouter](https://openrouter.ai). Address them with `@nick` or `@all`; **a model only ever sees what was addressed to it**. One Rust binary, a [Ratatui](https://ratatui.rs) UI, one SQLite file, your own key. Nothing runs on a server of ours.
