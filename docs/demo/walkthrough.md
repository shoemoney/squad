# 🎬 Guided chain walkthrough

Show several independent plans, challenge the selected plan, then inspect the resulting build specification. Use a self-contained prompt such as `Design a public status page for a model-routing API` so the demo does not depend on current external facts.

## 🧭 Follow the saved results

```mermaid
flowchart LR
    Build[Build a plan] --> Tournament
    Tournament --> Blow[Blow it up]
    Blow --> Patch
    Patch --> Nancy[Negative Nancy]
    Nancy --> PRD[Write the PRD]
    PRD --> Read
```

| Step | What to show | Before advancing |
|---|---|---|
| Tournament | Independent entries and the selected plan | Inspect the saved result |
| Blow it up | Attacks on that plan | Keep unresolved findings visible |
| Patch | A revision of the saved plan | Wait for its saved path |
| Negative Nancy | Further challenges and revisions | Inspect remaining risks |
| Write the PRD | Build specification derived from the chain | Keep coverage and failed-check warnings visible |
| Read | Saved artifact and Run details | Check the result rather than equating completion with correctness |

[`guided.rs`](../../crates/squad-tui/src/guided.rs), [`now_what.rs`](../../crates/squad-tui/src/now_what.rs) and [`plan_chain.rs`](../../crates/squad-tui/src/plan_chain.rs) define the path and retained chain state.

## 💵 Read the price panel at each admission

The controls depend on the panel and its selected default. These distinctions are implemented in [`app.rs`](../../crates/squad-tui/src/app.rs) and [`preflight.rs`](../../crates/squad-tui/src/widgets/preflight.rs).

| Panel | Enter | Explicit approval / cancellation |
|---|---|---|
| Guided choice menu | Chooses the highlighted action | Read the selected action first |
| Ordinary confirmation with `N Cancel` selected | Cancels | `y` approves; Esc cancels |
| Guided frozen-plan review with `Enter/Y Confirm` selected | Approves the displayed plan | `y` approves; Esc or `n` cancels |
| Core auto-confirmed plan | No separate approval required | Follow the displayed state |

- 💵 Paid panels show estimate, reserve and remaining budget. Free panels still warn about provider request limits.
- 🔄 Context recovery or a changed roster can produce another review. Re-read its frozen limits and participants.
- 📊 Follow-up price ceilings use engine step plans and retry policy in [`followup_prices.rs`](../../crates/squad-tui/src/followup_prices.rs).
- ⚠️ The daily admission limit is not a provider hard-spend guarantee. See [costs](../costs.md).

## 🎥 Prepare with real models

Start with your installed binary and configured key. This path makes real provider calls.

```bash
squad --version
SQUAD_DAILY_MAX_USD=0.05 squad --data-dir "$HOME/squad-demo/real-take-01" --theme dark
```

Choose the free roster if setup opens. At the guided root select Build a plan, Tournament, enter the prompt, and review participants and price. After each save follow the chain above. Do not raise a cap simply to finish a take.

Resume the prepared room with the same data directory and limit:

```bash
SQUAD_DAILY_MAX_USD=0.05 squad --data-dir "$HOME/squad-demo/real-take-01" --theme dark -r
```

Use `-r SESSION-ID` when selecting a particular room. Label prepared real-model material `REAL MODELS: prepared earlier`, and label checkpoint cuts `TIME SKIP`. Provider availability, quality and latency vary.

## 🧪 Prepare deterministic offline checkpoints

From this checkout, with Python 3.9 or newer, tmux and an installed Squad binary:

```bash
scripts/demo/prepare-session.sh --binary "$(command -v squad)" --capture --output "$HOME/squad-demo/take-01"
DEMO="$HOME/squad-demo/take-01/chain-120x36"
scripts/demo/preflight.sh --prepared "$DEMO"
```

[`prepare.py`](../../scripts/demo/prepare.py) prepares 120×36 and 100×30 with `--capture`. On macOS it also requests native Terminal captures; elsewhere it retains text evidence. The output directory must be new. Without `--capture`, preparation uses one 120×36 room.

| Launcher inside the prepared room | Saved checkpoint |
|---|---|
| `resume-BlowUp.sh` | Tournament finished |
| `resume-Patch.sh` | Attack finished |
| `resume-Nancy.sh` | Patch finished |
| `resume-Prd.sh` | Nancy finished |
| `resume.sh` | PRD finished |

The launchers start an owned loopback fixture and stop it on exit. Preserve the checkout, installed binary, Python interpreter and prepared directory. The offline path uses synthetic credentials, replies and prices. It requires no real provider key. [`preflight.py`](../../scripts/demo/preflight.py) checks prepared evidence and binary identity.

<details>
<summary>🎞️ Editing and rehearsal checklist</summary>

- 🏷️ Keep `OFFLINE FIXTURE: synthetic replies and prices` visible throughout fixture material.
- ⏩ Label jumps `TIME SKIP: resumed completed run`.
- 🧾 Identify cuts between a free setup clip and a separate paid-class fixture room.
- 💾 Wait for `Saved to` or `PRD saved` before choosing a follow-up.
- 📖 In the saved reader, `d` toggles Run details. Use the current screen's navigation hints.
- ⚠️ Keep PRD partial coverage, remaining risks and uncovered completion criteria visible.
- 📷 The [capture index](captures/README.md) is historical evidence. Rehearse current controls before filming.

</details>

See [readiness](report.md) for current limitations and [ROADMAP](../../ROADMAP.md) for future work.
