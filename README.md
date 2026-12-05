<div align="center">

<a id="top"></a>
<img src="docs/media/banner.svg" alt="Squad: the word SQUAD in terminal pixels above six model seats" height="78">

![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange)
![Beta tag: 0.9.0-beta.1](https://img.shields.io/badge/beta_tag-0.9.0--beta.1-blue)
![Language: Rust](https://img.shields.io/badge/language-Rust-orange)
![Platforms: macOS arm64 and Linux x64](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20x64-informational)
![20+ built-in model rows](https://img.shields.io/badge/built--in_model_rows-20%2B-blue)
![Next: 1.0.0 in qualification](https://img.shields.io/badge/1.0.0-in%20qualification-yellow)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

</div>

<a href="docs/media/v1.0.0/hero.gif"><img align="right" width="380" src="docs/media/v1.0.0/hero-close.gif" alt="Close-up terminal recording of a peer-voted blind tournament: scores, an elimination and a named champion. Synthetic offline fixture."></a>

<h2>⚡ TL;DR</h2>

😖 **Pain:** One AI, one confident answer, and no way to tell if it holds up.

✨ **Potential:** Several models answer alone, rank each other blind, and the winner is attacked, patched and written up with you choosing which work to approve.

✅ **Proof:** a [historical live run from question to saved PRD for **$0.29**](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md) (Cheap class, 1.0 candidate, 2026-12-03). The adjacent recording is a **demonstration fixture with synthetic answers and prices**; final-build footage is still to come. Squad is a Rust terminal app; this installs the latest **published stable release**:

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
```

<sub>🎞️ Close-up of the 1.0 candidate on the synthetic offline fixture: real behavior, synthetic answers and prices. [Open the full recording](docs/media/v1.0.0/hero.gif)</sub>

<br clear="right">

---

**🥊 Many minds, one room, a plan that survived attack.** Rust and Ratatui, every model call through OpenRouter, sessions in local SQLite, 19 modes, 20+ built-in model rows ([how counted](#model-count)), and [4,000+ automated tests measured at `2380d62ae0`](docs/reports/v1.0.0-first-run-and-attack-recovery.md) (a historical floor, not a current-release passing count).

> 🧪 **Prerelease.** The repository’s beta tag is **v0.9.0-beta.1**. The installer resolves GitHub’s current stable release at installation time; check `squad --version` afterward. **1.0.0 is in release qualification and is not released.** 🆕 marks what is only on the 1.0 candidate. [Which version do I get?](docs/install.md)

## 📚 Contents

| | |
|:--|:--|
| **🌱 Start** | [🚀 Quick start](#-quick-start) · [🧭 The guided chain](#-the-guided-chain) · [💡 How it works](#-how-it-works) · [🥋 Why it is different](#-why-it-is-different) |
| **🧭 Explore** | [🥊 All 19 modes](#-modes) · [📖 Read the result](#-read-the-result) · [🧰 Around the room](#-around-the-room) · [🔌 Tool server](#-tool-server-for-coding-agents) |
| **📚 Reference** | [💸 Pricing and limits](#-pricing-and-limits) · [🛟 Member fail-over](#-member-fail-over) · [🎹 Commands](#-command-reference) · [📦 Platforms](#-platform-grid) · [🔧 Troubleshooting](#-troubleshooting) · [🚦 What's new](#-whats-new) · [📍 Roadmap](#-roadmap) · [🧪 Evidence](#-evidence-and-limits) |

## 🚀 Quick start

🧪 **Install evidence:** the published stable and beta routes were checked on fresh Linux containers. The native Mac rehearsal used a release candidate. Final 1.0.0 install checks are pending. [Tested routes and versions](docs/install-proof/README.md)

💾 **Upgrading from the beta or an unreleased build?** The unreleased 1.0 plan upgrades saved-data versions 26 or 27 to 28 after saving a recovery copy beside each session database. <!-- pending: schema-28 --> Read the [numbered upgrade and recovery-copy rollback steps](docs/release/notes-v1.0.0.md#-upgrade-from-v090-beta1) before opening your saved sessions.

**Install the current stable channel.** You need:

| 🧰 Before you start | |
|:--|:--|
| 💻 A machine | macOS arm64, or Linux x64 with glibc 2.35+ |
| 🛠️ Tools | Bash, curl, CA certificates, tar (plus xz if tar lacks it), `sha256sum` or macOS `shasum` |
| 🖥️ A terminal | At least 80 columns by 24 rows |
| 🔑 An OpenRouter key | [openrouter.ai/keys](https://openrouter.ai/keys). Catalog-priced free models still need a key; OpenRouter determines account eligibility |

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh | bash
export PATH="$HOME/.local/bin:$PATH"
squad --version
squad setup
squad
```

> 👀 **Stable install:** the installer prints `Checksum verified.` then `Installed squad … to ~/.local/bin/squad` (and tells you how to add `~/.local/bin` to your PATH if it is not there). `squad --version` identifies the installed release.

> 🆕 **1.0 candidate walkthrough:** The following setup and start-menu screens are from the candidate. The installed stable version may show different screens. `squad setup` opens a key entry screen and a model picker: paste your key, choose free models and a free judge for a first try, and save the roster. `squad` then opens the start menu: **Build a plan**, **Break something**, **Just chat**.

<details>
<summary>🧪 What the install checks covered</summary>

| Route | Recorded result |
|:--|:--|
| 🐧 Stable shell installer | Fresh Debian and Fedora containers verified checksums, version and help. The stable release at the time was v0.8.0. |
| 📌 Explicit beta tag | Fresh Linux installs verified v0.9.0-beta.1, including a custom destination. |
| 🍎 Native Mac candidate | The separate rehearsal records which candidate checks passed and what still needed release acceptance. |

The 1.0.0 publication checks are still pending. [Linux install evidence](docs/install-proof/README.md) · [Native Mac rehearsal](docs/reports/v1.0.0-release-rehearsal-macos.md)

</details>

🔐 **Choose a safe key-entry route:**

1. **Recommended:** `squad setup` uses masked entry and saves privately when you finish.
2. **Session only:** use the [hidden prompt](docs/getting-started.md#-keep-your-key-out-of-shell-history), never a key pasted into a command.
3. **Private settings file:** create it through `squad setup --env-file /absolute/private/squad.conf`; reuse the path, not the key, in client commands.

**Your first plan:** choose **Build a plan**, pick **Tournament**, type a question, choose participants, read the checked summary and follow its printed approval key. For the first guided Tournament above the confirmation threshold, press `3` or `T` to keep the roster and approve. Enter backs out when Enter approval is unavailable. The reader shows the saved file name. `/save [path]` saves the result somewhere you choose; a finished PRD gets a `-prd.md` name. Sessions live under `~/.local/share/squad` on Linux and `~/Library/Application Support/squad` on macOS. `squad -r` resumes the newest session; a bare `squad` starts a new one. [Walkthrough](docs/getting-started.md)

| 📥 Other ways to install | Command or page |
|:--|:--|
| 🍺 Homebrew, after verifying the published tap version | `brew install shoemoney/tap/squad` |
| 🧪 The tagged beta, in its own folder (optional) | To install the beta, select its tag with the commands below; see the [install guide](docs/install.md) |
| 🦀 Source | [Locked build](docs/install.md#from-source), Rust 1.99.1 |

```bash
curl -fsSL https://raw.githubusercontent.com/shoemoney/squad/main/install.sh -o install.sh
bash install.sh --version v0.9.0-beta.1 --dir "$HOME/.local/bin/squad-beta"
"$HOME/.local/bin/squad-beta/squad" --version
"$HOME/.local/bin/squad-beta/squad" setup
"$HOME/.local/bin/squad-beta/squad"
```

To resume a specific session, use `squad -r <session-id>` with its UUID or a unique
prefix of at least eight characters. `squad sessions` lists the saved IDs.

### 🆕 Coming in 1.0

| | Earlier stable behavior (v0.8.0) | 🆕 1.0 candidate |
|:--|:--|:--|
| 🚪 **First run** | Interactive `squad` opens setup for a missing or invalid key; `squad setup` also works | Same key-triggered setup, plus roster selection when a new session has a valid key but only implicit default member models |
| 🔑 **Key** | Key entry screen and model picker | Masked key entry, a key check, then roster choice. The key is saved only when you finish setup or explicitly choose to save it |
| 🎚️ **Paid presets** | Choose models yourself | **Cheap**, **Mid-price** (default) and **Premium** presets, prices shown |
| 💸 **Price prompt** | A cost preview before paid contests | A likely and a maximum price before each paid chain step ([details](#-pricing-and-limits)) |

**🆕 What a fresh `squad` does on the 1.0 candidate:**

```mermaid
flowchart TD
    A[Fresh squad] --> B[Key check]
    B --> C[Free or paid]
    C --> D[Pick roster]
    D --> E[Key saved if chosen]
    E --> F[First room]
    F ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: setup opens by itself, checks your key, asks free or paid, lets you pick a roster, saves the key only if you finish or choose to, then opens your first room.</sub>

<picture>
  <source media="(max-width: 700px)" srcset="docs/media/v1.0.0/setup-close.gif">
  <img src="docs/media/v1.0.0/setup.gif" alt="Terminal recording of first-run setup on a fresh home: automatic setup, a masked key, a key check, a model roster and an explicit save. Synthetic offline fixture.">
</picture>

<sub>🎞️ 1.0 candidate on the synthetic offline fixture (placeholder key, no provider calls). Narrow screens get a close-up crop. [Open the full recording](docs/media/v1.0.0/setup.gif)</sub>

## 🧭 The guided chain

The headline journey. Follow each screen’s printed action; ordinary expert confirmation can select Back.

```mermaid
%%{init: {"flowchart": {"rankSpacing": 14, "padding": 4}}}%%
flowchart TD
    T[🏆 Tournament] --> B[💣 Blow it up]
    B --> P[🩹 Patch]
    P --> N[💁 Negative Nancy]
    N --> R[📋 Write the PRD]
    R --> F[(📄 Saved PRD)]
    F ~~~ Z1[" "]
    style Z1 fill:none,stroke:none
```

<sub>The table below is the same chain in words.</sub>

| Step | What happens |
|:--|:--|
| 🏆 **Tournament** | Pick a question and participants; blind entries compete to a champion |
| 💣 **Blow it up** | Attack the winner and read the findings that survive |
| 🩹 **Patch** | Revise the plan against those findings |
| 💁 **Negative Nancy** | Attack, rewrite and attack again |
| 📋 **Write the PRD** | Turn the material into a dependency-ordered document and save it |

Follow the highlighted action after each result. You can jump to Write the PRD earlier or open More actions. Refusals can offer a smaller summary, a staged PRD, different models or an editable brief; each change is checked again before anything is sent.

<picture>
  <source media="(max-width: 700px)" srcset="docs/media/v1.0.0/chain-close.gif">
  <img src="docs/media/v1.0.0/chain.gif" alt="Terminal recording of the full guided chain: start menu, a whole-path price review, Blow it up, Patch, Negative Nancy and a saved PRD. Synthetic offline fixture.">
</picture>

<sub>🎞️ 1.0 candidate on the synthetic offline fixture, from Build a plan through the price review to the saved PRD. Narrow screens get a close-up crop. [Open the full recording](docs/media/v1.0.0/chain.gif)</sub>

<details>
<summary>🎬 The start menu</summary>

![Terminal recording of the start menu: Build a plan, Break something and Just chat, then the guided mode choices. Synthetic offline fixture.](docs/media/v1.0.0/start-menu.gif)

<sub>🎞️ 1.0 candidate on the synthetic offline fixture. [Open the GIF file](docs/media/v1.0.0/start-menu.gif)</sub>

</details>

## 💡 How it works

The tournament starts blind. Later rounds deliberately share anonymous critiques. Other modes have their own visibility rules.

```mermaid
flowchart TD
    A[You ask] --> B[Entries, names hidden]
    B --> C[Peers score blind]
    C --> D[Lowest eliminated]
    D --> E[Champion saved]
    E ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: each model writes an entry without seeing the others, every model scores the others' entries blind, valid ballots or honorary judging determine the elimination. If quorum fails and the honorary judge is unavailable, the run can stop without a champion.</sub>

<picture>
  <source media="(max-width: 700px)" srcset="docs/media/v1.0.0/hero-close.gif">
  <img src="docs/media/v1.0.0/hero.gif" alt="Terminal recording of a peer-voted blind tournament: contrasting entries, an elimination, a named champion and a saved result. Synthetic offline fixture.">
</picture>

<sub>🎞️ The full tournament on the synthetic offline fixture; narrow screens get the close-up. [Open the full recording](docs/media/v1.0.0/hero.gif)</sub>

🏆 **1.0 tournament candidate:** `$tournament <brief>` selects the first four available members by default. Add `@all` for everyone, name specific entrants with `@mentions`, or add `@judge` for a single judge instead of participants judging. The honorary judge can break a tie or score a round with too few valid ballots. The saved session’s `log.md` records the committed tournament evidence alongside the session database. This behavior was checked against the tournament-on-RC source at `b5170ba07`.


| 💡 Idea | What it means |
|:--|:--|
| 🥊 **Compete** | Models answer independently, rank each other blind, and the weakest is eliminated until one champion remains |
| 💣 **Challenge** | The champion is attacked, patched and attacked again before you rely on it |
| 💾 **Save** | Sessions live in local SQLite; results and PRDs save as files |
| 💸 **Spend safely** | A price is shown before paid work; a per-session daily limit applies; catalog-priced free models can still report unexpected provider charges |
| 🛟 **Recover** | Eligible failures can offer another member for the same role |
| 🔌 **Plug in** | The same room is available to coding agents as a tool server |

<details>
<summary>🔍 One request, step by step</summary>

1. You type a question and choose participants.
2. A paid guided contest shows a likely and a maximum price.
3. You use the printed approval action: guided review may offer Enter; ordinary expert confirmation requires Y.
4. The room commits the work to SQLite.
5. Members get independent assignments through OpenRouter.
6. Entries and critiques come back and are persisted.
7. You read the result and choose the next step.

[Mechanism checks and offline verification](docs/install-proof/README.md)

</details>

## 🥋 Why it is different

| 💬 With one chat | 🥊 With Squad |
|:--|:--|
| You ask for another opinion yourself | Members draft independent tournament entries before seeing each other's work |
| You reconcile competing answers | Blind rankings and elimination produce a champion; critiques drive revisions |
| You ask whether the plan is safe | Blow it up and Negative Nancy attack it on purpose |
| You copy the answer into the next prompt | Guided follow-ups carry saved material into the next step |
| You assemble the document yourself | Write the PRD works backward from the result and saves a file |
| You track each call's cost elsewhere | A price shows before paid work, with a daily ledger scoped to each session |
| One model fails and the chat is over | An eligible replacement can take over; the room explains when recovery is unavailable |
| Provider account requirements | A key is required; OpenRouter determines free-model eligibility and quotas |

> ⚠️ Agreement does not establish truth. Peer judging and a separate judge can both miss mistakes. Trace checks the sources you supply; it does not research the web.

## 🥊 Modes

19 ways to put models in a room. Run `squad modes` for the offline inventory.

**Which mode do I pick?**

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 8, "rankSpacing": 22, "padding": 3}}}%%
flowchart TD
    A{Plan?} -->|no| B[Build]
    A -->|yes| C{Attack?}
    C -->|yes| D[Challenge]
    C -->|no| E[Next chart]
```

If you reached **Next chart**:

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 8, "rankSpacing": 22, "padding": 3}}}%%
flowchart TD
    A{Compare?} -->|yes| B[Compete]
    A -->|no| C[Check]
```

<sub>In words: no plan yet, go to Build; a plan to attack, Challenge; several answers to compare, Compete; otherwise Check evidence and specs. Jump to [Build](#-build-and-explore) · [Challenge](#-challenge-a-plan) · [Compete](#-compete) · [Check](#-check-evidence-and-specs).</sub>

| 📊 Modes by group | Count | |
|:--|--:|:--|
| 🏆 Compete | 4 | `████████` |
| 💣 Challenge a plan | 5 | `██████████` |
| 🔨 Build and explore | 6 | `████████████` |
| 🔍 Check evidence and specs | 4 | `████████` |
| **All groups** | **19** | |

<details open>
<summary>🥊 All 19 modes, grouped</summary>

#### 🏆 Compete

| Mode | What you get |
|:--|:--|
| 🥊 Debate · `$debate` | Two members argue; an optional judge scores and rules. |
| 🏆 Tournament · `$tournament` | The 1.0 candidate defaults to participants judging each other’s entries blind. An honorary judge is called only if needed. |
| 📊 Survey · `$survey` | Collect independent perspectives and group the answers. |
| 🏅 Rank · `$rank` | Order supplied items through pair comparisons and audit cycles. |

#### 💣 Challenge a plan

| Mode | What you get |
|:--|:--|
| 🧊 Grill · `$grill` | Cross-examine a lead plan, then rebuild it. |
| 📋 Census · `$census` | Find omissions in a plan, with a pause for your revision. |
| ✅ Crosscheck · `$crosscheck` | Check a plan against a goal and challenge the findings. |
| 💣 Blow it up · `$blow_it_up` | Attack a plan, challenge the attacks and rank surviving findings. |
| 💁 Negative Nancy · `$negative_nancy` | List reasons a plan fails, revise it, then attack again. Also accepts `$why_it_fails`. |

#### 🔨 Build and explore

| Mode | What you get |
|:--|:--|
| 🔨 Forge · `$forge` | Draft alternatives, critique them and test a fusion. |
| 🔬 Probe · `$probe` | Compare explanations and propose checks that distinguish them. |
| ⚖️ Decide · `$decide` | Score options against a rubric and inspect sensitivity. |
| 🔮 Forecast · `$forecast` | Pool forecasts for a dated yes/no question and expose cruxes. |
| 🤝 Negotiate · `$negotiate` | Rehearse hypothetical negotiations and save a playbook. |
| 🍑 Bass Ackwards PRD · `$bass_ackwards_prd` | Work backward from the finished result to a saved PRD. |

#### 🔍 Check evidence and specs

| Mode | What you get |
|:--|:--|
| 📖 Readback · `$readback` | Surface conflicting readings of a spec and ask you to resolve them. |
| 🐛 Debug · `$debug` | Narrow a failure using tests you run and results you supply. |
| 🔍 Trace · `$trace` | Audit claims against a source packet you supply. |
| 🎛️ Tune · `$tune` | Compare prompt revisions on a frozen suite with held-out cases. |

</details>

[Input formats and detailed mode pages](docs/modes/README.md)

<details>
<summary>🎞️ Earlier builds: beta recordings and older per-mode clips</summary>

Recorded on earlier builds, so screens differ from the 1.0 candidate. The beta clips are the synthetic offline fixture; the older per-mode clips include live runs where the [demo page](docs/demo.md) says so.

**0.9.0-beta.1 (tagged prerelease):** [hero](docs/media/v0.9.0/hero.gif) · [start menu](docs/media/v0.9.0/start-menu.gif) · [chain](docs/media/v0.9.0/chain.gif) · [result reader](docs/media/v0.9.0/result-reader.gif) · [fail-over](docs/media/v0.9.0/member-failover.gif) · [setup](docs/media/v0.9.0/setup.gif)

**v0.1.0 to v0.5.0:** [Tournament](docs/media/tournament.gif) · [Peer-voted tournament](docs/media/tournament-peers.gif) · [Debate](docs/media/debate.gif) · [Grill](docs/media/grill.gif) · [Census](docs/media/census.gif) · [Crosscheck](docs/media/crosscheck.gif) · [Survey](docs/media/survey.gif) · [Probe](docs/media/probe.gif) · [Forge](docs/media/forge.gif) · [Forecast](docs/media/forecast.gif) · [Decide](docs/media/decide.gif) · [Negotiate](docs/media/negotiate.gif) · [Blow it up](docs/media/blow_it_up.gif) · [Readback](docs/media/readback.gif) · [Debug](docs/media/debug.gif) · [Trace](docs/media/trace.gif) · [Rank](docs/media/rank.gif) · [Tune](docs/media/tune.gif) · [Bass Ackwards PRD](docs/media/bass_ackwards_prd.gif)

</details>

## 📖 Read the result

![Terminal recording of the saved-result reader showing a Readback result: sections, a convergence table and scrolling. Synthetic offline fixture.](docs/media/v1.0.0/result-reader.gif)

<sub>🎞️ 1.0 candidate on the synthetic offline fixture. [Open the GIF file](docs/media/v1.0.0/result-reader.gif)</sub>

The saved document leads with the answer. Supporting evidence and Run details stay one keypress away: press `d` for technical details. [Sessions and saved files](docs/getting-started.md#-sessions-and-saved-files)

## 🧰 Around the room

<details open>
<summary>🗂️ Sessions: reopen an earlier room</summary>

![Terminal recording of the session picker and reopening an earlier tournament room. Synthetic offline fixture.](docs/media/v1.0.0/sessions.gif)

<sub>🎞️ 1.0 candidate, synthetic offline fixture. `squad sessions` lists them; `squad -r` resumes the newest. [Open the GIF file](docs/media/v1.0.0/sessions.gif)</sub>

</details>

<details>
<summary>🆘 Help: F1 where context help is available</summary>

![Terminal recording of context help and the global key reference. Synthetic offline fixture.](docs/media/v1.0.0/help.gif)

<sub>🎞️ 1.0 candidate, synthetic offline fixture. [Open the GIF file](docs/media/v1.0.0/help.gif)</sub>

</details>

<details>
<summary>🎨 Themes: live previews</summary>

![Terminal recording of live theme previews in the same room. Synthetic offline fixture.](docs/media/v1.0.0/themes.gif)

<sub>🎞️ 1.0 candidate, synthetic offline fixture. `squad theme list` lists themes; `squad theme new NAME` creates one. [Open the GIF file](docs/media/v1.0.0/themes.gif)</sub>

**Controls:** open `/theme`, use Up and Down to preview, Enter to keep and save, Esc to restore your previous theme. [All themes, credits and custom themes](THEMES.md)

</details>

## 💸 Pricing and limits

### 🔒 The price rules


🆕 **1.0 candidate behavior, observed in the dated live acceptance runs on 2026-12-03.** The release is still in qualification (see [Coming in 1.0](#-coming-in-10)). Evidence: rounds five and five-b of the [live acceptance report](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md), where all five paid stages (Tournament, Blow it up, Patch, Negative Nancy, PRD) showed a numeric likely and maximum price and the chosen class held stage by stage.

```mermaid
flowchart TD
    A[Quote: likely, maximum] --> B{Maximum fits daily balance?}
    B -->|Yes| C[Follow printed approval key]
    B -->|No| D[Offered cap, repair or Back]
    C --> E[Admission checks the bound]
    D --> E
    E ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: when likely cost fits but the maximum does not, some stages offer a capped run that may stop with a partial result. If likely cost does not fit, choose an offered repair, explicitly change the limit, or go back. The confirmation threshold is separate from the daily cap.</sub>

| 🔒 Rule | What it means |
|:--|:--|
| 🏷️ **Quote first** | Every paid guided-chain stage shows a likely price and a maximum price before it runs |
| ⏎ **Follow the printed approval key** | Above the confirmation threshold, the first guided Tournament uses `3` or `T` to keep the roster and approve. Enter backs out when Enter approval is unavailable. Ordinary expert confirmation uses `y` to approve |
| 🎚️ **Enter never changes your class** | The price class you picked stays until you change it |
| 🆓 **Catalog-priced free** | OpenRouter determines free-model account eligibility, subject to provider rate limits |

| 🎚️ Paid preset | Idea |
|:--|:--|
| 🪙 **Cheap** | Three eligible models at the lower end of the price range |
| 💰 **Mid-price** (default) | Three eligible models around the middle of the price range |
| 💎 **Premium** | Three eligible models at the upper end of the price range |

Each preset selects three eligible models when enough qualify. The sets can overlap, and prices are shown before you pick.

<picture>
  <source media="(max-width: 700px)" srcset="docs/media/v1.0.0/price-prompt-close.gif">
  <img src="docs/media/v1.0.0/price-prompt.gif" alt="Terminal recording of the price prompts: a whole-path review before paid work, an affordable run, and a follow-up quote offered as a capped run with Run this step selected. Synthetic offline fixture.">
</picture>

<sub>🎞️ 1.0 candidate, synthetic offline fixture, synthetic prices. The first prompt shows a whole-chain worst case above the $0.50 limit and offers to run one stage at a time. The last shows a follow-up with likely $0.07 and uncapped maximum $0.89 offered with a $0.50 hard remaining-budget cap, so admission estimates are bounded and the result may be partial; **Run this step** is the selected line and **Back to my result** is free. Narrow screens get a close-up crop. [Open the full recording](docs/media/v1.0.0/price-prompt.gif)</sub>

### 📏 Measured on real models, 2026-12-03

Bars share one scale, so Cheap and Mid compare directly; the exact dollars are beside each.

**🪙 Cheap, full chain: $0.293141** ([historical live receipt, round three, source `225c05835`](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md), Enter only). Includes $0.064445 of paid setup.

| Step | Cost, one shared scale | Dollars |
|:--|:--|--:|
| Setup (paid scan) | `████` | $0.064445 |
| Tournament | `██` | $0.022682 |
| Blow it up | `█` | $0.018665 |
| Patch | `█` | $0.003427 |
| Negative Nancy | `██████` | $0.085815 |
| PRD | `███████` | $0.098107 |

**💰 Mid, full chain: $0.859450** ([historical live receipt, round five-b, source `225c05835`](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md)). Includes $0.064547 of paid setup.

| Step | Cost, one shared scale | Dollars |
|:--|:--|--:|
| Setup (paid scan) | `████` | $0.064547 |
| Tournament | `██████` | $0.087156 |
| Blow it up | `████` | $0.061356 |
| Patch | `█` | $0.009166 |
| Negative Nancy | `████████████████████` | $0.292955 |
| PRD | `████████████████████████` | $0.344270 |

> 🧐 **What these runs prove:** the workflow completes to a saved PRD and what it costs. They do not prove the PRD is good: round three's quality check failed, and round five-b's PRD covered the whole build but its "risks addressed" contradicted its final tasks. Document quality is part of 1.0 qualification.

One run each; prices move, so the quote the app shows before each step is the number to trust. [Receipts, pinned to a commit](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md) · [Cost detail](docs/costs.md)

<details>
<summary>⚙️ Defaults and settings</summary>

| Setting | Default | Effect |
|:--|:--|:--|
| `SQUAD_CONFIRM_USD` | `2` | Billing RC: ordinary confirmation compares the worst-case cost to this threshold. Above it, review and explicitly approve the quote. |
| `SQUAD_DEBATE_CONFIRM_USD` | `2` | Legacy Tournament worst-case confirmation threshold |
| `SQUAD_DAILY_MAX_USD` | `150` | Per-session data-folder, local-calendar-day limit; each attempt must fit its reservation before dispatch |

The billing RC recognizes both settings. Common admission compares the upper bound with `SQUAD_CONFIRM_USD`. Legacy MCP ask compares expected cost with that same setting. Legacy Tournament uses `SQUAD_DEBATE_CONFIRM_USD` and compares the worst case.

🛟 **Result unknown:** if a request started but no local result was saved, Squad keeps saved answers and the possible charge. The recommended **Enter** action returns without sending another request. **s** stops the saved run and keeps its answers and charges. After stopping, choose models and submit a fresh request for a new price review. Waiting may settle the bill but cannot retrieve an unsaved answer.

The daily limit applies to one saved session and resets each local calendar day; a new session has its own ledger. It is not an account-wide or machine-wide cap. The printed approval key authorizes the displayed quote. Admission checks the daily balance independently. A final charge can exceed its estimate; further paid attempts are refused when the session’s remaining daily balance cannot fund them.

Direct MCP review tools accept `max_usd` for a per-call limit. `squad send` and `squad run plan` have no `--max-usd` flag.

Only five modes have their own MCP tool: Negative Nancy, Blow it up, Tournament, Grill and Forge. All 19 modes are reachable through `squad send`.

A reservation is headroom, not a charge. A run can start and later stop at the daily limit, and unknown receipts can hold reserved funds until reconciled. When the likely cost fits but the full reservation does not, a stage can offer a hard remaining-budget ceiling; its warning explains that work may stop and the result may be partial. [Pricing, free setup and limits](docs/pricing-and-limits.md)

</details>

## 🛟 Member fail-over

For supported failures, an eligible member can take over the role automatically, and the room shows the take-over as it happens. Some roles and quota failures cannot use ordinary substitution. The recorded saved result does not name the replacement member.

```mermaid
flowchart TD
    F[Role fails] --> T[Another member<br/>takes over]
    T --> D[Done:<br/>shown in room]
    T -.-> P[None left:<br/>partial result]
    D ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: a failed role passes to another member with the same role and input; if that gives a usable answer the work finishes, with the take-over shown in the room, and if no eligible member is left the result can be partial.</sub>

<picture>
  <source media="(max-width: 700px)" srcset="docs/media/v1.0.0/member-failover-close.gif">
  <img src="docs/media/v1.0.0/member-failover.gif" alt="Terminal recording of member fail-over: a free patch step, Gemini failing, Claude taking over, completion and the saved patch reader. Synthetic offline fixture.">
</picture>

<sub>🎞️ 1.0 candidate, synthetic offline fixture. Gemini fails, Claude takes over and finishes the patch; the room shows it, while the saved patch reader does not yet name who took over (the room is the evidence for who took over). Narrow screens get a close-up crop. [Open the full recording](docs/media/v1.0.0/member-failover.gif)</sub>

Paid replacements must fit the original call bound; free replacements stay free. Completed work is kept. A peer ballot stays with its assigned voter, and Tune keeps its frozen executor; an exhausted roster can still leave a failed or partial result. [Recovery details](docs/troubleshooting.md)

## 🔌 Tool server for coding agents

```bash
squad mcp
```

```mermaid
flowchart TD
    A[Coding agent] --> B[Squad server]
    B --> C[The room]
    C --> D[Models]
    D --> E[Result to agent]
    E ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

<sub>In words: your coding agent calls Squad's server, the server runs the room, the room asks the models, and the result goes back to the agent.</sub>

Your coding client connects over stdio or authenticated Streamable HTTP and uses the same roster and daily budget. Direct review tools cover tournament, Grill, Forge, Blow it up and Negative Nancy. Paid direct reviews require an explicit `max_usd`; legacy self-confirmation is a separate opt-in. HTTP generates a private token file by default when valid room configuration is available. Otherwise supply a token file or configure OAuth.

![Terminal recording of a scripted client starting the tool server, listing 13 tools and reading the roster. Synthetic offline fixture.](docs/media/v1.0.0/tool-server.gif)

<sub>🎞️ 1.0 candidate, synthetic offline fixture: a small script initializes the server, lists 13 tools and calls the roster tool. For authenticated captures, use masked fixture values and keep the bearer token and client configuration off screen. [Open the GIF file](docs/media/v1.0.0/tool-server.gif)</sub>

[Server, cost authorization and limits](docs/mcp.md) · [Client configurations](docs/mcp-clients.md) · [Offline examples](docs/mcp-fixture-examples.md)

## 🎹 Command reference

![Terminal recording of the command line: version, doctor diagnostics and the available modes. Synthetic offline fixture.](docs/media/v1.0.0/command-line.gif)

<sub>🎞️ 1.0 candidate, synthetic offline fixture: `squad --version`, `squad doctor` and `squad modes`. [Open the GIF file](docs/media/v1.0.0/command-line.gif)</sub>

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
| `squad sessions` | List, rename or delete saved sessions; [controls and safety](docs/session-management.md) |
| `squad completions bash` | Generate shell completions (also zsh and fish) |
| `squad man` | Print the manual page in roff format |
| `squad doctor` | Check setup |
| `squad theme list` / `squad theme new NAME` | List or create themes |
| `squad help` | Show command help |

<details>
<summary>⌨ Keys in the room</summary>

| Key | Effect |
|:--|:--|
| F1 | Open context help where available |
| Ctrl+P | Command palette |
| Ctrl+G | Toggle expert and guided presentation |
| Ctrl+C while working | Cancel current work, then follow the recovery choices |
| Ctrl+C while idle | Exit |
| Esc | Follow the current screen’s Back, Close or Stay action |

Headless: `squad send '@all What should this release include?' --yes --json`. `--yes` approves the cost confirmation, not unlimited spending; the daily cap still applies.

</details>

Command inventory checked against `crates/squad-cli/src/args.rs` at `c1d41a628`; earlier binary [captured output](docs/install-proof/refresh-branch-offline.txt). Use `squad <command> --help` for flags.

## 📦 Platform grid

| 🍎 macOS arm64 | 🐧 Linux x64 | 🦀 Source | ⏳ Not shipped |
|:--|:--|:--|:--|
| [Installer or archive](docs/install.md) | [Installer or archive](docs/install.md), glibc 2.35+ | [Locked build](docs/install.md#from-source), Rust 1.99.1 | Intel Mac and Windows; Linux ARM64 and musl/Alpine are planned for 2.0, not promised. See the [roadmap](ROADMAP.md) |

The repository contains a Homebrew formula template; check the tap’s current formula and `squad --version` for the version actually installed. No awk is required, and missing commands are diagnosed before anything downloads. Source needs Git, Rust 1.99.1 and a C compiler and linker (Xcode Command Line Tools on macOS). [Copy-paste instructions and install transcripts](docs/install.md)

## 🔧 Troubleshooting

| 🚨 You see | ✅ Next step |
|:--|:--|
| Key required or rejected | Run `squad setup` to add or replace your OpenRouter key |
| `DAILY_MAX_REACHED` | Reduce the work or use cheaper models; inspect spend and reservations before raising the daily cap |
| `COST_UNKNOWN` | Refresh and check catalog pricing; Squad refuses an unpriceable attempt |
| Room already open | Close the process using that session, or start a separate session |
| Context too large | Choose an offered summary or staged recovery, or reduce the supplied material |
| `Terminal too small` | Resize to at least **80×24** |
| Plain mode explains headless alternatives | Use `squad modes`, `squad send` or MCP; bare `TERM=dumb` prints alternatives and exits 0. An unsupported fullscreen request without plain mode exits 2 |

Headless exit **7** reports the account’s daily free-model quota refusal.

[Real error messages and recovery commands](docs/troubleshooting.md) · [Terminal support](docs/terminal-support.md) · [Accessibility and scripting](docs/accessibility-and-scripting.md)

## 🚦 What's new

| | 📦 Published now: `v0.9.0-beta.1` (prerelease) | 🆕 Coming in 1.0 (candidate, not released) |
|:--|:--|:--|
| 🧭 **Journey** | Start menu, guided chain from Tournament to a saved PRD, checked recovery | Same chain, with a price quote at every paid step |
| 🛟 **Recovery** | Member fail-over, state-preserving help, clearer saved results | Setup keeps your key out of the file unless you choose to save it |
| 💸 **Money** | Cost preview, daily limit, free roster | Cheap, Mid-price and Premium presets; likely and maximum price before paid guided-chain stages |
| 🚪 **First run** | Interactive `squad` opens setup for a missing or invalid key; `squad setup` also works | Same key-triggered setup, plus roster selection when a new session has a valid key but only implicit default member models |
| 🛠️ **Installer** | macOS arm64 and Linux x64 | Hardened for a stock machine, checked in CI |

[Changelog](CHANGELOG.md) · [Beta notes](docs/release/notes-v0.9.0-beta.1.md) · [1.0 notes (draft)](docs/release/notes-v1.0.0.md)

## 📍 Roadmap

```mermaid
flowchart TD
    A[✅ Shipped<br/>chain, fail-over] --> B[🔨 Now<br/>1.0.0 qualification]
    B --> C[⬜ Next<br/>plain mode]
    C --> V[⬜ 2.0 planned<br/>Linux ARM64, musl]
    V --> D[⬜ Later<br/>seats, media, web]
    D ~~~ Z1[" "] ~~~ Z2[" "]
    style Z1 fill:none,stroke:none
    style Z2 fill:none,stroke:none
```

| When | What | Certainty |
|:--|:--|:--|
| ✅ **Shipped** | Guided chain, 19 modes, fail-over, tool server | Published as `v0.9.0-beta.1` |
| 🔨 **Now** | 1.0.0: every mode completes on real free models, a stranger gets from install to a saved result, installers verified on clean machines | Qualification target; completion is not established by this page |
| ⬜ **Next** | Plain numbered interactive mode | Planned for the first release after 1.0; no date promised |
| ⬜ **2.0** | Linux ARM64 and static (musl) builds | Planned, not promised; no date |
| ⬜ **Later** | Local models, coding-plan clients and mixed rooms; media tournaments; a web front end | Planned, no commitment |
| 💭 **Exploring** | Sign in with OpenRouter instead of pasting a key | Not committed |

➡️ **[The full roadmap](ROADMAP.md)**

## 🧪 Evidence and limits

🎬 The clips on this page show the synthetic candidate fixture. The final-binary takes and screenshot marks are listed in the [release capture queue](docs/demo/v1.0.0-final/README.md).

🚧 [Release documentation drift checklist](docs/reports/v1.0.0-docs-drift.md): recording refreshes, pending product changes and verification gaps. Existing recordings predate the release trunk.

| 🔎 Evidence | Scope |
|:--|:--|
| [Live acceptance receipts](https://github.com/shoemoney/squad/blob/225c05835/docs/reports/v1.0.0-first-run-live.md) | Real-model chains behind the cost figures, pinned to a commit |
| [Offline review kit](docs/review-kit/v2/README.md) | Executable recovery, setup and lifecycle journeys; synthetic providers |
| [Integration and end-to-end journeys](docs/reports/v0.9.0-beta.1/report.md) | Revision-specific passes, recovery journeys and unresolved review findings |
| [Security review](docs/reports/m6-ops-security.md) | Operations and security checks at their stated revision |
| [Branch verification](docs/install-proof/README.md) | Install attempts, offline checks and remaining gaps |
| [1.0 recording provenance](docs/media/v1.0.0/index.md) | Build, hashes and review of the recordings above |

<details>
<summary>🚧 Known limits</summary>

- The inline recordings of the 1.0 candidate are the synthetic offline fixture: they show behavior, not model quality or price, and were made with a build that still reports version 0.9.0-beta.1. The collapsed archive of earlier builds includes live runs where `docs/demo.md` says so.
- A model can be wrong even when its peers agree. Review saved findings.
- Context limits, invalid responses, unavailable models and the daily cap can prevent completion; summaries reduce coverage on purpose.
- Free models need an OpenRouter key and can be rate limited or unavailable.
- The retained reports do not establish completed human screen-reader or broader native-terminal verification.
- The built-in snapshot has 20+ endpoint rows; live availability and hidden-model filtering change the selectable roster. See the count below.

</details>

<a id="model-count"></a>

### 🔢 Reproduce the model count

At release trunk `ac4aadc60`, the built-in snapshot has **20 endpoint rows: 9 zero-priced and 11 paid**. The separate hints file has **34 rows, 24 unhidden**; one built-in endpoint is hidden by those hints. These are source counts, not a promise of 20 selectable models. Runtime discovery merges provider data and filters unavailable or hidden models.

From a repository checkout, reproduce the built-in count without running the app:

```bash
git show ac4aadc60:crates/squad-agents/src/catalog/builtin-models.json | python3 -c 'import json,sys; from decimal import Decimal; rows=json.load(sys.stdin)["data"]; free=sum(all(Decimal(v)==0 for v in r["pricing"].values()) for r in rows); print(f"{len(rows)} rows: {free} free, {len(rows)-free} paid")'
```

## 📄 License

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE).

## 🤝 Contributing

🐛 [Report a bug](https://github.com/shoemoney/squad/issues) with your version, terminal and reproduction steps. Keep credentials and private prompts out of reports. 💡 Have a feature idea? Open an issue and read the [roadmap](ROADMAP.md) first. Build with the pinned toolchain and run the relevant checks before proposing a change.

---

<div align="center">

🥊 **Bring a question. Leave with fewer untested assumptions.** 🥊

[🐛 Report a bug](https://github.com/shoemoney/squad/issues) · [📦 Releases](https://github.com/shoemoney/squad/releases) · [📍 Roadmap](ROADMAP.md) · [⬆️ Back to top](#top)

</div>
