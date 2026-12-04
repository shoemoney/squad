# Remaining catalog request boundaries

Base: `eb99c3a3b70e1166bada76972a5e42b775f63f40`, rebased from the integrator head before implementation. Branch: `fix/v1.0.0-catalog-refresh`.

Implementation commits: `4a6dd1efd` (request boundaries), `9ccdebc2b` (proof command), `e14451340` and `2be9e5e` (refresh and independent shipped-price validation).

1. **Setup scans and health/proof requests:** scan plans omit retired saved members/judges as executable targets and disclose the canonical retirement reason/options. Core checks the entire setup snapshot before saving it, before cached/skipped health checks and before proof reservations. Transport checks exact model IDs before forming JSON bodies for health, readiness, alias probes and streaming generations. Unknown alias identity discovery remains permitted; the existing post-resolution gate handles its concrete result. Tests forbid POSTs and assert no wire body or scan target is formed. Member/judge and enabled/skipped health cases are covered.
2. **Frozen durable work:** attempt admission checks the persisted concrete binding after owner/fence validation, before creating a started grant, attempt row or budget charge. A retired binding becomes an explicit MODEL_UNAVAILABLE refusal with MODEL_RETIRED, reason and labelled choices; no failover/replacement occurs. The regression has an allowed current roster and an old retired frozen model, and asserts no started request, no attempt row and unchanged concrete binding. The transport guard also protects already-held grants.
3. **Unpriced paid refresh:** all listed tracked entries must have complete finite nonnegative pricing (including inherited long-context tiers). Missing prices cannot be acknowledged by a matching baseline. A corrupt unpriced shipped snapshot also fails even when the provider and baseline have valid prices; fresh valid metadata can repair it through regeneration. Default/headless write refuses before touching any output, names each model and offers labelled Skip (recommended)/Stop choices. Interactive Enter explicitly chooses Skip; EOF or Stop writes nothing. `--skip-unpriced ID` retains last valid numeric data, or omits a previously invalid snapshot row while retaining baseline tracking; the audit still exits unsuccessfully until pricing is valid. Offline tests verify byte-for-byte unchanged outputs on refusal, no network requests, poisoned baselines, explicit skip and valid/invalid price tiers.

Catalog rows, prices, model counts and qualification flags are unchanged from the accepted base; the original per-model audit and Flint v1.1 proposal remain in the linked reports.

Explicit proof Keep remains an affirmative run-local decision. It reconfirms the exact ID through fresh public metadata and only authorizes the returned client; other clients, public wire-body construction and saved settings stay blocked. Mock tests cover listed/missing metadata and permission isolation. No live generations or credentials were used. The in-app chooser remains with its assigned owner.

## Files

Runtime: `crates/squad-agents/src/catalog/retirement.rs`, `crates/squad-agents/src/openrouter.rs`, `crates/squad-core/src/ping.rs`, `crates/squad-core/src/router/executor.rs`, `crates/squad-cli/src/wizard/scan_plan.rs`, `crates/squad-cli/src/catalog.rs` (proof only).

Tests/scripts: `crates/squad-agents/tests/retired_request_boundaries.rs`, `crates/squad-core/tests/retired_catalog.rs`, `crates/squad-core/tests/router_store.rs`, `scripts/audit-model-catalog.py`, `scripts/test-catalog-audit.py`. Documentation: `CHANGELOG.md`, `docs/model-catalog.md`, `docs/reports/v1.0.0-catalog-check/report.md`, this report/evidence.

## Validation

Each of the four Rust route regressions failed against the unfixed base before implementation: wire body formed, setup admitted, durable request authorized and scan target formed. The price regression also failed against the base script (ValueError not raised). Red/green excerpts are in `checks.txt`. Checks use loopback mocks or temporary offline captures only.

The existing daily workflow invokes this audit without `--write`, so the unconditional missing-price failure prevents a poisoned baseline from producing a green check. No workflow change is necessary for these three fixes.

Final full checks passed: `cargo fmt --all --check`; `cargo test -p squad-agents` (242 tests), `cargo test -p squad-core` (1118 tests), `cargo test -p squad-cli` (790 tests); `cargo clippy --workspace --all-targets -- -D warnings`. Python audit 9/9 and comparison 11/11 passed; both shipped hint copies validate against the JSON schema. See `checks-final.txt`. Each top-level Cargo command waited for CI and a build slot, used nice 15, two compile jobs and one owned internal-disk target. Color/theme environment variables are unset. The owned `/Users/shoemoney/squad-catalog-request-target` build folder was deleted after verification.
