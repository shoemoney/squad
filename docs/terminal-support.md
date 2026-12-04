# 🖥️ Terminal and platform support

[Install](install.md) · [First session](getting-started.md) · [Accessibility and scripting](accessibility-and-scripting.md)

## 🧰 Before you open the room

- 📦 Use the macOS Apple silicon or Linux x64/glibc release. [Installer support](install.md#-before-you-start) is separate from terminal qualification.
- 📐 Make the window at least **80×24**.
- ⌨️ Give the interactive room a terminal on stdin and stdout. Use headless commands for pipelines.
- 🔎 Check `squad --version`; old screenshots and terminal reports do not certify a newer binary.

## 📊 Evidence grid

This page separates code-supported behavior from dated execution evidence. No native terminal emulator was freshly driven in this Linux documentation pass.

| Environment | Evidence | What it proves / limits |
|:--|:--|:--|
| 🐧 Debian and Fedora containers | [Fresh install matrix](install-proof/README.md) | Published binaries execute version/help and offline diagnostics; no interactive emulator qualification |
| ⌨️ Automated PTY | [Branch tests](../crates/squad-cli/tests/pty.rs) | Contracts for startup, keys, resizing, colour and restoration exist; read in this pass, not freshly run |
| 🐱 Linux kitty and xterm | [UX round 3](reports/ux-rounds/round-3.md) and [round 4 terminal qualification](reports/ux-rounds/round-4-terminal/README.md), 2026-11-29 | Historical direct-terminal behavior; not a 1.0 qualification |
| 🧱 Linux tmux | [v0.9 keyboard report](reports/v0.9.0-keyboard/) | Historical scoped keyboard evidence; native pointer/clipboard delivery can still vary |
| 🍎 macOS arm64 | [Prior installation transcripts](install-proof/refresh-macos-installer.txt) and [live first-run report](reports/v1.0.0-first-run-live.md) | Installation and a guided live run have evidence; this is not proof for every Mac terminal |
| 🪟 Windows / WSL | No native prebuilt installer target | WSL would use a matching Linux build; no fresh WSL check here |
| 🗣️ Human screen-reader use | No fresh listening session here | Use the [accessibility contract](accessibility-and-scripting.md); do not infer usability from PTYs |
| 🌐 SSH or other emulators | Code paths exist | End-to-end mouse, clipboard, protocol and colour behavior remain environment-dependent |

## 🎛️ What the code supports

| Feature | Behavior | If it does not work |
|:--|:--|:--|
| 📐 Size | At least 80×24; undersized screen asks you to resize and retains room activity | Enlarge the window; follow its cancel/exit footer |
| 🎨 Colour | Nonempty `NO_COLOR` or `SQUAD_THEME=mono` disables colour; `FORCE_COLOR`, `CLICOLOR`, `COLORTERM` and `TERM` also affect capability choice | Run offline doctor and inspect the detected level |
| 🌗 Background | Auto mode uses terminal background response, then `COLORFGBG`, then dark; explicit theme bypasses auto selection | Set `SQUAD_THEME=light` or `dark` |
| 🖱️ Mouse | Capture is enabled by default | `SQUAD_MOUSE=off` permits native terminal selection |
| 📋 Copy | Ctrl+Y sends selected/focused messages through OSC 52; delivery is not acknowledged | Save/export to a file, or use native text selection |
| ↩️ Newline | Ctrl+J or Alt+Enter; Shift+Enter needs keyboard protocol support | Use Ctrl+J, since unsupported Shift+Enter can submit |
| 📥 Paste | Bracketed paste; oversized drafts are refused without inserting the paste | Reduce input or use a suitable headless/file flow |
| 🧹 Repaint | Ctrl+L redraws | Resize and retry repaint if the terminal was disturbed |
| ⏸️ Suspend | Ctrl+Z does not suspend | Exit when idle and resume with `squad -r` |
| ✨ Effects | `SQUAD_FX=full`, `lite`, `off`; SSH affects automatic choice | Choose `SQUAD_FX=off` for fewer effects |

```mermaid
flowchart TD
    A[Choose how to run] --> B{Interactive terminal?}
    B -->|No| C[Use send / export / doctor]
    B -->|Yes| D{At least 80 by 24?}
    D -->|No| E[Resize or use labelled exit]
    E --> D
    D -->|Yes| F[Room with detected capabilities]
    F --> G[Use Ctrl+J if Shift+Enter is unsupported]
    F --> H[Save file if clipboard delivery is unavailable]
```

## 🔎 Diagnose your terminal

```bash
squad doctor
```

> 👀 **You should see:** the detected colour level, terminal suitability and size when available. Offline diagnostics do not validate model availability. A missing key can make the overall check fail while terminal information remains useful.

<details>
<summary>🛠️ Capability and disconnect implementation</summary>

[Capability detection](../crates/squad-tui/src/fx/caps.rs) chooses no colour, ANSI-16, indexed-256 or true colour. True colour can come from `COLORTERM=truecolor`/`24bit` or a `-direct` terminal name; common low-colour names such as `xterm`, `screen` and `tmux` fall back to ANSI-16 unless another override applies. These are output choices, not proof of perceived contrast.

[Terminal lifecycle](../crates/squad-tui/src/terminal.rs) enables/restores terminal modes and watches for disconnects. [PTY tests](../crates/squad-cli/tests/pty.rs) cover shutdown/restoration and healthy idle input. That does not certify every OS driver or emulator. [Layout](../crates/squad-tui/src/layout.rs) defines the minimum; [screens](../crates/squad-tui/src/screens.rs) renders the current resize instruction.

</details>

## 🐛 Report a terminal problem

Include the Squad version, terminal name/version, OS, `TERM`/`COLORTERM`, the affected key and redacted doctor output in [an issue](https://github.com/shoemoney/squad/issues). Never include your `.env` or credential.

**Next:** 🖥️ resize/configure and retry · 📄 use headless output or saved files · 🚪 follow the labelled exit and resume later.
