# Durable retired-model decisions

The coordinator's explicit billed-proof contract supersedes the inventory-only Keep contract recorded in [the previous adapter report](../saved-roster-adapter/report.md). No live model calls were made while implementing or testing this change; proof requests in tests go to loopback fixtures.

## Public contracts

The requested signatures are unchanged:

```rust
// squad_agents::catalog::retirement
pub fn replacement(id: &str) -> Option<&'static str>;
// squad_core
pub async fn prove_retired(config: &SquadConfig, model: &str, max_usd: f64) -> Result<String, RoomError>;
```

The production host is `squad_cli::retirement_backend::Backend`; construct it with `pub async fn prepare(config: &SquadConfig) -> Result<Self, String>`. It implements the chooser owner's existing `RetirementBackend` trait without changing its signatures or rebuilding the widget. The component from b23b5dcdb is merged. Startup calls `StartupSession::review_retired` immediately before each room-open future; saved-room navigation implements `retirement_review` and `open_reviewed` and opens the exact reviewed configuration.

The sole catalog suggestion is the already qualified free preset entrant `nvidia/nemotron-3.5-super-vl:free` for the retired `openrouter/free` router. Its four existing strict proof flags are checked by a test. Other retired IDs return None. In particular, [Flint v1.1 remains the first proposed candidate](../followup/decisions.md): zero prompt/completion prices, 262144 context, 235929 maximum output, tools/response_format/reasoning, no advertised structured_outputs; no new qualification evidence was invented, no candidate was added and no catalog promotion flags changed.

## Proof and authorization

Keep is a separate explicit action displaying its total maximum. The host displays the existing confirmation threshold capped by the person's daily limit. Core rejects non-finite or negative maxima, unpriced models, unenforceable price ceilings, inadequate proof maxima and inadequate remaining daily funds before sending a proof. Four existing strict contracts (ballot, attack, ruling, revision) run once, without repair/retry. Each request carries the live catalog price ceiling, bounded output tokens and ordinary durable reservation/accounting. Before another request, remaining proof allowance is checked again. Provider/model identity, strict content and billing receipts must pass; failures never authorize Keep.

A UUID receipt is created only after all four proofs succeed. It starts pending. Committing the chosen roster and activating its exact model/account/session receipt happen in one SQLite transaction. Esc during proof drains accounting without activating a pending receipt. Receipt strings in `session-roster.json` grant no authority. The SQLite roster is authoritative after a committed decision; the JSON file is a projection. Later ordinary roster persistence updates that projection without activating any proof.

Both configured-roster and post-alias gates discard caller-supplied transport-only permissions and validate ledger receipts against the exact model, provider/account scope, current prices/limits/parameters, proof-contract version, retirement reason and seven-day proof lifetime. Cached/offline metadata cannot authorize Keep. Valid receipts avoid repeat proof requests for a shared member/judge model and subsequent opens of that same session. Committed receipts also record the exact saved alias bindings. Runtime pins Keep to the approved concrete model even when the alias cache moves; an expired or drifted proof refuses the open before probing the new target. A different concrete alias target does not inherit the old model's receipt. Frozen old work remains subject to the concrete-model runtime guard.

Inspection and commit never call a model. Preflight database reads are read-only and cannot seed default variables before configured startup; the unchanged canonical rounds acknowledgement, startup progress and signal tests cover this initialization boundary. Startup reads saved/cached alias identities without probes and leaves new identity discovery inside the ordinary progress/cancellation loop. A newly discovered retired target returns to the chooser before any health check or execution. Navigation prepares uncached aliases through the existing accounted core boundary before inspection. Replacements cannot silently raise a free seat to paid: current proof pricing remains truthful, and when the original free/unknown seat is now paid the host restricts replacements to free choices. Known paid individual choices use a conservative Premium label; relative paid presets remain the model picker's responsibility. Unknown prices never imply cheapness.

Headless and MCP opens retain `MODEL_UNAVAILABLE`, the canonical `MODEL_RETIRED` reason and labelled replacement/Keep/cancel text with `squad setup` as the command to run. No input is read and no model or price class is chosen for them.

## Validation

The first request-level regression failed on the pre-fix configured-roster gate: metadata-only permission opened a retired roster. A second baseline regression against aa8813929 reproduced Keep silently following a moved alias to `fixture/new-paid`; the fixed test also checks that expiry refuses the alias before another request. The final suite also covers the cached alias gate, pending/forged/wrong-scope receipts, metadata drift, failed strict responses, missing billing receipts, remaining proof cost, zero-request refusals, durable restore, shared production backend/navigation and real-binary PTY startup choices for direct and alias saved rosters.

Focused validation passed: 13 core retirement tests, production backend and inventory checks, the plain adapter matrix, startup progress/signal/retirement PTY journeys and the unchanged canonical flow. Formatting and workspace Clippy with `-D warnings` passed. The complete four-crate test gate is still running; this integration handoff does not declare its result. The CI-first guard waits for `Runner.Worker`/runner nextest activity and permits at most one other build; every owned Cargo command uses nice 15, an isolated internal target and cleared colour/theme variables.

The earlier release verifier's two Keep rows assert zero retired proof requests. Those assertions belong to the superseded inventory-only contract and cannot validate the newly required explicit proof. They are not weakened or reported as passing this implementation. Replacement/cancel/pipe still require zero retired proof requests; the new PTY and backend tests explicitly require exactly four successful proof calls after Keep consent and no earlier calls.

## Changed source files

- `crates/squad-agents/src/catalog/retirement.rs`
- `crates/squad-agents/src/openrouter.rs`
- `crates/squad-cli/src/adapter.rs`
- `crates/squad-cli/src/lib.rs`
- `crates/squad-cli/src/retirement_backend.rs`
- `crates/squad-cli/src/saved_retirement.rs`
- `crates/squad-cli/src/sessions.rs`
- `crates/squad-cli/tests/pty.rs`
- `crates/squad-cli/tests/retirement_backend.rs`
- `crates/squad-core/src/lib.rs`
- `crates/squad-core/src/ping.rs`
- `crates/squad-core/src/resolution.rs`
- `crates/squad-core/src/retirement.rs`
- `crates/squad-core/src/room.rs`
- `crates/squad-core/tests/retired_catalog.rs`
- `crates/squad-core/tests/retirement_receipts.rs`
- `crates/squad-core/tests/room_support.rs`

SHA-256 values and the implementation head are in `sources.json`; the chooser widget itself is unchanged from its owner’s merged component.
