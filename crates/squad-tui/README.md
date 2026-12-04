# 🖥️ Squad terminal UI

The TUI uses Ratatui, Crossterm and TachyonFX, as declared in [`Cargo.toml`](Cargo.toml). [`src/lib.rs`](src/lib.rs) exports the UI modules and re-exports `room_adapter::run`.

## 🧱 Crate layering

```mermaid
flowchart TD
    CLI[squad-cli] --> TUI[squad-tui]
    TUI --> Core[squad-core]
    TUI --> Protocol[squad-protocol]
    Core --> Store[squad-store]
    Core --> Agents[squad-agents]
    Store --> Protocol
    Agents --> Protocol
```

The dependency manifests define the layering: [TUI](Cargo.toml), [core](../squad-core/Cargo.toml), [store](../squad-store/Cargo.toml) and [agents](../squad-agents/Cargo.toml).

## 🧭 Contributor map

| Source | Responsibility |
|---|---|
| [`src/room_adapter.rs`](src/room_adapter.rs) | Room integration and terminal entry point |
| [`src/app.rs`](src/app.rs), [`src/event_loop.rs`](src/event_loop.rs) | Application state and event handling |
| [`src/session.rs`](src/session.rs), [`src/transcript.rs`](src/transcript.rs) | Replayed session state and transcript |
| [`src/guided.rs`](src/guided.rs), [`src/now_what.rs`](src/now_what.rs) | Guided actions and saved-result follow-ups |
| [`src/plan_chain.rs`](src/plan_chain.rs) | Retained plan-chain state |
| [`src/widgets/preflight.rs`](src/widgets/preflight.rs) | Admission summaries and confirmation controls |
| [`src/theme.rs`](src/theme.rs), [`src/fx/`](src/fx/) | Theme and effects |
| [`src/plain.rs`](src/plain.rs), [`src/accessibility.rs`](src/accessibility.rs) | Plain output and accessibility support |
| [`tests/`](tests/), [`benches/`](benches/) | UI regressions and benchmark harnesses |

## 🎬 Running and inspecting

- 🚀 Launch the application through `squad`; see [getting started](../../docs/getting-started.md).
- 🧭 Follow the [demo walkthrough](../../docs/demo/walkthrough.md) for Tournament, Blow it up, Patch, Negative Nancy and Write the PRD.
- 💵 Read the selected price-panel default. Guided reviews can select Confirm; ordinary confirmation selects Cancel.
- 🧪 Use loopback fixtures for UI checks without real providers.
- 📊 Consult [performance](../../docs/performance.md) for measurement commands and [CI](../../docs/ci.md) for automated checks.

<details>
<summary>📚 Design history and future changes</summary>

The [original design review](docs/design-review-2026-11-25.md) and [later review](docs/design-review-r3-2026-11-25.md) describe their recorded snapshots. Benchmark observations from older revisions do not certify the current build. Planned work is tracked in [ROADMAP](../../ROADMAP.md).

</details>
