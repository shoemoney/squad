# 🎬 Demos and recordings

Use the [walkthrough](demo/walkthrough.md) for the current guided path and [readiness notes](demo/report.md) for its limits. Check the exact binary with `squad --version` before recording. A recording's version and date describe its source snapshot.

## 🧭 Demo path

```mermaid
flowchart LR
    Start[Build a plan] --> Tournament
    Tournament --> Attack[Blow it up]
    Attack --> Patch
    Patch --> Nancy[Negative Nancy]
    Nancy --> PRD[Write the PRD]
    PRD --> Read[Read and inspect remaining risks]
```

The guided menu and saved-result actions are implemented in [`guided.rs`](../crates/squad-tui/src/guided.rs) and [`now_what.rs`](../crates/squad-tui/src/now_what.rs). The price review uses the frozen plan and current roster, so follow its displayed controls instead of replaying a fixed sequence of Enter presses.

## 🎞️ Choose a source

| Source | Preparation | Required visible label |
|---|---|---|
| Real models | Run and inspect the chain with your configured OpenRouter account | `REAL MODELS`; add `prepared earlier` on resumed material |
| Offline fixture | Use [`prepare-session.sh`](../scripts/demo/prepare-session.sh) with an installed binary | `OFFLINE FIXTURE: synthetic replies and prices` |
| Completed checkpoint | Use the generated resume launcher | `TIME SKIP: resumed completed run` |

- 🎥 Rehearse in the terminal, font and viewport used for the final recording.
- 💾 Wait for the saved path before moving to the next action.
- 💵 Read participants, estimate, reservation and remaining daily budget before approving.
- ⚠️ Keep partial coverage, open findings and failed checks visible. Workflow completion does not certify the plan.
- 🔒 Keep credentials off camera.

## 🗂️ Historical media

| Evidence | Meaning |
|---|---|
| [Demo captures](demo/captures/README.md) | Recorded setup and chain frames at their original source revision |
| [v0.8 media pipeline](media/v0.8.0/recording-pipeline.md) | Historical recording procedure |
| [v0.9 media index](media/v0.9.0/index.md) | Historical clips and their captions |

These assets were not re-recorded for this documentation update. Older setup prompts and price-card controls can differ from the current branch. Use [the walkthrough](demo/walkthrough.md) as the filming script and [ROADMAP](../ROADMAP.md) for future work.
