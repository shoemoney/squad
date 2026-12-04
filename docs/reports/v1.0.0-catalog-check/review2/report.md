# Second catalog readthrough follow-up

Base: `b3e6e16af195e232173255dd3e9db6694e0ab9bd`. Review: `073ae465a`, `fix-check-catalog-2.md`. Branch: `fix/v1.0.0-catalog-refresh`. No live model calls or spending; every request in the tests is to a recorded loopback provider.

## Decision and remaining integration

The two money findings are reproduced by unignored, request-level red tests. Per the coordinator's direction, this branch does **not** introduce a separate confirmation-threshold or alias-price admission comparison. The billing owner must connect the cleared `squad_core::admission::decide_admission` contract. Until that lands, the public proof API and an unpinned automatic alias repair remain unsafe for unapproved paid starts. This report does not claim release readiness.

The staged proof transport API is:

```rust
pub struct RetiredProofStart<A> {
    pub caller_ceiling_usd: f64,
    pub approval: A,
}
pub async fn prove_retired<A: Send + Sync>(
    config: &SquadConfig,
    model: &str,
    start: RetiredProofStart<A>,
) -> Result<String, RoomError>;
```

The carrier preserves the caller's ceiling and opaque approval value for the shared boundary. It does not validate or issue approval. Existing chooser callers supply `None::<()>` and retain their existing capped proof ceilings; no placeholder value is represented as a financial permit. The generic parameter must be replaced or consumed by the final shared admission type before claiming the money tests pass. The chooser widget and its backend trait are unchanged.

Billing-owner handoff, with unchanged agents source line numbers:

- `crates/squad-agents/src/resolver.rs:382–394`: first identity probe admission and dispatch.
- `crates/squad-agents/src/resolver.rs:399–404`: larger identity retry needs the same approval/bound.
- `crates/squad-agents/src/resolver.rs:513–516`: do not evict the existing alias cache on an admission refusal.
- `crates/squad-agents/src/resolver.rs:521–530`: automatic repair dispatch must use that same admitted path.
- `crates/squad-agents/src/openrouter.rs:728–746`: carry and enforce the approved provider price ceiling for `~` identity probes. The existing zero-price legacy discovery cap remains.

## Findings addressed

1. **Kept alias recovery:** the room now restores durable Keep pins before constructing AliasRecovery. Recovery sees the effective concrete roster, so rejection of the kept model cannot rediscover a moved alias. The test opens with a moved paid cache target, then simulates rejection while the cache still names the kept model. It requires exactly the four explicitly chosen proof requests plus the one concrete work request, zero alias POSTs. General unpinned repair admission is still the billing item above. Public `retirement::prepare` and `ping::diagnose` also restore pins; expired receipts refuse before discovery and cannot cause another proof.
2. **Public proof confirmation:** red test and approval/ceiling carrier staged; shared admission comparison pending, as directed.
3. **Broad zero-request regression:** restored the all-POST matcher in `retired_route` and added an explicit received-request assertion. Nonstreaming probes cannot escape it.
4–8. Existing setup-scan, frozen work-binding, unpriced audit/write, saved-roster adapter and both receipt gates remain covered; their assertions are retained.
9. **Arbitrary removed IDs:** ConfigError::UnknownModel supplies labelled replacement (recommended, `squad setup`), retry and cancel steps. Reopening recovery no longer removes the saved member or substitutes the judge. Tests cover member/judge, ping on/off, repeated opens and the navigation recovery adapter; no request is sent or saved binding changed by disclosure.
10. **One authored source for selector facts:** `crates/squad-protocol/src/catalog-policy.json` now owns paid defaults, free candidates/judge, notes, qualified retirement suggestions, search billing selectors and the existing provisional unknown-alias hold. Build-time generation supplies Rust constants. No ID, value, qualification or successor is added by this extraction. The audit generator writes byte-identical agents/protocol numeric snapshots; the agents fallback and protocol fallback labels consume the protocol copy. Changed-price tests cover free-to-paid and paid-to-zero transitions without trusting list membership or `:free` labels. Replacement tests retain all four existing role requirements. The provisional hold remains a hold, not permission or an enforceable provider bound.
11. **Validation scope:** the prior report explicitly selected four changed crates, not the whole workspace (`durable-retirement/report.md`, Validation, and `checks/guard.py`). The review's qualified total is correct. This follow-up records its actual commands and failures separately, without turning a dependency compilation into a claimed test run.
12. No authorship attribution was added.

Provider-family reasoning prefixes in `agents/openrouter.rs:229–263` are wire-protocol behavior, not concrete model IDs, prices or alias targets. They remain. `core/router/free_quota.rs:178–207` derives a candidate spelling, then requires an exact current catalog row and a separately confirmed paid transition; it is not a curated successor mapping. Neither is promoted into static model metadata on the strength of a name.

## Validation

Capacity-triage checkpoint: fmt and workspace Clippy passed; full protocol, store, agents and CLI tests passed. Core full run failed at the new alias admission regression; the proof regression also failed separately as expected. Every other core test passed with only those two named cases filtered. TUI was interrupted at the coordinator's request; test-support and final repeat fmt/Clippy were not run. No TUI or workspace-wide green claim is made. Logs, parsed partial totals and exact commands are retained in `checks/`. The owned validation process tree was stopped and the dedicated target removed before handoff. Next: integrate the cleared shared admission API at the documented call sites, make both red tests pass, then run full core/TUI/test-support and final fmt/Clippy checks. Build guard checks CI before every Cargo invocation, uses nice 15 and a dedicated internal target, and waits when more than one other build is active. Colour/theme and real provider-key variables are unset.

The existing live catalog counts and accepted prices are unchanged. Flint v1.1 remains the first unqualified candidate in the earlier follow-up report; no calls or promotion were made. The scheduled refresh already runs both updated offline Python suites, so snapshot-copy/selector-policy regressions are included without changing the workflow.
