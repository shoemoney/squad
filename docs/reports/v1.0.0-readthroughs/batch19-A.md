# Batch 19 independent review — agents/protocol

Compared `origin/main` (`8db7fb8bb0ab9893f0c53d8f3e39776157a474d3`) with `origin/wip/batch-19-frozen` (`97b1a2184f59c3f4ae465ca673e078fb6024e694`). Scope: every changed function/type in `crates/squad-agents/src/**` and `crates/squad-protocol/src/**`, plus surrounding callers, admission/accounting, error consumers and request constructors needed to trace behavior.

Read-only inspection. No builds, cargo commands, tests, provider calls, source edits or pushes. Proposed tests below were not executed.

Counts: **2 certain defects; 0 likely; 0 possible.** No additional material questions.

## Certain defects

### A1 — Price protection applies only to streamed work; billable non-streaming checks bypass it

**Location:** `crates/squad-agents/src/openrouter.rs:526` (`with_price_limits`), `:879` (the only application of the limits). The omitted request shapes are constructed at `:687` (alias probe), `:741` (ping), and `:773` (contest probe), and sent by `json_model_call` at `:825` without consulting `price_limits`.

**Exact inputs/state:** A resolved model has catalog prices `{"prompt":"0.00000002","completion":"0.00000020"}`, supports reasoning, and has an output limit of at least 2048. A paid startup scan is approved, its ping cache is empty, and the daily ledger has 500 microdollars available. The provider router has an eligible endpoint charging $0.30/$1.20 per million input/output tokens, while the catalog price used for admission is $0.02/$0.20. Let the ping consume 32 input and 2048 output tokens.

**What happens:** `squad-core/src/ping.rs:490` calls `ResolutionPersistence::before_probe`, which reserves `ceil((32 × 0.00000002 + 2048 × 0.00000020) × 1e6) = 411` microdollars and admits the check. `ping` sends `stream:false`, `max_tokens:2048` and no `provider.max_price`. The more expensive endpoint is therefore not excluded by Squad's request. Its charge is $0.0024672 (2467 microdollars in the rounded reported ledger), exceeding the 500-microdollar limit. A subsequent authoritative receipt records the overrun after the spend has occurred. Even supplying a client configured with `with_price_limits` does not protect this path.

The same omission affects `contest_probe`, used by startup ballot readiness and `ProofLedger::probe`, including its repair call, and both the 16-token and 2048-token alias-resolution probes. Startup checks also precede the `launch_mode` wiring of the catalog price map, so adding handling only to the JSON transport without supplying admission prices at those callers would leave startup unprotected.

**What should happen:** Every model POST must carry a ceiling derived from the same prices as its hold, or fail before dispatch if no enforceable bound is available. This includes non-streaming checks and alias probes, not just streamed work. A configured zero ceiling must likewise remain effective for a free check.

**Confidence:** **certain** that these request paths omit/ignore the ceiling and permit this scenario. This does not assert that every real provider routes every ping to the expensive endpoint.

**Smallest catching test:** Configure a mock-backed client with a catalog ceiling, call `ping_with_cancel`, and assert the outgoing JSON contains `provider.max_price` with prompt `0.02`, completion `0.2`, request `0`. Current code fails the assertion. Parameterize the same assertion over `contest_probe` and both alias-probe token sizes; add a caller-level startup assertion to ensure its client actually receives the prices used by `before_probe`.

### A2 — A recognized daily-quota reset can disappear before the scheduler sees it

**Location:** `crates/squad-agents/src/openrouter.rs:619–643`; `crates/squad-agents/src/openrouter/rejection.rs:263–268`; `crates/squad-protocol/src/free_quota.rs:4–24`.

**Exact inputs/state:** During an admitted free `CensusMerge` or another single-assignee contest step, return HTTP 429 with a future `x-ratelimit-reset` header, for example `1796515200000`, **no** `x-ratelimit-remaining` header, and this body:

```json
{"error":{"code":429,"message":"Quota reached","metadata":{"limit_source":"openrouter_free_tier_daily"}}}
```

There is no previous active account quota barrier. Other free roster members and queued work remain.

**What happens:** Classification correctly returns `FreeQuotaExhausted`; the stream does not locally retry it. However, `http_error` refuses to put the header reset into JSON unless `quota_remaining == Some(0)`. It constructs `TransportError.raw` first and then appends the reset marker only to `TransportError.message`. `failed_detail` passes `provider_raw()` into `ErrorPayload.provider_message`, not that updated message. Consequently `free_quota::reset` sees the daily source but no reset and returns `None`.

The router's `executor::failed` misses its daily-quota branch. Its ordinary HTTP-429 failover path can mark this model as failed and queue a replacement on another free model. `squad_store::free_quota::active` also sees no barrier, so leasing does not stop further free calls. The TUI misses its quota pause and the CLI misses its dedicated quota exit. The displayed transport reason can mention the reset while these consumers behave as though no daily barrier exists.

**Another exact input exposing the same drift:** Put the reset in body metadata as `headers: {"x-ratelimit-reset":"1796515200000"}` with the same daily source, and omit the HTTP reset header. `daily_reset` recognizes body header names case-insensitively, so transport advice contains the reset. The diagnostic copier and protocol parser look only for `X-RateLimit-Reset`, so the durable barrier is again lost. This is one normalization defect, not a separate finding.

**What should happen:** Normalize a validated daily reset once into canonical structured metadata, regardless of whether the recognized reset came from an HTTP header or a differently cased body header. Preserve that canonical fact in the `ErrorPayload` consumed by the scheduler, store, CLI and TUI. A missing redundant remaining-count header must not erase an already identified daily barrier.

**Confidence:** **certain**. The added `metadata_daily_quota_preserves_reset_without_the_named_provider_message` test already uses the first response shape (header reset without remaining count), but asserts only that the transport reason contains the marker; it never checks the executor-to-scheduler handoff.

**Smallest catching test:** Extend that mock response through `failed_detail`, capture its submitted `ErrorPayload`, and assert `squad_protocol::free_quota::reset(&payload)` equals the header timestamp. Repeat with the lowercase body-header variant. A router regression should additionally assert the resulting persisted error activates `squad_store::free_quota::active` and prevents another free lease before reset.

## Questions

None added. The two findings above have concrete reachable inputs and do not depend on an unanswered product-policy question.

## Coverage notes

- Traced grant price freezing/reuse and output funding in router admission, the runtime catalog map, every production `stream_attempt` caller (member/debate/tournament, core judge, all structured mode executors, and the bare-executor wrapper), and their transport-error paths into `failed_detail`.
- Read the complete stream retry/fallback loop and HTTP/SSE/JSON error envelopes. The streamed ceiling survives optional-hint removal and local retries; optional-hint retries are guarded against observed generation metadata/usage/output. No separate material defect found in those changes.
- Traced failure classification, recovery, rejection checks and reset extraction through accounting, scheduler failover, durable free-quota blocking, CLI exit and TUI pause. A2 records the duplicated normalization rules that demonstrably disagree.
- Traced `provider_price_ceiling` from both callers through its decimal/scientific scaling and fixed-request-fee exclusion. No additional material money-arithmetic defect established in that function.
- Traced `FreeQuotaPaid` from TUI construction through request identity/router dispatch and paid-quote validation; no additional defect attributed to the new protocol variant.
- Read `CensusReport::headline` with report construction, tally validation and export consumers; read `CrosscheckNormalization::validate` with candidate construction and executor validation/repair consumption. No material defect established in those changes.
- Reviewed added test code as text only. Repository working tree remains clean.

verified
