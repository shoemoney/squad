# Plain saved-roster retirement choices

> Historical inventory-only Keep contract, superseded by the coordinator’s explicit proof requirement. See [durable retirement decisions](../durable-retirement/report.md) for the current API, persistence and validation.

Base: `912ae90da3a6ecd4e6cd779e5ae0638955e153a6`. Branch: `fix/v1.0.0-catalog-refresh`. Implementation: `bf09813` (core/agents) and `77da06c` (CLI adapter), with `fe562d0` restoring shared room-error diagnostics.

Plain `send` and plan execution now connect restored session rosters to the shared retirement chooser. This includes automatic session reuse and explicit resume, direct retired ids, normal `~` aliases and legacy unlisted `-latest` free aliases. The adapter retries room opening after the chosen decision. JSON, quiet and nonterminal callers never read a choice: they receive a nonzero MODEL_UNAVAILABLE / MODEL_RETIRED refusal naming `squad setup`.

- Replacement requires an explicit second answer naming a model. Listed FREE candidates sort before paid/unknown candidates; Enter chooses only the replacement action and never selects a model. The current retired model's provider pricing is disclosed. Successful reopen atomically persists the selected roles and resolved paid class. No built-in catalog row or qualification flag is added or promoted.
- Keep reconfirms exact membership through public metadata, then pins that concrete id for this run. The saved alias/roster remains unchanged; run permission is never stored. Startup health/readiness generations are skipped for kept ids and remain visibly unverified. Explicit later work passes the verified permission through room admission, budget/fence checks and transport. A new run must choose again. If the kept id disappears before retry, the same retirement choices are returned; an alias cannot silently swap its target during that retry.
- Cancel leaves the saved roster untouched and exits nonzero. Multiple decisions are staged until a successful open, so a kept alias remains saved as an alias when another role is replaced.

Legacy compatibility probes have a zero provider price cap and a zero admission hold, so they also work under a zero daily budget. Only an exact, currently listed FREE response target is accepted, including cache hits. The existing `~`-only cache schema is preserved through a distinct internal namespace; saved and wire selections retain their original text. These are identity checks, not model qualification. No real provider generations or personal credentials were used.

Budget estimation now uses a numeric output/reasoning reservation without constructing a wire body. Default retired bodies and requests still fail the transport gate. This lets verified Keep work through normal readers and executors without creating an unapproved wire body during estimation.

## Artifact evidence

The eight release-owned rows and driver were read at `ccea293e7629a9307ad9bc7640dc2fab0e6dbb0e`, copied unchanged outside the checkout and run against explicit private installed copies of the release executable. `verifier-source.json` records their hashes; no policy, harness or row assertion was edited. The baseline artifact had 1 PASS / 7 FAIL (the existing direct pipe refusal passed); see `raw/before.json` for raw terminal output, roster bytes and request bodies. Final candidate artifact `fe562d076e95c2928b3fc1adbee87e3915ad4ac1`: **8 PASS / 0 FAIL / 0 NOT_RUN**. SHA-256: `7778e1e99fc7ae425130b3465d04f18df93f1fb0a54a7c380e791a225669e2ec`. `raw/after.json` retains the exact binary path/hash, menus, exits, unchanged or replaced roster bytes and all requests for each row. All eight runs transported zero requests naming the retired model; alias identity requests used their separate legacy name and zero price cap. This is execution of an installed local release artifact, not a native-test substitute or publication of the final merged release.

Targeted core tests passed, including zero unsolicited retired requests after Keep, no permission leakage to a fresh client/run, and one completed explicit kept-model request against a loopback provider with a zero budget. Adapter tests cover direct/alias replace/Keep/cancel, zero-budget legacy resolution, a paid alias target refusal and a mixed Keep/replace preserving the kept alias. All use loopback fixtures only.

## Public signatures for the terminal-app owner

The fullscreen chooser is unchanged and remains owned by wick (`fix/v1.0.0-tui-retired-chooser`). It must own its input; the plain CLI function must not read from its raw terminal.

New public methods:

```rust
impl OpenRouterClient {
    pub fn retired_models_for_run(&self) -> &std::collections::BTreeSet<String>;
}
impl ChatRequest {
    pub fn output_reservation(&self) -> Result<u32, TransportError>;
}
impl RoomError {
    pub fn retired_model(&self) -> Option<&str>;
}
```

The existing verification/open signatures are unchanged and now honor Keep through startup and explicit execution:

```rust
impl OpenRouterClient {
    pub async fn with_retired_model_for_run(self, id: &str) -> Result<Self, TransportError>;
}
impl RoomHandle {
    pub async fn open_with_client(
        config: SquadConfig, room: &str, mode: OpenMode, client: OpenRouterClient,
    ) -> Result<Self, RoomError>;
}
```

After its own explicit Keep choice, the app can verify using `with_retired_model_for_run`, then pass the returned client to `open_with_client`. Pin any alias in the run config to the approved concrete id; retain the saved selection. `retired_model` identifies the canonical refusal id without treating arbitrary provider failures as retirement decisions. `output_reservation` validates allocation without authorizing or serializing an HTTP body.

The CLI-only module adds:

```rust
pub async fn open(
    config: SquadConfig, mode: OpenMode, interactive: bool,
) -> Result<RoomHandle, RoomError>;
```

It is `squad_cli::saved_retirement::open`; Send/plan use its Runtime adapter. It checks actual terminal availability even when `interactive` is true. Core never reads stdin.

## Files and checks

See `changed-files.txt` for every implementation/test file. Budget-reader edits only replace wire-body-based estimation with `output_reservation`. Additional documentation: CHANGELOG.md, docs/model-catalog.md, docs/reports/v1.0.0-catalog-check/report.md, regenerated docs/e2e/FEATURES.md and this report/evidence. No TUI source, catalog data, workflow, store schema, protected branch, tag or force push was changed.

The first full CLI pass caught stale generated inventory source locations after the source edits. `python3 scripts/e2e/inventory.py` refreshed only those locations in docs/e2e/FEATURES.md. All 834 feature IDs, ordering, descriptions, owners and coverage assignments are unchanged; no inventory/coverage/suite script was edited. The unmodified retirement driver/policy hashes are unchanged. A later onboarding test caught the new adapter bypassing the existing room-lock recovery formatter. The wrapper now reuses `adapter::error`, preserving all prior room-error guidance; all 12 onboarding tests passed afterward. The full CLI suite subsequently passed. The final optimized artifact was rebuilt at `fe562d0` and all eight unchanged retirement rows passed again; `raw/after-initial.json` retains the earlier 77da06c run.

Full verification passed: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets -- -D warnings`; full `cargo test -p squad-agents` (242 tests), `cargo test -p squad-core` (1120 tests) and `cargo test -p squad-cli` (791 tests). See `checks-final.txt`. Top-level Cargo commands used one owned internal-disk target, nice 15, at most two compile jobs, unset color/theme variables, and waited for CI and the allowed build slot. The owned `/Users/shoemoney/squad-retirement-adapter-target` folder, including private artifact copies, was deleted after verification. Raw hashes, versions and execution evidence remain in this report.
