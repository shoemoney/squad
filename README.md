<div align="center">

<a id="top"></a>
<img src="docs/media/banner.svg" alt="Squad terminal banner: SQUAD in glowing terminal pixels above six pulsing model seats" width="900">

![Status](https://img.shields.io/badge/status-stable-green)
![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Language](https://img.shields.io/badge/language-Rust-orange)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20x64-purple)
![Modes](https://img.shields.io/badge/modes-19-ff69b4)

### 🥊 Many minds. One room. A plan you can take away.

</div>

😖 **Pain:** you ask one model, get one confident answer, and have no idea whether it is the best one, or whether the plan around it survives contact with reality.

✨ **Potential:** what if several models each drafted blind, judged each other, attacked the winner and rewrote it, all inside a terminal that will not spend a cent past the ceiling you approved?

✅ **Proof:** a recorded real-model run of the whole chain (Tournament, attack, patch, critique, saved PRD) cost **$1.15** on Squad's own ledger with a mid-price paid roster, and **$0.00** with the free roster ([how it was measured, and its limits](docs/live-run-costs.md)). One run; your cost will vary.

```bash
brew install shoemoney/tap/squad
```

or

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

![Squad 1.0.0 recorded hero: models draft blind, score each other, one is eliminated, a champion is saved](docs/media/v1.0.0/hero.gif)

<sub>Recording of the 1.0.0 build. [Index and provenance](docs/media/v1.0.0/index.md).</sub>

## 🗺️ Contents

| Start | Explore | Reference |
|:--|:--|:--|
| [What's new in 1.0.0](#-whats-new-in-100) | [The guided chain](#-how-it-works) | [Command reference](#command-reference) |
| [Money safety](#money-safety) | [All 19 modes](#-modes) | [Fail-over and MCP](#fail-over-and-mcp) |
| [Quick start](#-quick-start) · [Install](#-install) | [Read the result](#-read-the-result) | [Troubleshooting](#-troubleshooting) · [Roadmap](#-roadmap) |

## 🎉 What's new in 1.0.0

**1.0.0 is the first stable release since 0.8.0.** It includes everything from 0.9.0-beta.1 plus the money-safety work below.

| | Highlight |
|:--|:--|
| 💸 | **You approve the worst case, never a guess.** Paid work is compared with your confirmation limit by its worst-case ceiling. Enter never approves work above that limit; press the key printed beside Run. |
| 🧾 | **Headless plans need explicit consent.** In a terminal `squad run plan` asks before each paid stage. Headless and JSON runs need both `--yes` and `--max-usd` for any paid stage: exit 8 without consent, exit 6 when the cap is too low. Free stages need neither. |
| 🔁 | **A stage is never bought twice.** Resume skips finished stages, continues only work that was never sent, and stops with exit 8 when a sent request has an unknown outcome, printing the `squad send` command to finish that stage by hand. |
| 🛑 | **Quitting is safe while a paid reply streams.** Ctrl+C, `/stop`, `/clear`, `/models` and switching sessions cancel the reply first and keep the room open. In the chat input `q` types the letter; from menus and review screens it cancels or goes back. |
| 🧭 | **Guided recovery and member fail-over** (new since 0.8.0): a failing member is replaced during the run, recovery choices are checked before they run, and F1 help keeps your place. |
| 📄 | **Readable saved results** (new since 0.8.0): title-first documents, Home/End and g/G navigation, and `d` for technical run details. |
| ⚡ | **Faster streaming** of long replies; the first chunk still appears immediately. |

<details>
<summary>⬆️ Upgrading from 0.8.0</summary>

- Existing sessions upgrade to saved-data version 28, with a recovery copy made before migration. Keep that copy if you need to reopen the session with an older build.
- Scripts that run `squad run plan` headless with paid stages must now pass `--yes --max-usd <cap>`.
- Full list: [CHANGELOG.md](CHANGELOG.md).

</details>

## 🧠 How it works

You pick a question and the participants. Squad drives them through a guided chain, saving every step in a local SQLite room, and keeps a spending gate in front of each paid stage.

```mermaid
flowchart LR
    Q([❓ Your question]) --> T
    subgraph chain [🧭 Build a plan]
        direction LR
        T[🏆 Tournament<br/>blind drafts, peer scores] --> A[💣 Attack<br/>Blow it up]
        A --> P[🩹 Patch<br/>fix what survived]
        P --> N[💁 Negative Nancy<br/>attack, rewrite, attack]
        N --> D[📋 Write the PRD]
    end
    G{{💸 Cost gate<br/>approve the worst case}} -.guards every paid stage.-> chain
    D --> S[(💾 Saved result<br/>SQLite and log.md)]
```

| Step | What happens |
|:--|:--|
| 🏆 **Tournament** | Members draft independent entries blind, rank each other and eliminate down to a champion. Later rounds deliberately share anonymous critiques. |
| 💣 **Blow it up** | Attack the saved plan, challenge the attacks and rank the surviving findings. |
| 🩹 **Patch the holes** | Revise the whole plan in place against those findings (a summary is sent back once for the full plan). The answer allowance grows with the plan (up to 64,000 tokens) and is part of the quoted worst case. |
| 💁 **Negative Nancy** | List reasons the plan fails, rewrite it, then attack again. |
| 📋 **Write the PRD** | Work backward from the finished result into a dependency-ordered document you can save and read. |

Follow the highlighted action after each result. You can write the PRD earlier or open More actions.

> ⚠️ Agreement does not establish truth. Peer judging and a separate judge can both miss mistakes. Trace checks supplied sources; it does not research the web.

<details>
<summary>🔍 Follow one request</summary>

```mermaid
sequenceDiagram
    autonumber
    actor You
    participant Room
    participant Store as SQLite
    participant Models as OpenRouter models
    You->>Room: Question and approved settings
    Room->>Store: Commit work
    Room->>Models: Independent assignments
    Models-->>Room: Entries and critiques
    Room->>Store: Persist results
    Room-->>You: Read result and choose next step
```

The app sends model requests through OpenRouter and persists room events in SQLite. [Mechanism checks and offline verification](docs/install-proof/README.md) · [Mode reference](docs/modes/README.md).

</details>

<a id="money-safety"></a>

## 🛡️ Money safety

Squad is built so that the most it can spend is the number you saw and approved.

| Guarantee | What it means for you |
|:--|:--|
| 💸 **Worst-case approval** | The worst-case ceiling, not the expected cost, decides whether explicit approval is required. |
| ⏎ **Enter never approves above the limit** | By default quotes above **$2** need approval. On a review above your confirmation limit Enter goes Back; Run needs the key printed beside it, with the whole quote visible. |
| 🤖 **Headless needs consent** | `squad run plan 'your goal' --yes --max-usd <cap>` for any paid stage. Missing consent exits **8**; a cap too low for the next stage exits **6** and earlier results stay saved. Finished stages whose charges are all final count only what they cost against the cap. Free stages need neither flag. |
| 📝 **A finished PRD, with its evidence** | `squad run plan` ends with a Final PRD stage: one more call on your judge model writes the clean PRD. `-o prd.md` gets that document and `prd.evidence.md` beside it keeps the template PRD with every source and run detail. If that last call is cut off, filtered, refused or does not fit your cap, `-o` gets the template PRD instead; if its outcome is unknown, `-o` still gets the template, the possible charge is reported and the run exits 8 without resending. |
| 🔁 **Resume never rebuys** | `squad -r run plan` skips completed stages and continues only work that was never sent. A sent request with an unknown outcome stops with exit **8** and prints a `squad send` command with an explicit cap. |
| 🛑 **Cancel keeps the room open** | Ctrl+C, `/stop`, `/clear`, `/models` and session switching cancel an in-flight paid reply first; repeat the action once cancellation settles. In the chat input `q` is just a letter. |
| 📒 **Honest ledger** | Reported charges, conservative estimates and money held for unfinished calls are shown separately. Default session limit **$150** per local calendar day, per session. |

<details>
<summary>🚪 Exit codes for <code>squad run plan</code></summary>

| Exit | Planning chain |
|:--|:--|
| 4 | Saved plan state is unreadable or invalid. Nothing is dispatched. |
| 6 | The next stage exceeds the remaining cap. Earlier results stay saved. A displayed PRD quote above the allowance also exits 6. |
| 8 | Paid consent is missing, or an unfinished stage has an unknown outcome or unsettled charge. A PRD receipt that fails validation or exceeds the allowance, or a quote that changes after consent, also exits 8. |

Contest stages (Tournament, Blow it up, Patch, Negative Nancy and the PRD) use `SQUAD_DEBATE_CONFIRM_USD` (default $2) as their confirmation limit, while ordinary questions use `SQUAD_CONFIRM_USD` (default $2).

Settings: `SQUAD_CONFIRM_USD` (ordinary confirmation, default $2), `SQUAD_DEBATE_CONFIRM_USD` (contest confirmation) and `SQUAD_DAILY_MAX_USD` (session limit). [Full pricing and limits](docs/pricing-and-limits.md) · [Recorded costs](docs/live-run-costs.md).

</details>

![The 1.0.0 approval review: the complete worst-case quote with the Run key printed beside it](docs/media/v1.0.0/approval.png)

![Headless squad run plan with --yes and --max-usd, showing consent and the cap exit codes](docs/media/v1.0.0/headless.gif)

<sub>In the recording, `show` is a tiny helper that prints the JSON error code.</sub>

## 🚀 Quick start

```bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad setup
squad
```

1. 🔑 `squad setup` asks for your OpenRouter key (masked) and shows the model picker. An OpenRouter key is required even for free models.
2. 🆓 Choose the free roster, or paid Cheap, Mid and Premium presets (Mid is the default). Prices are shown.
3. 🧭 Run `squad`, choose **Build a plan** and enter a question. Before the first paid tournament you review the forecast for the whole five-stage chain.
4. 📄 Read the saved result.

`squad doctor` checks your setup without opening a room. `squad -r` resumes the newest session; use `squad -r <session-id>` or `squad --resume <session-id>` for a known one. A bare `squad` starts a new session. Do not paste a key into a room message. [First-run walkthrough](docs/getting-started.md).

![Squad 1.0.0 setup: masked key entry followed by the model roster](docs/media/v1.0.0/setup.gif)

![squad doctor checks your setup offline](docs/media/v1.0.0/doctor.png)

![The in-app F1 help screen with keys and next steps for the current screen](docs/media/v1.0.0/help.png)

## 📖 Read the result

The saved document leads with the result; supporting evidence and run details stay one keypress away (`d` for technical details, Home/End and g/G to move). [Sessions and saved files](docs/getting-started.md#-sessions-and-saved-files).

![A saved result in the reader: title first, then rankings](docs/media/v1.0.0/saved.png)

## 📦 Install

| Platform | Homebrew | Installer |
|:--|:--|:--|
| 🍎 macOS arm64 | `brew install shoemoney/tap/squad` | `curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh \| bash` |
| 🐧 Linux x64 (glibc 2.35+) | `brew install shoemoney/tap/squad` | same installer |
| 🧱 Source | | [Locked build](docs/install.md#from-source) (Git, Rust 1.99.1, a C toolchain) |

The one-line installer selects the latest **published stable release**. Run `squad --version` and select its tag on GitHub for the matching documentation. Installs are checked against a SHA-256 checksum and go into `~/.local/bin` without sudo.

No prebuilt Intel Mac, Windows, Linux arm64 or musl/Alpine release is supplied. [Prerequisites, pinning a release, uninstalling and install transcripts](docs/install.md).

## 🥊 Modes

🏆 Build: Tournament · 💣 Challenge: Blow it up · 📋 Finish: Bass Ackwards PRD. Start with `$tournament <brief>`; use `@all $tournament <brief>` for everyone, or name the entrants. `squad modes` lists them offline.

<details>
<summary>🥊 All 19 modes</summary>

| Mode | What you get |
|:--|:--|
| 🥊 Debate · `$debate` | Two members argue; an optional judge scores and rules. |
| 🏆 Tournament · `$tournament` | Blind entries compete through elimination. Participants judging is the default, with an honorary judge only if needed. Add `@judge` for a single judge. |
| 🧊 Grill · `$grill` | Cross-examine a lead plan, then rebuild it. |
| 📋 Census · `$census` | Find omissions in a plan, with a pause for your revision. |
| ✅ Crosscheck · `$crosscheck` | Check a plan against a goal and challenge the findings. |
| 📊 Survey · `$survey` | Collect independent perspectives and group the answers. |
| 🔬 Probe · `$probe` | Compare explanations and propose checks that distinguish them. |
| 🔨 Forge · `$forge` | Draft alternatives, critique them and test a fusion. |
| 🔮 Forecast · `$forecast` | Pool forecasts for a dated yes/no question and expose cruxes. |
| ⚖️ Decide · `$decide` | Score options against a rubric and inspect sensitivity. |
| 🤝 Negotiate · `$negotiate` | Rehearse hypothetical negotiations and save a playbook. |
| 💣 Blow it up · `$blow_it_up` | Attack a plan, challenge the attacks and rank surviving findings. |
| 💁 Negative Nancy · `$negative_nancy` | List reasons a plan fails, revise it, then attack again. Also accepts `$why_it_fails`. |
| 📖 Readback · `$readback` | Surface conflicting readings of a spec and ask you to resolve them. |
| 🐛 Debug · `$debug` | Narrow a failure using tests you run and results you supply. |
| 🔍 Trace · `$trace` | Audit claims against a source packet you supply. |
| 🏅 Rank · `$rank` | Order supplied items through pair comparisons and audit cycles. |
| 🎛️ Tune · `$tune` | Compare prompt revisions on a frozen suite with held-out cases. |
| 🍑 Bass Ackwards PRD · `$bass_ackwards_prd` | Work backward from the finished result to a saved PRD. |

Tournament streams each submission, ballot and critique. The session's `log.md` sits beside `squad.db`; Page Up past the live transcript reads earlier rounds from it. F7 toggles the compact scoreboard. In the room, `/export tournament` writes the full saved exchange of the latest tournament in that room through a destination editor; if the room has no tournament nothing opens, and `/export room` exports the whole transcript. From a shell, use `squad -r <session-id> export tournament <contest-id> -o tournament.md`.

If a saved member uses the reserved nickname `judge` or `peers`, rename that seat with `squad sessions rename-member <session-id> <old-nick> <new-nick>`. The rename keeps the saved transcript.

[Input formats and detailed mode pages](docs/modes/README.md).

</details>

<a id="fail-over-and-mcp"></a>

## 🛟 Fail-over and MCP

When an eligible step exhausts its attempts, Squad replaces the failed model with another room member, preserving the role and input. Paid replacements must fit the original call bound; free replacements stay free; completed work is kept and the recovery is disclosed. A peer ballot stays with its voter and Tune keeps its frozen executor. [Recovery details](docs/troubleshooting.md).

```bash
squad mcp
```

`squad mcp` serves the same roster and session budget to a coding client over stdio or authenticated Streamable HTTP. Paid direct reviews (tournament, Grill, Forge, Blow it up, Negative Nancy) need an explicit `max_usd`; a worst case above `SQUAD_CONFIRM_USD` needs the server started with `--allow-self-confirm`. [Server and cost authorization](docs/mcp.md) · [Client configurations](docs/mcp-clients.md).

<a id="command-reference"></a>

## ⌨️ Command reference

| Command | Purpose |
|:--|:--|
| `squad` | Open the room (`-r` resumes the newest session) |
| `squad setup` | Configure a key and roster |
| `squad doctor` | Check setup offline |
| `squad modes` | List available modes offline |
| `squad run plan` | Run or resume a planning chain |
| `squad send` | Submit a room message |
| `squad ping` | Check model reachability |
| `squad models` · `squad catalog` | Print the roster · browse the model catalog |
| `squad sessions` · `squad export` | List saved sessions · export saved results |
| `squad mcp` | Serve the tool protocol |
| `squad theme` | List or create themes |
| `squad help` | Show command help |

The full, generated reference with every flag is **[docs/cli.md](docs/cli.md)**. Use `squad <command> --help` for flags.

## 🔧 Troubleshooting

| You see | Next step |
|:--|:--|
| Key required / rejected | Use `squad setup` to add or replace your OpenRouter key |
| `DAILY_MAX_REACHED` | Reduce the work or use cheaper models; inspect spend and reservations before raising the limit |
| `COST_UNKNOWN` | Refresh the catalog pricing; Squad refuses an unpriceable attempt (a `~` alias is priced from its own OpenRouter listing entry, so one the listing lacks is refused before any request) |
| Room already open | Close the process using that session, or start a separate session |
| `Terminal too small` | Resize to at least **80×24** |

[Real error messages and recovery commands](docs/troubleshooting.md) · [Terminal support](docs/terminal-support.md) · [Accessibility and scripting](docs/accessibility-and-scripting.md).

## 📍 Roadmap

```mermaid
flowchart LR
    A[✅ 0.8.0<br/>first stable] --> B[✅ 0.9.0-beta.1<br/>guided chain]
    B --> C[✅ 1.0.0<br/>money safety, stable]
    C --> D[🔨 1.0.x<br/>follow-ups]
    D --> E[⬜ 2.0<br/>Linux ARM64]
```

| State | Work |
|:--|:--|
| ✅ Done | 1.0.0 stable: worst-case approval, headless consent, never-rebuy resume, safe cancel, guided recovery, member fail-over, readable results |
| 🔨 1.0.x | Account-wide daily maximum across sessions · a caller cap requirement for paid `squad send --yes` · document-local references in non-Tune exports · extra paid-review and resize regression coverage ([details](docs/reports/v1.0.0-deferred.md)) |
| ⬜ Later | Linux ARM64 builds, deferred to 2.0 · a runnable no-key offline demo for installed-app users |

[1.0.0 release notes](docs/release/notes-v1.0.0.md) · [Changelog](CHANGELOG.md). These are plans, not release promises.

<details>
<summary>🧪 Evidence and limits</summary>

| Evidence | Scope |
|:--|:--|
| [Offline review kit](docs/review-kit/v2/README.md) | Executable recovery, setup and lifecycle journeys; synthetic providers |
| [Recorded chain cost example](docs/live-run-costs.md) | One supplied real-model measurement, not a price quote or quality benchmark |
| [Branch verification](docs/install-proof/README.md) | Install attempts, offline checks and remaining gaps |
| [Security review](docs/reports/m6-ops-security.md) | Operations and security checks at its stated revision |

Earlier recordings under [`docs/media/v0.9.0`](docs/media/v0.9.0/index.md) show 0.9.0-beta.1 with synthetic offline fixtures, not live model calls.

</details>

## 🤝 Contributing

🐛 [Report a bug](https://github.com/shoemoney/squad/issues) with your version, terminal and reproduction steps. Keep credentials and private prompts out of reports. Build with the pinned toolchain (`rust-toolchain.toml`) and run the relevant checks before proposing a change. Licensed Apache-2.0: see [LICENSE](LICENSE) and [NOTICE](NOTICE).

---

<div align="center">

🥊 Bring a question. Leave with fewer untested assumptions. 🎉

[Report a bug](https://github.com/shoemoney/squad/issues) · [Releases](https://github.com/shoemoney/squad/releases) · [Back to top](#top)

</div>
