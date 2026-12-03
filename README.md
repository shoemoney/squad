<div align="center">

<a id="top"></a>
<img src="docs/media/banner.svg" alt="Squad terminal banner with model seats and a debate command" width="300">

[![Release](https://img.shields.io/github/v/release/shoemoney/squad)](https://github.com/shoemoney/squad/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Modes](https://img.shields.io/badge/modes-19-green)](#-modes)
[![MCP](https://img.shields.io/badge/MCP-stdio%20%2B%20HTTP-purple)](docs/mcp.md)

</div>

😖 **One model. One confident answer. No idea if it is the best.**

✨ **Let several models attack the question blind, then keep the answer that survives.** Squad is a Rust/Ratatui terminal app that runs models through OpenRouter, with a guided path from competing plans to a saved PRD.

✅ **Watch the tournament.** A historical judged debate averaged **$2.81** ([two measured runs, roster and caveats](docs/costs.md#seven-member-roster-update)); this is an example, not a quote for your run.

![Offline tournament: model entries, peer scores, elimination and champion; synthetic responses from Squad v0.8.0](docs/media/v0.8.0/hero.gif)

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

The installer gets the latest stable release: **v0.8.0 when checked on 2026-12-02**. This branch is **v0.9.0-beta.1**, not a released 1.0. [Install choices and prerequisites](docs/install.md) · [Recording provenance](docs/reports/recordings-evidence/round-7/index.md). The recording uses synthetic offline responses, not a live quality benchmark.

## 🗺️ Contents

| Start | Explore | Reference |
|:--|:--|:--|
| [Why Squad](#-why-it-is-different) | [Guided chain](#-the-guided-chain) | [Pricing and limits](#-pricing-and-limits) |
| [How it works](#-how-it-works) | [All 19 modes](#-modes) | [Fail-over](#-member-fail-over) |
| [Install](#-install) · [First run](#-first-run) | [MCP server](#-mcp-server) | [Troubleshooting](#-troubleshooting) · [Roadmap](#-roadmap) |

## 🥋 Why it is different

| With one chat | With Squad |
|:--|:--|
| You ask for another opinion yourself | Members draft independent tournament entries before seeing competitors' work |
| You reconcile competing answers | Blind rankings and elimination produce a champion; critiques drive revisions |
| You ask whether the plan is safe | Blow it up and Negative Nancy challenge it explicitly |
| You copy the answer into the next prompt | Guided follow-ups carry saved material into the next step |
| You assemble the document yourself | Write the PRD works backward from the result and saves a document |
| You track each call's cost elsewhere | Preflight estimates, reservations and a daily ledger live in the room |

Agreement does not establish truth. Peer judging and a separate judge can both miss mistakes. Trace checks supplied sources; it does not independently research the web.

## 🧠 How it works

The tournament starts blind; later rounds deliberately share anonymous critiques. Other modes have their own visibility rules.

```mermaid
flowchart LR
    Q[Your question] --> E[Independent entries]
    E --> B[Blind peer or judge ranking]
    B --> R[Eliminate and revise]
    R --> B
    B --> W[Champion]
    W --> A[Attack and patch]
    A --> P[Saved PRD]
```

The app sends model requests through OpenRouter and persists room events in SQLite. [Mechanism checks and offline verification](docs/install-proof/README.md) · [Mode reference](docs/modes/README.md).

## 🧭 The guided chain

| Step | What happens |
|:--|:--|
| **Build a plan** | Pick a tournament or another planning mode; enter the question and choose participants |
| **Blow it up** | Challenge the saved plan and read the surviving findings |
| **Patch the holes** | Revise the plan against those findings |
| **Negative Nancy** | Attack, rewrite and attack again |
| **Write the PRD** | Turn the current material into a dependency-ordered document; read the saved result |

Follow the highlighted action after each result. You can choose Write the PRD earlier or open More actions. Refusals can offer a smaller summary, staged PRD, different models or an editable brief; each changes what is admitted and is checked again before dispatch.

![Offline chain: stale-worker finding, fenced-write patch and saved PRD headings; synthetic responses from Squad v0.8.0](docs/media/v0.8.0/chain.gif)

## 🥊 Modes

| Mode | What you get |
|:--|:--|
| 🥊 Debate · `$debate` | Two members argue; an optional judge scores and rules. |
| 🏆 Tournament · `$tournament` | Blind entries compete through elimination; peers or a judge rank them. |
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

Use `squad modes` for the offline inventory. [Input formats and detailed mode pages](docs/modes/README.md). Negative Nancy also accepts `$why_it_fails`.

## 💸 Pricing and limits

| Before you start | What it means |
|:--|:--|
| **Expected cost** | A forecast based on the selected models and work; not a fixed price |
| **Upper bound / reservation** | Conservative headroom including bounded attempts; not the expected bill |
| **Confirmation** | Expected cost above `SQUAD_DEBATE_CONFIRM_USD` (default **$2**) requires approval; guided setup also shows a checked summary |
| **Daily limit** | `SQUAD_DAILY_MAX_USD` defaults to **$150**; each attempt must fit its reservation before dispatch |
| **Free roster** | Setup offers free models and a free judge; an OpenRouter key is still required. Availability, rate limits and context sizes vary |

Paid models spend your OpenRouter credit. A run can start and later stop at the daily limit; approval does not guarantee completion. Unknown receipts can retain reserved funds until reconciled. [Pricing, free setup and limits](docs/pricing-and-limits.md) · [Historical measured costs](docs/costs.md).

## 🛟 Member fail-over

When an eligible step exhausts its attempts, Squad can replace the failed model with another room member, preserving the role and input. Paid replacements must fit the original call bound; free replacements stay free. Completed work is retained and recovery is disclosed.

<details>
<summary>Where replacement stops</summary>

A peer ballot stays with its assigned voter, and Tune keeps its frozen executor. An exhausted roster can still leave a failed or partial result. Multi-member stages can retain disclosed missing replies. [Recovery details](docs/troubleshooting.md).

</details>

## 🔌 MCP server

```bash
squad mcp
```

Use the same roster and daily budget from a coding client over stdio or authenticated Streamable HTTP. Direct review tools cover tournament, Grill, Forge, Blow it up and Negative Nancy. Paid direct reviews require an explicit `max_usd`; legacy self-confirmation is a separate opt-in.

[Server, cost authorization and limitations](docs/mcp.md) · [Client configurations](docs/mcp-clients.md) · [Offline examples](docs/mcp-fixture-examples.md).

## 📦 Install

| Platform | Prerequisites | Route |
|:--|:--|:--|
| macOS Apple silicon | Bash, curl, trusted certificates, tar and xz | One-line installer above, [Homebrew or manual archive](docs/install.md) |
| Linux x64 | Same tools; **glibc 2.35+** | Installer, [Homebrew or manual archive](docs/install.md) |
| Source on supported platforms | Git, pinned Rust **1.99.1**, a C compiler/linker; Xcode Command Line Tools on macOS | [Locked Cargo build](docs/install.md#from-source) |

No prebuilt Intel Mac, Windows, Linux arm64 or musl/Alpine release is supplied. Those platforms are not verified here. Homebrew installs the published stable formula, currently v0.8.0; the tap has no beta formula. Use a published release tag with the installer, or build this beta branch from source. [Copy-paste instructions and install transcripts](docs/install.md).

## 🚀 First run

```bash
export PATH="$HOME/.local/bin:$PATH"
squad
```

You should see key setup if no key is configured, then the model picker and guided start. Choose the free roster, save the selection, choose Build a plan, and enter a question. Do not paste a key into a room message.

![Offline guided start: Build a plan, tournament setup, participants, scores and champion in Squad v0.8.0](docs/media/v0.8.0/guided-start.gif)

[First-run walkthrough and keys](docs/getting-started.md). `squad doctor` checks setup offline; `squad -r` resumes the newest session. A bare `squad` starts a new session.

## 🔧 Troubleshooting

| You see | Next step |
|:--|:--|
| Key required / rejected | Use setup to add or replace your OpenRouter key |
| `DAILY_MAX_REACHED` | Reduce the work or use cheaper models; inspect spend and reservations before raising the daily cap |
| `COST_UNKNOWN` | Refresh/check catalog pricing; Squad refuses an unpriceable attempt |
| Room already open | Close the process using that session, or start a separate session |
| Context too large | Choose an offered summary/staged recovery or reduce supplied material |
| `Terminal too small` | Resize to at least **80×24** |
| Plain mode explains headless alternatives | Use `squad modes`, `squad send` or MCP; plain mode is not the full interactive wizard |

[Real error messages and recovery commands](docs/troubleshooting.md) · [Terminal support](docs/terminal-support.md) · [Accessibility and scripting](docs/accessibility-and-scripting.md).

## 📍 Roadmap

| State | Work |
|:--|:--|
| ✅ Done | Guided chain, 19 modes, free setup, saved reports and MCP review tools |
| 🚧 In progress | v0.9.0-beta.1 validation: readable results, checked recovery and member fail-over |
| 📋 Planned | 1.0 release after validation; broader platform and human accessibility verification |

[Beta release-note draft](docs/release/notes-v0.9.0-beta.1.md) · [1.0 release-note draft](docs/release/notes-v1.0.0.md) · [Changelog](CHANGELOG.md). These are plans, not release promises.

## 📄 License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

---

[Report a bug](https://github.com/shoemoney/squad/issues) · [Releases](https://github.com/shoemoney/squad/releases) · [Back to top](#top)
