<div align="center">

<img src="docs/media/divider.svg" alt="Divider in the six model seat colors" width="100%">

# 📍 Squad roadmap

**What shipped, what is being finished right now, and what comes after.**

![Latest published release: 0.9.0-beta.1](https://img.shields.io/badge/latest-0.9.0--beta.1-blue)
![Now: 1.0.0 in release qualification](https://img.shields.io/badge/now-1.0.0%20qualification-yellow)

[⬅️ Back to the README](README.md) · [📜 Changelog](CHANGELOG.md)

</div>

## ⚡ The thirty-second version

How sure each level is: **Now** is a commitment being finished. **Next** is planned and already built, with no dates. **2.0**, **Later** and **Exploring** carry no commitment.

| Horizon | What it is, and how sure |
|:--|:--|
| ✅ **Shipped**<br>0.1.0 to 0.9.0-beta.1 | Nineteen modes, the guided chain to a saved PRD, member fail-over, a tool server for coding agents. **Done and published.** |
| **Now**<br>1.0.0 | Prove it on real models and clean machines, then release. **A commitment being finished.** |
| ⬜ **Next**<br>after 1.0 | Plain interactive mode. **Planned for the first release after 1.0; no date promised.** |
| ⬜ **2.0** | Linux ARM64 and static (musl) builds. **Planned, not promised; no date.** |
| ⬜ **Later**<br>unscheduled | Local models, coding-plan clients, mixed rooms, media tournaments, a web front end. **Planned, no commitment.** |
| 💭 **Exploring**<br>unscheduled | Sign in with OpenRouter instead of pasting a key. **Not committed.** |

```mermaid
flowchart TD
    S[✅ Shipped<br/>chain, fail-over] --> N[Now<br/>1.0.0 qualification]
    N --> X[⬜ Next<br/>plain mode]
    X --> V[⬜ 2.0 planned<br/>Linux ARM64, musl]
    V --> L[⬜ Later<br/>seats, media, web]
    L -.->|no commitment| E[💭 Exploring<br/>OpenRouter sign-in]
    E ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: Shipped, then Now (1.0.0), then Next (plain mode), then planned 2.0 (Linux ARM64 and musl), then Later; Exploring hangs off the end with a dotted line because it carries no commitment.</sub>

## ✅ Shipped

Real releases, published on [GitHub Releases](https://github.com/shoemoney/squad/releases). The latest stable is 0.8.0; 0.9.0-beta.1 is a prerelease.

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

1.0.0 is built and being proven. It is **not released**. This is a commitment being finished: "done" means every box below is true.

- [ ] 🥊 Every one of the 19 modes completes and saves a result on real free models
- [ ] 🧑‍💻 A stranger on a fresh machine gets from install to a saved result
- [ ] 🧪 Every feature has an end-to-end test, with a coverage table that has no gaps
- [ ] 📦 Installers verified on clean macOS and clean Linux
- [ ] 🚦 CI green on both platforms
- [ ] 📄 A saved PRD is internally consistent: its addressed risks, open risks, open questions and task dependencies agree with its final tasks, checked automatically when it is saved and confirmed on PRDs from live runs

| 🎁 What you get | 📊 Status |
|:--|:--|
| Running `squad` on a fresh machine opens setup by itself, with masked key entry | In qualification |
| A likely and a maximum price before every paid step; Cheap, Mid and Premium presets | Verified in live acceptance on 2026-12-03; still in qualification |
| Setup saves your key only when you finish or explicitly choose to | In qualification |
| An installer that works on a stock macOS or Linux machine | In qualification |

[Qualification checkpoint](docs/release/INTEGRATION-STATE.md#latest-authoritative-checkpoint--corrected-expanded-batch-15) · [Draft 1.0 notes](docs/release/notes-v1.0.0.md) · [Live acceptance receipts](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md#round-five-b--full-mid-chain-at-30-same-frozen-binary)

## ⬜ Next: plain mode, planned for the first release after 1.0

Planned, already built and in verification. No dates and no version numbers.

| 🎁 What you get | 📊 Status |
|:--|:--|
| 🔢 **Plain interactive mode.** A linear, numbered journey for screen readers and basic terminals | Built, in independent usability testing. Planned for the first release after 1.0, when that test is clean; not promised |

## ⬜ 2.0: Linux ARM64 and musl, planned, not promised

| 🎁 Planned support | 📊 Status |
|:--|:--|
| 🐧 **Linux ARM64 and static (musl) builds.** Squad on ARM boards and Alpine, with no glibc requirement | Built and verified on Pi 5 at `5173c0b7b` ([runtime matrix and scope](https://github.com/shoemoney/squad/blob/95e065f27/docs/reports/v1.0.x-linux-arm64.md#runtime-method-and-final-matrix)). Planned for 2.0, not promised; no date. Earlier branch evidence does not schedule a release |

## ⬜ Later: planned, no commitment

Nothing here starts before 1.0 is out.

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
%%{init: {"flowchart": {"nodeSpacing": 8, "rankSpacing": 22, "padding": 3}}}%%
flowchart TD
    A[Seat] --> B{Source?}
    B -->|or| C[Local]
    B -->|or| D[Client]
    B -->|or| E[OpenRouter]
    E ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: for each seat Squad decides where the answer comes from: a local model, a coding-plan client you already pay for, or OpenRouter. One room can mix all three.</sub>

Each seat's answer comes from a local model, from a coding-plan client you already pay for, or from OpenRouter, and one room can mix all three.

| Source | Needs | Costs you |
|:--|:--|:--|
| 🏠 Local model | A model on your machine or network | Your own hardware |
| 🤖 Coding-plan client | The path to its executable | The plan you already pay for |
| 🌐 OpenRouter | An OpenRouter key | Metered, priced before each paid step |

### 🌐 How the web front end will work


The first choice is for the binary to serve the page itself: one process, nothing else to install, the same one-command setup. A Redis-backed bus is an option only if the front end later becomes its own service with several Squad instances or many viewers. It would be off by default, and SQLite stays the source of truth either way. The web front end shares plumbing with the seats work, since both involve members and viewers that are not in the same process.

## 💭 Exploring, not committed

| 💡 Idea | 📊 Status |
|:--|:--|
| 🔐 **Sign in with OpenRouter** instead of pasting a key at first run | Exploring. No decision, no design |

## 🙋 Plans, not promises

```mermaid
flowchart TD
    A[💭 Exploring] --> B[⬜ Planned]
    B --> C[Built, in verification]
    C --> D[✅ Shipped]
    D ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: an idea starts as Exploring, becomes Planned, is built and verified, and only then ships. Items can stop at any step.</sub>

Only **Now** is a commitment. **Next** is planned work that is already built and in verification, with no dates. **2.0**, **Later** and **Exploring** are intent: order can change and items can drop.

💡 **Want something on this page, or something that is not?** [Open an issue on `shoemoney/squad`](https://github.com/shoemoney/squad/issues) and say what you are trying to do. The working list for the Later items lives in [docs/plans/after-v1-todo.md](docs/plans/after-v1-todo.md).

<div align="center">

[⬆️ Back to the README](README.md)

</div>
