<div align="center">

<a id="top"></a>
<img src="docs/media/banner.svg" alt="Squad terminal banner: the word SQUAD in glowing terminal pixels above six pulsing model seats and a typed debate command" width="100%">

<br>

![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange)
![Latest published release: 0.9.0-beta.1](https://img.shields.io/badge/latest%20release-0.9.0--beta.1-blue)
![Next: 1.0.0 in release qualification](https://img.shields.io/badge/1.0.0-in%20qualification-yellow)
![Language: Rust](https://img.shields.io/badge/language-Rust-b7410e?logo=rust&logoColor=white)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![Platforms: macOS arm64 and Linux x64](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20x64-informational)
![Tests: 4,000+](https://img.shields.io/badge/tests-4%2C000%2B-brightgreen)
![19 modes](https://img.shields.io/badge/modes-19-8250df)
![34 models in the catalog](https://img.shields.io/badge/catalog-34%20models-0a7ea4)

</div>

😖 **Pain:** I asked one AI for a plan and got one confident answer. I cannot tell if it is any good, and checking it means pasting it into three other chats and reconciling them by hand.

✨ **Potential:** What if several models each answered on their own, ranked each other blind, and the winner then got attacked, patched and written up, while you pressed Enter and watched what it would cost?

✅ **Proof:** a full guided chain, question to saved PRD, cost **$0.29** on the Cheap class (real models, measured 2026-12-03). Install it in one line:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

![Terminal recording of a blind tournament: entries, peer scores, an elimination and a champion. Recorded on the offline fixture with synthetic answers.](docs/media/v0.9.0/hero.gif)

<sub>🎞️ Real recording of the 0.9.0-beta.1 app on the offline fixture. The answers are synthetic; the behavior is real. [Full-size recording](docs/media/v0.9.0/hero.gif)</sub>

---

**🥊 Squad: several AI models work the same task in one terminal room, compete, and hand you a plan that survived attack.**

> 🧪 **Prerelease.** The latest published release is **v0.9.0-beta.1**. **1.0.0 is in release qualification and is not released.** Everything marked 🆕 below is on the 1.0 candidate branch and is not in a published build yet. [Which version do I get?](docs/install.md)

## 📚 Contents

<table>
<tr>
<td valign="top" width="33%">

**🌱 Start**<br>
[🚦 What's new](#-whats-new)<br>
[🥋 Why it is different](#-why-it-is-different)<br>
[💡 Core ideas](#-core-ideas)<br>
[🧠 How it works](#-how-it-works)<br>
[🚀 Quick start](#-quick-start)

</td>
<td valign="top" width="33%">

**🧭 Explore**<br>
[🧭 The guided chain](#-the-guided-chain)<br>
[🥊 All 19 modes](#-modes)<br>
[📖 Read the result](#-read-the-result)<br>
[🔌 Tool server](#-tool-server-for-coding-agents)

</td>
<td valign="top" width="33%">

**📚 Reference**<br>
[💸 Pricing and limits](#-pricing-and-limits)<br>
[🛟 Member fail-over](#-member-fail-over)<br>
[🎹 Commands](#-command-reference)<br>
[📦 Platforms](#-platform-grid)<br>
[🔧 Troubleshooting](#-troubleshooting)<br>
[📍 Roadmap](#-roadmap) · [🧪 Evidence](#-evidence-and-limits)

</td>
</tr>
</table>

## 🚦 What's new

| | 📦 Published now: `v0.9.0-beta.1` (prerelease) | 🆕 Coming in 1.0 (candidate on this branch, not released) |
|:--|:--|:--|
| 🧭 **Journey** | Start menu, guided chain from Tournament to a saved PRD, checked recovery | Same chain, every paid step quoted before it runs |
| 🛟 **Recovery** | Member fail-over, state-preserving help, clearer saved results | Setup keeps your key out of the file unless you choose to save it |
| 💸 **Money** | Cost preview, daily limit, free roster | Cheap, Mid and Premium presets; a likely and a maximum price before every paid step |
| 🚪 **First run** | `squad setup`, then `squad` | Running `squad` on a fresh machine opens setup by itself |
| 🛠️ **Installer** | Works on macOS arm64 and Linux x64 | Hardened for a stock machine, checked in CI |

<details>
<summary>📜 Beta details (published)</summary>

The prerelease adds checked guided recovery, state-preserving help, clearer saved results and member fail-over. Press `d` in a saved reader for technical details, F7 for earlier notices and F1 for help. Ctrl+C cancels active work first and quits when idle; Esc returns to the previous choice. Credential reflection is redacted from provider and MCP results. [Changelog](CHANGELOG.md) · [Beta notes](docs/release/notes-v0.9.0-beta.1.md) · [1.0 notes (draft)](docs/release/notes-v1.0.0.md)

</details>

## 🥋 Why it is different

| 💬 With one chat | 🥊 With Squad |
|:--|:--|
| You ask for another opinion yourself | Members draft independent tournament entries before seeing each other's work |
| You reconcile competing answers | Blind rankings and elimination produce a champion; critiques drive revisions |
| You ask whether the plan is safe | Blow it up and Negative Nancy attack it on purpose |
| You copy the answer into the next prompt | Guided follow-ups carry saved material into the next step |
| You assemble the document yourself | Write the PRD works backward from the result and saves a file |
| You track each call's cost elsewhere | A likely and a maximum price show before paid work, with a daily ledger in the room |
| One model fails and the chat is over | Another member takes the role over and the result says so |
| You need a card to try it | Free models work with no card |

> ⚠️ Agreement does not establish truth. Peer judging and a separate judge can both miss mistakes. Trace checks the sources you supply; it does not research the web.

## 💡 Core ideas

```mermaid
mindmap
  root((Squad))
    Compete
      Blind tournaments
      Judged debates
      19 modes
    Challenge
      Blow it up
      Patch
      Negative Nancy
    Save
      Local SQLite sessions
      PRD file
    Spend safely
      Price before each step
      Daily limit
      Free models
    Recover
      Member fail-over
    Plug in
      Tool server for coding agents
```

## 🧠 How it works

The tournament starts blind. Later rounds deliberately share anonymous critiques. Other modes have their own visibility rules.

```mermaid
flowchart TD
    Q([Your question]) --> D[Independent drafts]
    D --> B[Blind ranking]
    B --> W{{Champion}}
    W --> A[Attack it]
    A --> P[Patch it]
    P --> S[(Saved result)]
```

<details>
<summary>🔍 Follow one request, step by step</summary>

```mermaid
sequenceDiagram
    autonumber
    actor You
    participant Room as Squad room
    participant Store as SQLite
    participant Models as OpenRouter models
    You->>Room: Question and settings
    Room-->>You: Likely and maximum price
    You->>Room: Enter to run
    Room->>Store: Commit work
    Room->>Models: Independent assignments
    Models-->>Room: Entries and critiques
    Room->>Store: Persist results
    Room-->>You: Read the result, choose the next step
```

</details>

| 🧱 Piece | What it does |
|:--|:--|
| 🦀 **Rust and Ratatui** | A single terminal app; no server to run |
| 🌐 **OpenRouter** | The only provider: every model request goes through it |
| 🗄️ **SQLite** | Sessions and room events stay on your machine |
| 🔌 **MCP server** | The same room, callable from coding agents |

[Mechanism checks and offline verification](docs/install-proof/README.md) · [Mode reference](docs/modes/README.md)

## 🧭 The guided chain

The headline journey. Enter moves forward at every step.

```mermaid
flowchart LR
    T[🏆 Tournament] -->|Enter| B[💣 Blow it up]
    B -->|Enter| P[🩹 Patch]
    P -->|Enter| N[💁 Negative Nancy]
    N -->|Enter| R[📋 Write the PRD]
    R --> F[(📄 Saved PRD file)]
```

| Step | What happens |
|:--|:--|
| 🏆 **Tournament** | Pick a question and participants; blind entries compete to a champion |
| 💣 **Blow it up** | Attack the winner and read the findings that survive |
| 🩹 **Patch** | Revise the plan against those findings |
| 💁 **Negative Nancy** | Attack, rewrite and attack again |
| 📋 **Write the PRD** | Turn the material into a dependency-ordered document and save it |

Follow the highlighted action after each result. You can jump to Write the PRD earlier or open More actions. Refusals can offer a smaller summary, a staged PRD, different models or an editable brief; each change is checked again before anything is sent.

![Terminal recording of the full guided chain on the offline fixture: stale-worker finding, fenced-write patch and saved PRD headings. Synthetic responses.](docs/media/v0.9.0/chain.gif)

<sub>🎞️ Enter through all five steps to a saved PRD and its reader. Offline fixture, synthetic answers. [Full-size recording](docs/media/v0.9.0/chain.gif)</sub>

<details>
<summary>🎬 Start menu and saved PRD close-up</summary>

![Terminal recording of the start menu: Build a plan, Break something, Just chat, with a mode preview. Offline synthetic fixture.](docs/media/v0.9.0/start-menu.gif)

Choose Build a plan, Break something or Just chat. [Full-size recording](docs/media/v0.9.0/start-menu.gif)

![Still from the chain recording: the saved PRD overview reading Save jobs. Fence writes. Bound retries.](docs/media/v0.9.0/evidence/chain/window-sources/prd-panel-1.png)

**Saved PRD overview:** Save jobs. Fence writes. Bound retries.

</details>

## 🥊 Modes

19 ways to put models in a room.

```mermaid
pie showData title 19 modes by job
    "Compete" : 4
    "Challenge a plan" : 5
    "Build and explore" : 6
    "Check evidence and specs" : 4
```

<details open>
<summary>🥊 All 19 modes, grouped</summary>

**🏆 Compete**

| Mode | What you get |
|:--|:--|
| 🥊 Debate · `$debate` | Two members argue; an optional judge scores and rules. |
| 🏆 Tournament · `$tournament` | Blind entries compete through elimination; peers or a judge rank them. |
| 📊 Survey · `$survey` | Collect independent perspectives and group the answers. |
| 🏅 Rank · `$rank` | Order supplied items through pair comparisons and audit cycles. |

**💣 Challenge a plan**

| Mode | What you get |
|:--|:--|
| 🧊 Grill · `$grill` | Cross-examine a lead plan, then rebuild it. |
| 📋 Census · `$census` | Find omissions in a plan, with a pause for your revision. |
| ✅ Crosscheck · `$crosscheck` | Check a plan against a goal and challenge the findings. |
| 💣 Blow it up · `$blow_it_up` | Attack a plan, challenge the attacks and rank surviving findings. |
| 💁 Negative Nancy · `$negative_nancy` | List reasons a plan fails, revise it, then attack again. Also accepts `$why_it_fails`. |

**🔨 Build and explore**

| Mode | What you get |
|:--|:--|
| 🔨 Forge · `$forge` | Draft alternatives, critique them and test a fusion. |
| 🔬 Probe · `$probe` | Compare explanations and propose checks that distinguish them. |
| ⚖️ Decide · `$decide` | Score options against a rubric and inspect sensitivity. |
| 🔮 Forecast · `$forecast` | Pool forecasts for a dated yes/no question and expose cruxes. |
| 🤝 Negotiate · `$negotiate` | Rehearse hypothetical negotiations and save a playbook. |
| 🍑 Bass Ackwards PRD · `$bass_ackwards_prd` | Work backward from the finished result to a saved PRD. |

**🔍 Check evidence and specs**

| Mode | What you get |
|:--|:--|
| 📖 Readback · `$readback` | Surface conflicting readings of a spec and ask you to resolve them. |
| 🐛 Debug · `$debug` | Narrow a failure using tests you run and results you supply. |
| 🔍 Trace · `$trace` | Audit claims against a source packet you supply. |
| 🎛️ Tune · `$tune` | Compare prompt revisions on a frozen suite with held-out cases. |

</details>

Run `squad modes` for the offline inventory. [Input formats and detailed mode pages](docs/modes/README.md).

<details>
<summary>🎞️ Older per-mode recordings (earlier builds, older screens)</summary>

These were recorded on v0.1.0 to v0.5.0 builds, so the screens differ from today's app. Each is labelled on [the demo page](docs/demo.md).

[Tournament](docs/media/tournament.gif) · [Peer-voted tournament](docs/media/tournament-peers.gif) · [Debate](docs/media/debate.gif) · [Grill](docs/media/grill.gif) · [Census](docs/media/census.gif) · [Crosscheck](docs/media/crosscheck.gif) · [Survey](docs/media/survey.gif) · [Probe](docs/media/probe.gif) · [Forge](docs/media/forge.gif) · [Forecast](docs/media/forecast.gif) · [Decide](docs/media/decide.gif) · [Negotiate](docs/media/negotiate.gif) · [Blow it up](docs/media/blow_it_up.gif) · [Readback](docs/media/readback.gif) · [Debug](docs/media/debug.gif) · [Trace](docs/media/trace.gif) · [Rank](docs/media/rank.gif) · [Tune](docs/media/tune.gif) · [Bass Ackwards PRD](docs/media/bass_ackwards_prd.gif)

</details>

## 📖 Read the result

![Terminal recording of the saved-result reader: filename, champion, answer, rankings and navigation. Offline synthetic fixture.](docs/media/v0.9.0/result-reader.gif)

<sub>🎞️ Offline fixture, synthetic answers. [Full-size recording](docs/media/v0.9.0/result-reader.gif)</sub>

The saved document leads with the answer. Supporting evidence and Run details stay one keypress away. [Sessions and saved files](docs/getting-started.md#-sessions-and-saved-files)

## 💸 Pricing and limits

🆕 Money rules the app enforces on the 1.0 candidate:

```mermaid
flowchart LR
    S[Paid step next] --> Q[Quote shown:<br/>likely and maximum]
    Q --> L{Maximum fits<br/>your limit?}
    L -->|Yes| E[Enter runs it,<br/>class unchanged]
    L -->|No| X[Enter does<br/>not approve]
    X --> C[You choose:<br/>smaller work, a hard<br/>ceiling, or another class]
```

| 🔒 Rule | What it means |
|:--|:--|
| 🏷️ **Quote first** | Every paid step shows a likely and a maximum price before it runs |
| ⏎ **Enter stays inside your limit** | Enter runs work within your limit and never approves work above it |
| 🎚️ **Enter never changes your class** | The price class you picked stays until you change it |
| 🆓 **Free needs no card** | Free models work with no card, subject to provider rate limits |

| 🎚️ Paid preset | Idea |
|:--|:--|
| 🪙 **Cheap** | Three proven models at the lower end of the price range |
| 💰 **Mid** (default) | Three proven models around the middle of the price range |
| 💎 **Premium** | Three proven models at the upper end of the price range |

The sets can overlap; their prices are shown before you pick.

### 📏 Measured on real models, 2026-12-03

```mermaid
%%{init: {"themeVariables": {"xyChart": {"plotColorPalette": "#2da44e"}}}}%%
xychart-beta
    title "Full guided chain to a saved PRD, cost in US dollars"
    x-axis ["Cheap class", "Mid class"]
    y-axis "USD" 0 --> 1
    bar [0.29, 0.86]
```

| Class | Full chain, question to saved PRD |
|:--|:--|
| 🪙 Cheap | **$0.29** |
| 💰 Mid | **$0.86** |

One run each. Prices move; the quote the app shows before each step is the number to trust. [Cost detail](docs/costs.md) · [First-run live receipts](docs/reports/v1.0.0-first-run-live.md)

<details>
<summary>⚙️ Defaults and settings</summary>

| Setting | Default | Effect |
|:--|:--|:--|
| `SQUAD_DEBATE_CONFIRM_USD` | `2` | Expected cost above this needs approval |
| `SQUAD_DAILY_MAX_USD` | `150` | Daily spending limit; each attempt must fit its reservation before dispatch |

A reservation is headroom, not a charge. A run can start and later stop at the daily limit, and unknown receipts can hold reserved funds until reconciled. When the likely cost fits but the full reservation does not, a stage can offer a hard remaining-budget ceiling; its warning explains that work may stop and the result may be partial. [Pricing, free setup and limits](docs/pricing-and-limits.md)

</details>

## 🛟 Member fail-over

When a model fails, refuses or returns nothing usable, another member takes over the role automatically, and the result says so.

```mermaid
stateDiagram-v2
    [*] --> Working
    Working --> Done: usable answer
    Working --> Failed: fails, refuses or empty
    Failed --> Takeover: another member takes the role
    Takeover --> Working: same role, same input
    Takeover --> Partial: no eligible member left
    Done --> [*]
    Partial --> [*]
```

![Terminal recording of member fail-over: a free-model preview, Gemini fails, OpenAI takes over the patch and finishes. Offline synthetic fixture.](docs/media/v0.9.0/member-failover.gif)

<sub>🎞️ Gemini fails; OpenAI takes over the patch and finishes. Offline fixture. [Full-size recording](docs/media/v0.9.0/member-failover.gif)</sub>

Paid replacements must fit the original call bound; free replacements stay free. Completed work is kept and the recovery is disclosed.

<details>
<summary>🔎 Close-ups and where replacement stops</summary>

| Gemini failed | OpenAI is patching |
|:--:|:--:|
| ![Native-size crop from the recording: Gemini has failed.](docs/media/v0.9.0/evidence/member-failover/window-sources/takeover-panel-0.png) | ![Native-size crop from the recording: OpenAI is patching.](docs/media/v0.9.0/evidence/member-failover/window-sources/takeover-panel-1.png) |

A peer ballot stays with its assigned voter, and Tune keeps its frozen executor. An exhausted roster can still leave a failed or partial result. Multi-member stages can keep disclosed missing replies. [Recovery details](docs/troubleshooting.md)

</details>

## 🔌 Tool server for coding agents

```bash
squad mcp
```

```mermaid
flowchart LR
    C[Coding agent] -->|stdio or authenticated HTTP| M[squad mcp]
    M --> R[Same roster and daily budget]
    R --> O[OpenRouter models]
```

Direct review tools cover tournament, Grill, Forge, Blow it up and Negative Nancy. Paid direct reviews require an explicit `max_usd`; legacy self-confirmation is a separate opt-in.

[Server, cost authorization and limits](docs/mcp.md) · [Client configurations](docs/mcp-clients.md) · [Offline examples](docs/mcp-fixture-examples.md)

## 🚀 Quick start

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad
```

> 👀 **You should see:** on a fresh machine, `squad` opens setup by itself 🆕. It asks for your OpenRouter key with the typing masked, checks the key, then lets you choose a model roster: free models, or a paid preset (Cheap, Mid or Premium, Mid by default). Your key is saved only when you finish setup or explicitly choose to save it. After that you land on the start menu: **Build a plan**, **Break something**, **Just chat**. Terminal size: at least **80×24**.

![Terminal recording of setup on the offline fixture: a masked fixture key, then the free model roster. Recorded on the beta.](docs/media/v0.9.0/setup.gif)

<sub>🎞️ Beta setup flow, fixture key, synthetic. The 1.0 candidate adds the paid presets. [Full-size recording](docs/media/v0.9.0/setup.gif)</sub>

| 👣 Your first run | |
|:--|:--|
| 1️⃣ Get a key | [openrouter.ai/keys](https://openrouter.ai/keys). Free models still need a key. |
| 2️⃣ Choose a roster | Free for a first try, or a paid preset |
| 3️⃣ Build a plan | Pick Tournament, type your question, choose participants |
| 4️⃣ Press Enter | Read each quote, then follow the chain to a saved PRD |

> 📌 The one-line installer picks the latest **stable** release, which is `v0.8.0` today; on it, run `squad setup` before `squad`. To try the prerelease beta, download the installer and pass `--version v0.9.0-beta.1`: see [the install guide](docs/install.md). Do not paste a key into a room message.

[First-run walkthrough and keys](docs/getting-started.md) · `squad doctor` checks setup offline · `squad -r` resumes the newest session · a bare `squad` starts a new one.

## 🎹 Command reference

<details open>
<summary>🧰 Commands</summary>

| Command | Purpose |
|:--|:--|
| `squad` | Open the room (and setup on a fresh machine 🆕) |
| `squad setup` | Configure a key and roster |
| `squad modes` | List available modes offline |
| `squad run` | Run a planning chain headless |
| `squad send` | Submit a room message |
| `squad mcp` | Serve the tool protocol |
| `squad export` | Export saved results |
| `squad catalog` | Browse the model catalog |
| `squad models` | Print the roster |
| `squad sessions` | List saved sessions |
| `squad doctor` | Check setup |
| `squad theme` | List or create themes |
| `squad help` | Show command help |

</details>

<details>
<summary>⌨ Keys in the room</summary>

| Key | Effect |
|:--|:--|
| F1 | Context help |
| Ctrl+P | Command palette |
| Ctrl+G | Toggle expert and guided presentation |
| Ctrl+C while working | Cancel current work, then follow the recovery choices |
| Ctrl+C while idle | Exit |
| Esc | Return to the previous choice |

Headless: `squad send '@all What should this release include?' --yes --json`. `--yes` approves the cost confirmation, not unlimited spending; the daily cap still applies.

</details>

Generated from the branch binary's `--help`; [captured output](docs/install-proof/refresh-branch-offline.txt). Use `squad <command> --help` for flags.

## 📦 Platform grid

| 🍎 macOS arm64 | 🐧 Linux x64 | 🦀 Source | ⏳ Not shipped |
|:--|:--|:--|:--|
| [Installer or archive](docs/install.md) | [Installer or archive](docs/install.md), glibc 2.35+ | [Locked build](docs/install.md#from-source), Rust 1.99.1 | Intel Mac, Windows, Linux arm64, musl/Alpine. See the [roadmap](ROADMAP.md) |

| 📥 Route | Command or page |
|:--|:--|
| Installer | `curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh \| bash` |
| Homebrew (stable formula) | `brew install shoemoney/tap/squad` |
| Pin a release | `bash install.sh --version v0.9.0-beta.1`, see [install guide](docs/install.md) |

<details>
<summary>🧰 Prerequisites</summary>

Bash, curl (or wget), CA certificates, tar (plus xz when tar lacks built-in support) and a SHA-256 tool (`sha256sum` or macOS `shasum`). No awk is required. Missing commands are diagnosed before anything downloads. Source needs Git, Rust **1.99.1** and a C compiler and linker (Xcode Command Line Tools on macOS). Homebrew installs the published stable formula; the tap has no beta formula. [Copy-paste instructions and install transcripts](docs/install.md).

</details>

## 🔧 Troubleshooting

| 🚨 You see | ✅ Next step |
|:--|:--|
| Key required or rejected | Run `squad setup` to add or replace your OpenRouter key |
| `DAILY_MAX_REACHED` | Reduce the work or use cheaper models; inspect spend and reservations before raising the daily cap |
| `COST_UNKNOWN` | Refresh and check catalog pricing; Squad refuses an unpriceable attempt |
| Room already open | Close the process using that session, or start a separate session |
| Context too large | Choose an offered summary or staged recovery, or reduce the supplied material |
| `Terminal too small` | Resize to at least **80×24** |
| Plain mode explains headless alternatives | Use `squad modes`, `squad send` or MCP; plain mode is not the full interactive wizard |

[Real error messages and recovery commands](docs/troubleshooting.md) · [Terminal support](docs/terminal-support.md) · [Accessibility and scripting](docs/accessibility-and-scripting.md)

## 📍 Roadmap

```mermaid
flowchart LR
    A[✅ Shipped<br/>0.1.0 to 0.9.0-beta.1] --> B[🔨 Now<br/>1.0.0 qualification]
    B --> C[⬜ Next<br/>ARM64 and musl, plain mode]
    C --> D[⬜ Later<br/>seats, media, web]
```

| When | What | Status |
|:--|:--|:--|
| ✅ **Shipped** | Guided chain, 19 modes, fail-over, MCP server | Published as `v0.9.0-beta.1` |
| 🔨 **Now** | 1.0.0: every mode completes on real free models, a stranger gets from install to a saved result, installers verified on clean machines | Release qualification |
| ⬜ **Next** | Linux ARM64 and static builds; a plain, numbered interactive mode for screen readers | First releases after 1.0 |
| ⬜ **Later** | Local models, coding-plan clients and mixed rooms; media tournaments; a web front end | Planned |
| 💭 **Exploring** | Sign in with OpenRouter instead of pasting a key | Not committed |

➡️ **[The full roadmap](ROADMAP.md)** · [Changelog](CHANGELOG.md). These are plans, not promises.

## 🧪 Evidence and limits

| 🔎 Evidence | Scope |
|:--|:--|
| [Offline review kit](docs/review-kit/v2/README.md) | Executable recovery, setup and lifecycle journeys; synthetic providers |
| [Integration and end-to-end journeys](docs/reports/v0.9.0-beta.1/report.md) | Revision-specific passes, recovery journeys and unresolved review findings |
| [First-run live receipts](docs/reports/v1.0.0-first-run-live.md) | Real-model chains behind the $0.29 and $0.86 numbers |
| [Security review](docs/reports/m6-ops-security.md) | Operations and security checks at their stated revision |
| [Branch verification](docs/install-proof/README.md) | Install attempts, offline checks and remaining gaps |
| [Recording provenance](docs/media/v0.9.0/index.md) | Build, hashes and review of every recording above |

<details>
<summary>🚧 Known limits</summary>

- Every recording on this page is from the offline fixture with synthetic answers. They show behavior, not model quality or price.
- A model can be wrong even when its peers agree. Review saved findings.
- Context limits, invalid responses, unavailable models and the daily cap can prevent completion; summaries reduce coverage on purpose.
- Free models need an OpenRouter key and can be rate limited or unavailable.
- Human screen-reader and broader native-terminal verification are not finished.
- The model catalog ships 34 OpenRouter models (11 free, 23 paid); availability changes.

</details>

## 📄 License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## 🤝 Contributing

🐛 [Report a bug](https://github.com/shoemoney/squad/issues) with your version, terminal and reproduction steps. Keep credentials and private prompts out of reports. 💡 Have a feature idea? Open an issue and read the [roadmap](ROADMAP.md) first. Build with the pinned toolchain and run the relevant checks before proposing a change.

---

<div align="center">

🥊 **Bring a question. Leave with fewer untested assumptions.** 🥊

[🐛 Report a bug](https://github.com/shoemoney/squad/issues) · [📦 Releases](https://github.com/shoemoney/squad/releases) · [📍 Roadmap](ROADMAP.md) · [⬆️ Back to top](#top)

</div>
