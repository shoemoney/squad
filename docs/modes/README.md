# 🧭 Mode reference

Choose the result you need. `squad modes` lists the available mode commands without a key or network. Each linked guide includes an offline example, flow, human defaults, saved content, failure behavior and limits.

| 🎭 Mode | ⌨️ Command | 🎁 What you get | 👥 Typical members | 🙋 Human pauses | 📚 Guide |
| --- | --- | --- | --- | --- | --- |
| 🥊 Debate | `$debate` | Argument, optional scores and verdict | Two debaters; broader collection for question-first | Pick two for question-first | [Open](debate.md) |
| 🏆 Tournament | `$tournament` | Champion answer and placements | Three or more entrants | No mode-specific answer | [Open](tournament.md) |
| 🧊 Grill | `$grill` | Rebuilt plan and Q&A | One leader and one or more grillers | Pick a leader for question-first | [Open](grill.md) |
| 📋 Census | `$census` | Gap ledger and discovery estimates | Three or more members | Keep or replace plan between passes | [Open](census.md) |
| ✅ Crosscheck | `$crosscheck` | Coverage grid, audit and residual risks | Three or more members | No mode-specific answer | [Open](crosscheck.md) |
| 📊 Survey | `$survey` | Claim agreement and dissent map | One or more members | No mode-specific answer | [Open](survey.md) |
| 🔬 Probe | `$probe` | Checks, predictions and decision tree | Four or more; odd member sits out | No mode-specific answer | [Open](probe.md) |
| 🔨 Forge | `$forge` | Best original or fusion | Three or more members | No mode-specific answer | [Open](forge.md) |
| 🔮 Forecast | `$forecast` | Pooled probability and cruxes | Three or more members | No mode-specific answer | [Open](forecast.md) |
| ⚖️ Decide | `$decide` | Weighted matrix and sensitivity | Three or more members | No mode-specific answer | [Open](decide.md) |
| 🤝 Negotiate | `$negotiate` | Hypothetical rehearsals and playbook | Four or more | No mode-specific answer | [Open](negotiate.md) |
| 💣 Blow it up | `$blow_it_up` | Ranked surviving attacks | Three or more members | No mode-specific answer | [Open](blow_it_up.md) |
| 💁 Negative Nancy | `$negative_nancy` | Failure reasons and revised plan | Three or more members | No mode-specific answer | [Open](negative_nancy.md) |
| 📖 Readback | `$readback` | Clarified spec and unresolved readings | Three or more members | Choose readings or leave open | [Open](readback.md) |
| 🐛 Debug | `$debug` | Differential and human-test evidence | Three or more members | Report a test outcome or unknown | [Open](debug.md) |
| 🔍 Trace | `$trace` | Supported brief and claim ledger | Three or more members | No mode-specific answer | [Open](trace.md) |
| 🏅 Rank | `$rank` | Fitted order, cycles and caveats | Three or more members | No mode-specific answer | [Open](rank.md) |
| 🎛️ Tune | `$tune` | Selected prompt and evaluation evidence | Three or more proposers; separate executor optional | No mode-specific answer | [Open](tune.md) |
| 🍑 Bass Ackwards PRD | `$bass_ackwards_prd` | Saved PRD and dependency checks | Three or more members | Optional final review | [Open](bass_ackwards_prd.md) |

## 🚦 Before a run

| 🎛️ Control | 🧭 Meaning |
| --- | --- |
| `@all` | Use the room roster; explicit `@members` select a subset. |
| `--` | Separates mode-specific input sections; consult the guide before pasting. |
| Cost confirmation | Ordinary expert review: Enter/Esc/`n` cancels and `y` approves. Guided checked review can preselect Run; Enter approves that displayed plan. Neither action raises the daily cap. Read the [price controls](../pricing-and-limits.md#price-controls). Estimated spend and reserved money are different. |
| `/stop` | End active work and keep accepted evidence. |
| `/save` | In the terminal UI, save a shareable result; an explicit path chooses the destination, otherwise a numbered filename is used. |
| `/export <mode>` | Export the fuller transcript and evidence. The TUI asks for a destination, initially `squad-export.md`; Enter writes, Esc cancels. An optional contest ID selects a retained run. |

Judging is automatic for most structured modes. Debate can be unjudged, Grill has no judge, and Tournament supports `@peers`. Adding `@judge` is not a general way to configure every mode. Failed stages have bounded retries and repairs; eligible replacements can be tried before exhaustion. Peer ballots stay bound to their voter, and Tune uses its frozen executor for the experiment.

## 🧪 Try it without a paid provider

From the repository root:

```bash
scripts/offline-room.sh --scenario happy
```

The [offline fixture](../offline-fixture.md) isolates HOME and data, clears inherited credentials, and supplies a loopback provider with synthetic answers and prices. Use each guide’s composer example, finish its human pauses, then start another mode. Arbitrary text can break quote-sensitive fixture contracts. The fixture demonstrates orchestration, not answer quality.

## ⏳ Quota and session controls

> ⏸️ **Quota pause in the checked trunk.** The runtime controls below are implemented in `crates/squad-tui/src/free_quota.rs`. Enter and `q` exit only when idle; while work is active they cancel it and keep the room open. Esc stays on the pause screen and keeps the quote.

An account-wide free-model daily quota is different from an ordinary temporary rate limit. It pauses affected free work instead of repeatedly trying other free seats against the same exhausted account quota. Accepted work remains saved.

| ⏸️ Quota choice | ⌨️ Control | 👉 Default |
| --- | --- | --- |
| Wait and resume the saved session later | Enter | When idle, exits while preserving the session; while work is active, cancels it and keeps the room open. |
| Review paid switching | `p` | Shows a quote; does not approve it. |
| Approve the displayed paid quote | `c`, after a quote exists | Requires an explicit choice. |
| Quit and keep the saved session | `q` or Ctrl+C | When idle, exits; while work is active, cancels it and keeps the room open. |
| Stay on the pause screen | Esc | Keeps the session and any displayed quote. |

A headless send reports the account-quota reset and exits with status 7. Reopen the saved session after the reset; accepted steps are retained. Paid switching is a separate explicit approval, not an automatic consequence of exhaustion. See [costs](../costs.md) for reservation and pricing details.

Renaming a session does not rewrite its saved documents. Deleting a session retires its database from the active session list and retains its ledger; exports saved outside the session stay at their chosen paths. File removal is a separate delete option. See [session management](../session-management.md).

## 🚧 Reading the result honestly

- 🧾 A retained artifact can be partial, failed or unruled. Read its state and participation gaps.
- 🗳️ Agreement, ranking and a judge’s verdict do not establish factual truth.
- 🔬 Probe and Debug propose inspections; you perform them. Trace checks the supplied packet rather than browsing for evidence.
- 💰 Request shape varies by mode, roster, rounds and input. Use the frozen preflight and [cost figures](../costs.md).
- 🛣️ Future work belongs in the root [roadmap](../../ROADMAP.md).
