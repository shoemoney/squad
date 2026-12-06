<div align="center">

<a id="top"></a>
<img src="docs/media/banner.svg" alt="Squad terminal banner with model seats" width="100">

![Status](https://img.shields.io/badge/status-stable-green)
![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Language](https://img.shields.io/badge/language-Rust-orange)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20x64-purple)

</div>

😖 **Pain:** One answer. Is it best?

✨ **Potential:** Independent answers. A plan that survives critique.

✅ **Proof:** **$1.15** ([supplied run](docs/live-run-costs.md)). Demo: synthetic offline answers.

**Squad: models compete in your terminal through OpenRouter.**

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

![Recorded beta offline tournament: blind entries, peer scores, elimination and champion; synthetic answers](docs/media/v0.9.0/hero.gif)

Independent entries become a named champion. **Synthetic offline fixture.**

![Existing champion crop: Claude wins and the result is saved](docs/media/v0.9.0/evidence/hero/window-sources/champion-panel-0.png)

**Champion: Claude. Result saved.** [Open full-size recording](docs/media/v0.9.0/hero.gif).

**Many minds, one room, a plan you can take away.**

> **Source version:** this branch reports **1.0.0**. The installer and Homebrew select published stable releases, which can be older. [Version choices](docs/install.md) · [Recording provenance](docs/media/v0.9.0/index.md).

## What’s new in 1.0.0

This version adds checked guided recovery, state-preserving help, clearer saved results and member fail-over. Press `d` in a saved reader for technical details, F7 for earlier notices, and F1 for help. Ctrl+C cancels active work first and quits when idle; Esc returns to the previous choice. Credential reflection is redacted from provider and MCP results. [Changelog](CHANGELOG.md).

Updates on this branch keep the **1.0.0** version until 1.0 is tagged. Paid approval requires a fresh press of the key printed beside Run, with the complete quote visible. Markdown readers also preserve spaces after wrapped zero-width content, including indented lists.

Paid room work uses the worst-case ceiling to decide whether explicit approval is required. Enter never approves a quote above your confirmation limit. In a terminal, `squad run plan` prompts before each paid stage. Every headless paid plan stage requires `--yes --max-usd <cap>`. The review covers the whole planned action, including model checks that need approval. The session ledger distinguishes reported charges, conservative estimates and money still held for unfinished calls. Existing sessions upgrade to saved-data version 28 with a recovery copy before migration.

## 🗺️ Contents

<details open>
<summary>📋 Navigation</summary>

| Start | Explore | Reference |
|:--|:--|:--|
| [Why Squad](#-why-it-is-different) | [Guided chain](#-the-guided-chain) | [Pricing and limits](#-pricing-and-limits) |
| [How it works](#-how-it-works) | [All 19 modes](#-modes) | [Fail-over](#-member-fail-over) |
| [Install](#-platform-grid) · [First run](#-quick-start) | [MCP server](#-tool-server-for-coding-agents) | [Troubleshooting](#-troubleshooting) · [Roadmap](#-roadmap) |

</details>

## 🥋 Why it is different

<details open>
<summary>📋 Comparison</summary>

| With one chat | With Squad |
|:--|:--|
| You ask for another opinion yourself | Members draft independent tournament entries before seeing competitors' work |
| You reconcile competing answers | Blind rankings and elimination produce a champion; critiques drive revisions |
| You ask whether the plan is safe | Blow it up and Negative Nancy challenge it explicitly |
| You copy the answer into the next prompt | Guided follow-ups carry saved material into the next step |
| You assemble the document yourself | Write the PRD works backward from the result and saves a document |
| You track each call's cost elsewhere | Preflight estimates, reservations and a daily ledger live in the room |

</details>

Agreement does not establish truth. Peer judging and a separate judge can both miss mistakes. Trace checks supplied sources; it does not independently research the web.

## 💡 Core ideas

```mermaid
mindmap
  root((Squad))
    Draft
    Challenge
    Save
```

## 🧠 How it works

The tournament starts blind; later rounds deliberately share anonymous critiques. Other modes have their own visibility rules.

```mermaid
flowchart TD
    Q[Question] --> E[Independent drafts]
    E --> B[Blind ranking]
    B --> W[Champion]
    W --> P[Attack, patch, save]
```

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

</details>

The app sends model requests through OpenRouter and persists room events in SQLite. [Mechanism checks and offline verification](docs/install-proof/README.md) · [Mode reference](docs/modes/README.md).

## 🧭 The guided chain

![Recorded beta start menu: Build a plan, Break something, Just chat and mode preview; offline synthetic fixture](docs/media/v0.9.0/start-menu.gif)

Choose Build a plan, Break something or Just chat. **Synthetic offline fixture.** [Open full-size recording](docs/media/v0.9.0/start-menu.gif).


<details open>
<summary>📋 Chain steps</summary>

| Step | What happens |
|:--|:--|
| **Build a plan** | Pick a tournament or another planning mode; enter the question and choose participants |
| **Blow it up** | Challenge the saved plan and read the surviving findings |
| **Patch the holes** | Revise the plan against those findings |
| **Negative Nancy** | Attack, rewrite and attack again |
| **Write the PRD** | Turn the current material into a dependency-ordered document; read the saved result |

</details>

Follow the highlighted action after each result. You can choose Write the PRD earlier or open More actions. Refusals can offer a smaller summary, staged PRD, different models or an editable brief; each changes what is admitted and is checked again before dispatch.

![Offline chain: stale-worker finding, fenced-write patch and saved PRD headings; synthetic responses from Squad 0.9.0-beta.1](docs/media/v0.9.0/chain.gif)

The default chain ends in a saved PRD and reader. **Synthetic offline fixture.**

![Existing PRD overview crop: Save jobs. Fence writes. Bound retries.](docs/media/v0.9.0/evidence/chain/window-sources/prd-panel-1.png)

**Saved PRD overview:** Save jobs. Fence writes. Bound retries. [Open full-size recording](docs/media/v0.9.0/chain.gif).

## 🥊 Modes

🏆 Build: Tournament · 💣 Challenge: Blow it up · 📋 Finish: Bass Ackwards PRD.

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
| 💁 Negative Nancy · `$negative_nancy` | List reasons a plan fails, revise it, then attack again. |
| 📖 Readback · `$readback` | Surface conflicting readings of a spec and ask you to resolve them. |
| 🐛 Debug · `$debug` | Narrow a failure using tests you run and results you supply. |
| 🔍 Trace · `$trace` | Audit claims against a source packet you supply. |
| 🏅 Rank · `$rank` | Order supplied items through pair comparisons and audit cycles. |
| 🎛️ Tune · `$tune` | Compare prompt revisions on a frozen suite with held-out cases. |
| 🍑 Bass Ackwards PRD · `$bass_ackwards_prd` | Work backward from the finished result to a saved PRD. |

Start with `$tournament <brief>` to enter the first four available roster members.
Use `@all $tournament <brief>` for everyone, or name the entrants.

If a saved member uses the reserved nickname `judge` or `peers`, rename that seat
with `squad sessions rename-member <session-id> <old-nick> <new-nick>`.
The rename keeps the saved transcript.

Tournament streams submissions and shows each saved ballot and critique. The
session's `log.md` sits beside `squad.db`. Page Up past the live transcript reads
earlier rounds from that file. F7 toggles the compact scoreboard, and
`/export tournament` writes the full saved exchange.

</details>

Use `squad modes` for the offline inventory. [Input formats and detailed mode pages](docs/modes/README.md). Negative Nancy also accepts `$why_it_fails`.

## 📖 Read the result

![Recorded beta saved-result reader: filename, champion, answer, rankings and navigation; offline synthetic fixture](docs/media/v0.9.0/result-reader.gif)

Read the saved answer before opening supporting details. **Synthetic offline fixture.** [Open full-size recording](docs/media/v0.9.0/result-reader.gif).

The saved document leads with the result. Supporting evidence and Run details stay available. [Sessions and saved files](docs/getting-started.md#-sessions-and-saved-files).

## 💸 Pricing and limits

<details open>
<summary>📋 Cost preview</summary>

| Before you start | What it means |
|:--|:--|
| **Expected cost** | A forecast based on the selected models and work; not a fixed price |
| **Upper bound / reservation** | Conservative headroom including bounded attempts; not the expected bill |
| **Confirmation** | By default, prepared ordinary and contest quote ceilings above **$2** require approval |
| **Session limit** | Default **$150** per session, resetting each local calendar day; each attempt must fit its reservation before dispatch. Separate sessions do not share this ceiling |
| **Free roster** | Setup offers free models and a free judge; an OpenRouter key is still required. Availability, rate limits and context sizes vary |

</details>

Settings include `SQUAD_CONFIRM_USD` for ordinary confirmation (default $2), `SQUAD_DEBATE_CONFIRM_USD` for contest confirmation, and `SQUAD_DAILY_MAX_USD` for the session limit. This is not an account-wide daily ceiling: starting a new session starts a separate ledger. [Full settings and explanations](docs/pricing-and-limits.md).

Press the printed approval key once (`y` or Shift+`Y` on a cost review). Held keys, unprinted number shortcuts and Ctrl/Alt combinations do not approve. **Modified Enter does nothing while a spending review is open.** Enter runs work only when the displayed confirmation limit permits it; a recovery choice that only opens the required cost review can remain the default without spending. On a review above the limit, Enter goes Back and Run needs its explicit key. Resizing or covering the quote requires it to be shown again before approval.

Paid models spend your OpenRouter credit. When the likely cost fits but the full reservation does not, a stage can offer a hard remaining-budget ceiling; its warning explains that work may stop and the result may be partial. A run can start and later stop at the session limit; approval does not guarantee completion. Unknown receipts can retain reserved funds until reconciled. [Pricing, free setup and limits](docs/pricing-and-limits.md) · [Historical measured costs](docs/costs.md).

## 🛟 Member fail-over

![Recorded beta free preview, Gemini failure, OpenAI takeover and completed patch; offline synthetic fixture](docs/media/v0.9.0/member-failover.gif)

Gemini fails; OpenAI takes over the patch and finishes. **Synthetic offline fixture.**

![Existing native-size crop: Gemini failed](docs/media/v0.9.0/evidence/member-failover/window-sources/takeover-panel-0.png)

![Existing native-size crop: OpenAI is patching](docs/media/v0.9.0/evidence/member-failover/window-sources/takeover-panel-1.png) [Open full-size recording](docs/media/v0.9.0/member-failover.gif).


When an eligible step exhausts its attempts, Squad can replace the failed model with another room member, preserving the role and input. Paid replacements must fit the original call bound; free replacements stay free. Completed work is retained and recovery is disclosed.

<details>
<summary>Where replacement stops</summary>

A peer ballot stays with its assigned voter, and Tune keeps its frozen executor. An exhausted roster can still leave a failed or partial result. Multi-member stages can retain disclosed missing replies. [Recovery details](docs/troubleshooting.md).

</details>

## 🔌 Tool server for coding agents

```bash
squad mcp
```

Use the same roster and session budget from a coding client over stdio or authenticated Streamable HTTP. Direct review tools cover tournament, Grill, Forge, Blow it up and Negative Nancy. Paid direct reviews require an explicit `max_usd` cap. Direct reviews whose worst-case cost exceeds `SQUAD_CONFIRM_USD` (default $2) require the server to be started with `--allow-self-confirm`.

[Server, cost authorization and limitations](docs/mcp.md) · [Client configurations](docs/mcp-clients.md) · [Offline examples](docs/mcp-fixture-examples.md).

## 🚀 Quick start

```bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad setup
squad
```

The one-line installer selects the latest **published stable release**. Run `squad --version` and select its tag on GitHub for the matching documentation.

The default stable install needs explicit `squad setup` first: you should see key entry and the model picker. On this beta, a fresh interactive `squad` opens model setup even when your key is already in the environment. Choose the free roster, save the selection, choose Build a plan, and enter a question. Do not paste a key into a room message.

Paid setup offers Cheap, Mid and Premium presets and defaults to Mid: three proven models around the middle of the available price range. The sets can overlap; their prices are shown. Before the first paid tournament, review the forecast for the whole five-stage chain.

Concrete fallback IDs are listed in the [configuration example](.env.example). The default free judge is Ernie, selected from its recorded judging evidence; this does not claim complete catalog proof.

![Offline setup: masked fixture key followed by free model roster in the recorded beta](docs/media/v0.9.0/setup.gif)

The key is masked; setup then offers the free roster. **Synthetic offline fixture.** [Open full-size recording](docs/media/v0.9.0/setup.gif).

[First-run walkthrough and keys](docs/getting-started.md). `squad doctor` checks setup offline; `squad -r` resumes the newest session. Use `squad -r <session-id>` or `squad --resume <session-id>` to select a known session. A bare `squad` starts a new session.

There is no offline demo in the installed app yet. The recordings use developer fixtures from this repository. Interactive use needs an OpenRouter key, including for free models. Squad compares independent model answers, lets models review them, and saves the result. A first contest using only catalog-priced free models costs **$0**; provider availability and rate limits still apply.

## ⌨️ Command reference

<details open>
<summary>📋 Commands</summary>

| Command | Purpose |
|:--|:--|
| `squad modes` | List available modes offline |
| `squad run plan` | Run or resume a planning chain |
| `squad theme` | List or create themes |
| `squad setup` | Configure a key and roster |
| `squad mcp` | Serve the tool protocol |
| `squad send` | Submit a room message |
| `squad export` | Export saved results |
| `squad catalog` | Browse the model catalog |
| `squad models` | Print the roster |
| `squad sessions` | List saved sessions |
| `squad doctor` | Check setup |
| `squad help` | Show command help |

`squad run plan` shows the worst-case cost of each new paid stage and asks `[y/N]` in a terminal (Enter declines). In automation, use `squad run plan 'your goal' --yes --max-usd <cap>`, replacing `<cap>` with your reviewed USD limit. Free stages need neither flag. Each paid stage must fit the remaining cap before it starts. Once a stage has attempts, the plan counts the greatest of its approved ceiling, known charges, and unsettled liability against the cap. A run refused before dispatch (exit 6 or 8) leaves its pending Tournament in place; replay with `squad -r run plan --yes --max-usd <cap>` to adopt it. SIGTERM pauses the plan like Ctrl+C.

Use `squad -r run plan` in the same data directory to resume. Completed stages are skipped and any unsettled charges on them are shown. An approved stage can continue work that was never sent. Include both paid flags again if a headless resume would dispatch paid work.

| Exit | Planning chain |
|:--|:--|
| 4 | Saved plan state is unreadable or invalid. |
| 6 | The next stage exceeds the remaining cap. Earlier results stay saved. This also applies when the displayed PRD quote exceeds the allowance. |
| 8 | Paid consent is missing, or an unfinished stage has an unknown outcome or unsettled charge. For an uncertain stage, Squad prints a stage-specific `squad send` command with an explicit cap. A PRD receipt that fails validation or exceeds the allowance, or a quote that changes after consent, also exits 8. |

An ordinary reply sent with the printed command can spend up to its explicit cap and prompts only above your confirmation threshold.

[CLI reference](docs/cli.md#squad-run-plan) · [Benchmark setup](docs/bench-runner.md).

</details>

Generated from the branch binary's `--help`; [captured output](docs/install-proof/refresh-branch-offline.txt). Use `squad <command> --help` for flags.

## 📦 Platform grid

<details open>
<summary>📋 Platforms</summary>

| Platform | Install |
|:--|:--|
| macOS arm64 | [Installer or archive](docs/install.md) |
| Linux x64 | [Installer or archive](docs/install.md) |
| Source | [Locked build](docs/install.md#from-source) |

</details>

Prerequisites: Bash, curl (or wget), CA certificates, tar (plus xz when tar lacks built-in support) and a SHA-256 tool (`sha256sum` or macOS `shasum`). Standard utilities and platform-specific checks are listed in [the install guide](docs/install.md#-prerequisites). No awk is required. Installer and demo recovery examples are in [the install guide](docs/install.md). Missing commands are diagnosed before download. Keep the printed `--dir` when uninstalling a custom location. Linux needs glibc **2.35+**. Source needs Git, Rust **1.99.1** and a C compiler/linker (Xcode Command Line Tools on macOS).

No prebuilt Intel Mac, Windows, Linux arm64 or musl/Alpine release is supplied. Those platforms are not verified here. Homebrew installs the published stable formula; check `squad --version` after installing. The tap has no beta formula. Use a published release tag with the installer, or build this beta branch from source. [Copy-paste instructions and install transcripts](docs/install.md).

## 🔧 Troubleshooting

<details open>
<summary>📋 Recovery</summary>

| You see | Next step |
|:--|:--|
| Key required / rejected | Use setup to add or replace your OpenRouter key |
| `DAILY_MAX_REACHED` | Reduce the work or use cheaper models; inspect spend and reservations before raising the daily cap |
| `COST_UNKNOWN` | Refresh/check catalog pricing; Squad refuses an unpriceable attempt |
| Room already open | Close the process using that session, or start a separate session |
| Context too large | Choose an offered summary/staged recovery or reduce supplied material |
| `Terminal too small` | Resize to at least **80×24** |
| Plain mode explains headless alternatives | Use `squad modes`, `squad send` or MCP; plain mode is not the full interactive wizard |

</details>

[Real error messages and recovery commands](docs/troubleshooting.md) · [Terminal support](docs/terminal-support.md) · [Accessibility and scripting](docs/accessibility-and-scripting.md).

## 📍 Roadmap

```mermaid
flowchart TD
    D[Guided chain] --> V[Beta validation]
    V --> R[Stable]
```


<details open>
<summary>📋 Release states</summary>

| State | Work |
|:--|:--|
| ✅ Done | Guided chain and saved PRD — [green offline journey](docs/install-proof/refresh-offline-journeys.json); [scoped integration checks](docs/reports/v0.9.0-beta.1/report.md) |
| 🔨 In progress | v1.0.0 validation: readable results, checked recovery and member fail-over |
| ⬜ Planned | 1.0 release after validation; broader platform and human accessibility verification |
| ⬜ Planned | A runnable no-key offline demo for installed-app users |

</details>

[Beta release-note draft](docs/release/notes-v0.9.0-beta.1.md) · [1.0 release-note draft](docs/release/notes-v1.0.0.md) · [Changelog](CHANGELOG.md). These are plans, not release promises.

## 🧪 Evidence and limits

<details open>
<summary>📋 Verification scope</summary>

| Evidence | Scope |
|:--|:--|
| [Offline review kit](docs/review-kit/v2/README.md) | Executable recovery, setup and lifecycle journeys; synthetic providers |
| [Integration and end-to-end journeys](docs/reports/v0.9.0-beta.1/report.md) | Revision-specific focused passes, recovery journeys and unresolved review findings |
| [Security review](docs/reports/m6-ops-security.md) | Recorded operations/security checks at its stated revision |
| [Recorded chain cost example](docs/live-run-costs.md) | Recorded real-model cost, separate from synthetic recordings |
| [Branch verification](docs/install-proof/README.md) | Install attempts, offline checks and remaining gaps |

</details>

## 📄 License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## 🤝 Contributing

🐛 [Report a bug](https://github.com/shoemoney/squad/issues) with your version, terminal and reproduction steps. Keep credentials and private prompts out of reports. Build with the pinned toolchain and run the relevant checks before proposing a change.

---

🥊 Bring a question. Leave with fewer untested assumptions.

[Report a bug](https://github.com/shoemoney/squad/issues) · [Releases](https://github.com/shoemoney/squad/releases) · [Back to top](#top)
