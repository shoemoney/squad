# 🚀 Your first Squad session

[Back to Squad](../README.md) · [Install first](install.md) · [Pricing and limits](pricing-and-limits.md)

## 🔑 Setup

After the default install, run `squad --version`, then `squad setup`, then `squad` in a terminal at least **80 columns × 24 rows**. `squad setup` opens the key-entry screen and model picker. Bare `squad` also opens setup automatically when no key is configured. Paste your OpenRouter key there, then follow the model picker. Choose free models and a free judge for a first try, and save the roster. Free models still need a key; provider rate limits still apply.

The guided start offers **Build a plan**, **Break something**, and **Just chat**. Choose Build a plan, select Tournament, enter your question and choose participants. Read the checked summary before starting. Cost confirmation uses the displayed approval key; Enter never approves a cost above the confirmation limit.

![Recorded offline setup (v0.9.0 build): masked fixture key and free model roster; synthetic fixture](media/v0.9.0/setup.gif)

This recording, made with the v0.9.0 build, demonstrates the setup flow. No live provider quality or current price is implied.

## 🧭 After the answer

The result offers the next action. Blow it up challenges the saved plan; Patch the holes applies findings; Negative Nancy attacks and rewrites; Write the PRD saves a dependency-ordered document. More actions exposes alternatives. The saved material follows the chain, so you need not paste the previous report back into chat.

## ⌨️ Useful controls

| Control | Effect |
|:--|:--|
| F1 | Context help |
| Ctrl+P | Command palette |
| Ctrl+G | Toggle expert/guided presentation |
| Ctrl+C while working | Cancel current work; follow the resulting recovery choices |
| Ctrl+C while idle | Exit |
| `squad -r` | Resume the newest saved session |
| `squad sessions` | List session IDs |
| `squad modes` | List modes offline without credentials |
| `squad doctor` | Offline configuration checks |

`?` also opens help in room contexts; in an input field it can be literal text. Follow the screen's footer for local controls.

<details>
<summary>Headless use</summary>

Once credentials and a roster are configured:

```bash
squad send '@all What should this release include?' --yes --json
```

`--yes` approves the cost confirmation, not unlimited spending. It only matters for quotes above the confirmation threshold; below-threshold quotes run without it. The daily cap still applies. `--plain` explains headless alternatives; it does not provide a line-oriented version of the interactive wizard. [Scripting details](accessibility-and-scripting.md).

The first paid `squad send` on a fresh data directory prints a one-time notice that the default roster includes `@perplexity` and exits 8 without sending. The next identical call runs.

</details>

## 💾 Sessions and saved files

A bare `squad` starts a new session; `squad -r` resumes. `send` uses the newest session unless you select another. The default data root is `~/Library/Application Support/squad` on macOS and `~/.local/share/squad` on Linux (an absolute `XDG_DATA_HOME` can override the Linux base). `--data-dir` or `SQUAD_DATA_DIR` overrides the root.

Session databases live under `sessions/<session-id>/squad.db`. The reader shows the saved result location. `/save` saves the current result; `/save <path>` chooses a destination. Finished PRDs use a `-prd.md` filename. Keep the full data directory when backing up, after closing Squad.

[Errors and recovery](troubleshooting.md) · [All modes](modes/README.md) · [MCP clients](mcp-clients.md).
