# 🔌 CLI integration

The executable binds the terminal UI and headless commands to the core runtime. User-facing commands live in the [CLI guide](../../docs/cli.md); this page maps contributor entry points.

## 🧭 Runtime path

```mermaid
flowchart LR
    Main[main.rs] --> Lifecycle[lifecycle.rs]
    Lifecycle --> Runtime[adapter.rs Runtime]
    Runtime --> Room[Core RoomHandle]
    Lifecycle --> Send[send.rs]
    Lifecycle --> TUI[Terminal UI]
    Main --> Offline[Offline inspection and export]
```

| Source | Integration responsibility |
|---|---|
| [`src/main.rs`](src/main.rs) | Executable command dispatch |
| [`src/lifecycle.rs`](src/lifecycle.rs) | Runtime lifecycle and send/interactive coordination |
| [`src/adapter.rs`](src/adapter.rs) | Concrete runtime and core room binding |
| [`src/room_api.rs`](src/room_api.rs) | Frontend room abstraction |
| [`src/send.rs`](src/send.rs) | Submission, confirmation, progress and output |
| [`tests/real_room.rs`](tests/real_room.rs) | Bound-runtime regression coverage |
| [`tests/save_artifacts.rs`](tests/save_artifacts.rs) | Saved-artifact fixture generation |

## ✅ Contributor expectations

- 🔐 Keep loopback fixtures isolated from real provider credentials.
- 🧾 Preserve request-scoped progress and durable history recovery when changing send behavior.
- 💾 Preserve the offline export path and saved-artifact projections when changing room integration.
- 🧪 Use focused tests on an available development machine and [CI](../../docs/ci.md) for release checks.

The old stub-binding instructions and milestone completion counts no longer describe this runtime. For planned changes see [ROADMAP](../../ROADMAP.md).
