<div align="center">

<img src="docs/media/divider.svg" alt="Divider in the six model seat colors" width="100%">

# 📍 Squad roadmap

**What shipped, what is being finished right now, and what comes after.**

![Latest published release: 0.9.0-beta.1](https://img.shields.io/badge/latest%20release-0.9.0--beta.1-blue)
![Now: 1.0.0 in release qualification](https://img.shields.io/badge/now-1.0.0%20qualification-yellow)
![Plans, not promises](https://img.shields.io/badge/these%20are-plans%2C%20not%20promises-lightgrey)

[⬅️ Back to the README](README.md) · [📜 Changelog](CHANGELOG.md)

<img src="docs/media/divider.svg" alt="Divider in the six model seat colors" width="100%">

</div>

## ⚡ The thirty-second version

| | Where we are | The one-liner |
|:--|:--|:--|
| ✅ **Shipped** | 0.1.0 to 0.9.0-beta.1 | Nineteen modes, the guided chain to a saved PRD, member fail-over, a tool server for coding agents |
| 🔨 **Now** | **1.0.0, release qualification** | Prove it on real models and clean machines, then release |
| ⬜ **Next** | The first releases after 1.0 | Linux ARM64 and static builds; a plain interactive mode |
| ⬜ **Later** | Planned | Local models, coding-plan clients, mixed rooms, media tournaments, a web front end |
| 💭 **Exploring** | Not committed | Sign in with OpenRouter instead of pasting a key |

```mermaid
flowchart LR
    S[✅ Shipped<br/>0.1.0 to 0.9.0-beta.1] --> N[🔨 Now<br/>1.0.0 qualification]
    N --> X[⬜ Next<br/>ARM64 and musl<br/>plain mode]
    X --> L[⬜ Later<br/>seats from anywhere<br/>media, web]
    N -.-> E[💭 Exploring<br/>Sign in with OpenRouter]
```

## ✅ Shipped

Real releases, all published on [GitHub Releases](https://github.com/shoemoney/squad/releases). The latest stable is 0.8.0; 0.9.0-beta.1 is a prerelease.

```mermaid
timeline
    title Squad releases
    2026-11-25 : 0.1.0 first public release
    2026-11-26 : 0.1.1 and 0.1.2 : tool server for coding agents
    2026-11-27 : 0.2.0 : eleven more modes
    2026-11-29 : 0.3.0 and 0.4.0 and 0.5.0 : help, sessions, command palette
    2026-11-30 : 0.6.0 : a seventh default member
    2026-12-01 : 0.7.0 : free path on first run
    2026-12-02 : 0.8.0 : start menu and guided chain
    2026-12-03 : 0.9.0-beta.1 : recovery and fail-over
```

| Release | Date | Theme |
|:--|:--|:--|
| 🥊 **0.9.0-beta.1** (prerelease) | 2026-12-03 | Checked guided recovery, member fail-over, readable saved results |
| 🧭 **0.8.0** | 2026-12-02 | A start menu, and the guided chain: pick a winner, find every reason it fails, fix those, save the PRD |
| 🆓 **0.7.0** | 2026-12-01 | A free path on first run, a live catalog of free models, peer-voted tournaments, a session picker |
| 🔎 **0.6.0** | 2026-11-30 | Perplexity Sonar Pro Search joins the default room |
| 🎹 **0.5.0** | 2026-11-29 | Ctrl+P command palette and a composer that grows with your draft |
| 🧰 **0.4.0** | 2026-11-29 | Readline keys, `squad sessions`, a `doctor` that names the next step |
| 🆘 **0.3.0** | 2026-11-29 | Context-sensitive help on F1 |
| 💾 **0.2.x** | 2026-11-27 to 2026-11-29 | Eleven new modes, `/save`, a working indicator |
| 🔌 **0.1.x** | 2026-11-25 to 2026-11-26 | First public release with seven modes; the built-in tool server; typeahead for members, modes and commands |

## 🔨 Now: 1.0.0, release qualification

1.0.0 is built and being proven. It is **not released**. "Done" means every box below is true.

- [ ] 🥊 Every one of the 19 modes completes and saves a result on real free models
- [ ] 🧑‍💻 A stranger on a fresh machine gets from install to a saved result
- [ ] 🧪 Every feature has an end-to-end test, with a coverage table that has no gaps
- [ ] 📦 Installers verified on clean macOS and clean Linux
- [ ] 🚦 CI green on both platforms

```mermaid
flowchart LR
    I[Install on a clean machine] --> F[squad opens setup by itself]
    F --> K[Key checked, roster chosen]
    K --> C[Guided chain, price quoted at every paid step]
    C --> R[(Saved result)]
    R --> G{{1.0.0 release}}
```

| 🎁 What you get | 📊 Status |
|:--|:--|
| Running `squad` on a fresh machine opens setup by itself, with masked key entry | In qualification |
| A likely and a maximum price before every paid step; Cheap, Mid and Premium presets | In qualification |
| Setup saves your key only when you finish or explicitly choose to | In qualification |
| An installer that works on a stock macOS or Linux machine | In qualification |

[Tracking page](docs/release/INTEGRATION-STATE.md) · [Draft 1.0 notes](docs/release/notes-v1.0.0.md)

## ⬜ Next: the first releases after 1.0

| 🎁 What you get | 📊 Status |
|:--|:--|
| 🐧 **Linux ARM64 and static (musl) builds.** Squad on ARM boards and Alpine, with no glibc requirement | Built and verified on a real ARM board. Ships in the first release after 1.0 |
| 🔢 **Plain interactive mode.** A linear, numbered journey for screen readers and basic terminals | Built, in independent usability testing. Ships when that test is clean |

## ⬜ Later: planned

Nothing here starts before 1.0 is out. No dates, no version numbers.

| 🎁 What you get | 📊 Status |
|:--|:--|
| 🏠 **Local models take a seat.** A model on your own machine or network joins a room | Planned |
| 🤖 **Coding-plan clients take a seat.** Give Squad the path to a command-line client you already pay for (`claude`, `gemini`, `codex`, `grok`, `kimi`, `qwen` and others), so a subscription joins without a metered API key | Planned |
| 🎛️ **Mixed rooms.** Some seats local, some coding-plan clients, OpenRouter filling the rest | Planned |
| 🖼️ **Media tournaments.** Models compete on generated media, judged like a text tournament | Planned |
| 🌐 **Web front end.** Watch a room live in a browser, read plans and reports, later drive the same guided menus | Planned |

### 🪑 How seats will work

The first three items are one piece of work: a layer that decides where each member's answer comes from, with three sources behind it.

```mermaid
flowchart LR
    subgraph Room[One room, many seats]
        S1[Seat 1]
        S2[Seat 2]
        S3[Seat 3]
        S4[Seat 4]
    end
    Room --> Layer{Where does this member's answer come from?}
    Layer --> LOC[🏠 Local model<br/>your machine or network]
    Layer --> CLI[🤖 Coding-plan client<br/>a subscription you already pay for]
    Layer --> OR[🌐 OpenRouter<br/>the remaining seats]
```

| Source | Needs | Costs you |
|:--|:--|:--|
| 🏠 Local model | A model on your machine or network | Your own hardware |
| 🤖 Coding-plan client | The path to its executable | The plan you already pay for |
| 🌐 OpenRouter | An OpenRouter key | Metered, priced before each paid step |

### 🌐 How the web front end will work

```mermaid
flowchart LR
    B[Squad binary] -->|serves the page and streams room events| W[Your browser]
    B --> D[(SQLite, the source of truth)]
    B -.->|optional, if the web tier is separate| R[Redis bus]
    R -.-> W
```

The first choice is for the binary to serve the page itself: one process, nothing else to install, the same one-command setup. A Redis-backed bus is an option only if the front end later becomes its own service with several Squad instances or many viewers. It would be off by default. SQLite stays the source of truth either way. The web front end shares plumbing with the seats work, since both involve members and viewers that are not in the same process.

## 💭 Exploring, not committed

| 💡 Idea | 📊 Status |
|:--|:--|
| 🔐 **Sign in with OpenRouter** instead of pasting a key at first run | Exploring. No decision, no design |

## 🙋 Plans, not promises

Everything after "Now" is intent. Order can change, items can drop, and nothing here is a commitment to a date or a release.

💡 **Want something on this page, or something that is not?** [Open an issue on `shoemoney/squad`](https://github.com/shoemoney/squad/issues) and say what you are trying to do. The owner's working list for the Later items lives in [docs/plans/after-v1-todo.md](docs/plans/after-v1-todo.md).

<div align="center">

[⬆️ Back to the README](README.md)

</div>
