# 📜 Protocol contract

[`src/lib.rs`](src/lib.rs) exposes the shared wire types and parser. The implementation and its boundary validators define the current contract; historical milestone descriptions are in the [specification](../../docs/prd/02-message-protocol-store-and-bus.md).

## 🧱 Boundaries and ownership

```mermaid
flowchart LR
    Frontend[CLI or TUI input] --> Parser[Protocol parser]
    Parser --> Request[Typed request]
    Request --> Core[Core admission and router]
    Core --> Store[Store transaction]
    Core --> Grant[Executor grant]
    Grant --> Agent[Agents and provider]
    Agent --> Validate[Protocol output validation]
    Validate --> Core
```

| Module | Responsibility |
|---|---|
| [`identities`](src/identities.rs), [`cursor`](src/cursor.rs) | Typed identities and ordered history positions |
| [`envelopes`](src/envelopes.rs), [`validation`](src/validation.rs) | Producer/committed carriers and schema boundary checks |
| [`requests`](src/requests.rs), [`parser`](src/parser/) | Human input, supplied context and typed request conversion |
| [`capabilities`](src/capabilities.rs), [`work`](src/work.rs) | Executor capabilities, assignments and work records |
| [`contest`](src/contest.rs) and mode modules | Typed mode state, transitions, artifacts and built-mode admission flags |
| [`constants`](src/constants.rs), [`config`](src/config.rs) | Shared limits and configuration types |
| [`followup`](src/followup.rs), [`evidence`](src/evidence.rs) | Follow-up provenance and retained evidence |

## ✅ Validation and authority

- 🔎 Use `ProducerEnvelope::from_value` and `CommittedEnvelope::from_value` at envelope boundaries. Their schema and semantic checks are in [`envelopes.rs`](src/envelopes.rs).
- 🧾 Direct serde round trips do not replace boundary validation or authorization against stored state.
- 🔐 Executor ownership and assignment checks are defined in [`capabilities.rs`](src/capabilities.rs) and [`work.rs`](src/work.rs). Store readers and the router enforce the current execution boundary.
- 🎛️ `ContestKind::is_built()` in [`contest.rs`](src/contest.rs) determines available modes. Grill is built; survey remains feature gated. Foundation-era claims that only debate is implemented are obsolete.
- 🗄️ Migrations belong to [`squad-store`](../squad-store/migrations/), not this crate. Consult [data compatibility](../../docs/data-compatibility.md) for supported upgrades.

## 🧪 Contributor checks

[Protocol tests](tests/) cover the parser, schemas and mode validators. [Parser notes](src/parser/PARSER.md) describe the pure input boundary. Run focused checks on an available development machine; release gates are described in [CI](../../docs/ci.md). Future work belongs in [ROADMAP](../../ROADMAP.md).
