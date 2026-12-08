# Paid text admission and optional search fees

Branch: `fix/v0.7.0-search-fee-admission`, based on `origin/integration/v0.7.0-rc3`.

## Cause and affected paths

`crates/squad-store/src/accounting.rs::CatalogPrices::for_model` parsed the
catalog's `web_search` price as a fixed request fee, then rejected every positive
search price except the documented bounded `perplexity/sonar-pro-search` fee.
The refusal was `Search charges have no documented per-request bound`.
Capability metadata was treated as evidence that search would be used.

- Ordinary paid replies call `for_model` through `dispatch_unit` and
  `start_priced`, so they were refused before provider dispatch.
- Debates call it while constructing their preflight in `orchestrator/driver.rs`.
- Tournaments and other contests call it through `router/bounds.rs`. Both the
  whole-plan worst case and rolling per-attempt admission were affected.
- Model checks used `CatalogPrices::parse` through
  `ResolutionPersistence::before_probe`: they did **not** get this refusal, but
  reserved a search fee even when no search was requested. They now use
  model-aware pricing, including native-search refusal and bounded Sonar fees.
  Unknown alias identities retain their existing provisional $0.01 hold.
- The wizard's scan estimate calls `for_model`, so ordinary paid catalog entries
  became unpriceable there too. No wizard or startup files were changed.
- Tournament expected-cost forecasting previously used `parse`; it now uses the
  same model-aware prices as admission.

## What the requests send

The streaming builder sends a resolved model, text-only messages, streaming usage
options, `max_tokens`, supported reasoning settings and, where appropriate, a
sanitized response schema. Nonstreaming pings and alias probes send text messages,
a token limit and optional reasoning effort. None sends search tools,
`web_search_options`, provider search settings, image/audio input or requested
image/audio output. Previously, an accepted `:online` slug or a dedicated native
search model could nevertheless trigger search.

OpenRouter's current [plugin documentation](https://openrouter.ai/docs/guides/features/plugins/overview)
explains that account-default plugins apply when omitted, `:online` enables the
web plugin, and `{"id":"web","enabled":false}` disables a default web plugin.
Every outgoing builder now sends that explicit disabling entry and rejects
`:online` variants. There is no enabled search plugin, search option or search
tool in the resulting body. The outgoing-body regression checks streaming,
ping and alias-probe requests. Native search built into a dedicated model is a
separate pricing case, not disabled by an optional-plugin setting.

The [search server-tool documentation](https://openrouter.ai/docs/guides/features/server-tools/web-search)
requires adding `openrouter:web_search` to `tools`; it permits multiple searches
within one request. Squad does not add this tool. A catalog search rate alone
therefore does not make optional search a cost of Squad's ordinary text call.

OpenRouter documents an account/organization “Prevent overrides” setting that
can enforce a plugin despite request settings. The client cannot inspect or
override that server policy; full provider-reported totals remain authoritative
at settlement. No paid request was made to verify server behavior.

## Price fields after the fix

The [Models documentation](https://openrouter.ai/docs/guides/overview/models#pricing-object)
defines token/request units and conditional pricing overrides. The implementation
uses these fields as follows:

| Field | Previous behavior | Current behavior |
| --- | --- | --- |
| `prompt`, `completion` | Required nonnegative finite token prices | Still required; bound complete input/output allowances |
| `web_search` | Added to every call; positive values usually refused | Inapplicable to search-disabled ordinary text requests, including malformed optional rates; native search requires a documented bound |
| `request` | Added once per provider attempt | Still added once per attempt, including each retry and applicable override |
| `internal_reasoning` | Ignored | Validated; all output tokens are bounded at `max(completion, internal_reasoning)` because the output allowance includes reasoning tokens |
| `overrides` | Ignored | Validated; include each tier reachable by the prompt bound, taking component-wise worst prices across base and reachable tiers; time windows are conservatively covered without relying on dispatch time |
| `image`, `audio` | Ignored, no blanket refusal found | Still inapplicable to text-only requests; covered by regression tests |
| Cache prices | Not applied | No cache discount is assumed for reservations |

A `min_prompt_tokens` threshold applies strictly above its value, matching the
documentation. Tests cover the threshold boundary, partial overrides, reasoning
rates and invalid text prices. Keeping the base and taking component-wise maxima
can overreserve compared with a particular discounted tier; it cannot reduce the
text bound. Request and bounded-search fee maxima are accumulated separately so
overlapping overrides cannot underreserve their sum.

Dedicated model slugs containing `search`, Sonar model slugs and `:online`
variants fail closed unless explicitly bounded. The existing Sonar Pro Search
whole-request fee exception remains: the [current model documentation](https://openrouter.ai/perplexity/sonar-pro-search)
still specifies tokens plus $18 per thousand requests. Its missing or malformed search price still
refuses admission. Future search opt-in requires both a transport change and a
proven pricing bound; no opt-in exists in these builders.

The new refusal is:

> {model} charges per web search and Squad cannot cap that. Remove it with /models or pick the non-search version.

For example, `{model}` is `openai/flagship:online`, not an unnamed catalog entry.

## Settlement and regression coverage

Settlement already used the full provider `usage.cost`, independent of the token
estimate. No production settlement change was needed. New regressions establish
that an unexpected search-inclusive total is persisted, shown through the
published `BudgetState` spent value, and counts against subsequent cap admission.
The receipt is never clamped to the smaller reservation or silently dropped.
Existing duplicate-settlement, concurrent admission, unknown-call, retry,
midnight, plan-share and spend-bound assertions are retained.

The five-provider offline tournament fixture seats Anthropic, OpenAI, Google,
xAI and DeepSeek model slugs with search fees $0.01/$0.01/$0.014/$0.005/$0.01,
text token prices, a request fee, cache discount, image/audio prices, reasoning
prices and a prompt-tier override. Under a $50 cap, its reservation, whole-plan
worst case, largest-attempt share and call count exactly match an independent
catalog spelling out the worst text-only prices. Preflight makes no completion
calls. Additional tests cover native/online refusal and ordinary request-fee
reservation.

## Validation

The uninterrupted dev3 gate exited **0**: format check passed, workspace/all-targets
Clippy passed with warnings denied, and workspace tests reported **2,554 passed,
0 failed, 14 ignored** across 365 summaries. Counts are raw reported totals,
including the existing nested WAL child summary. All existing ignores remain;
no tests were newly ignored. The four focused test binaries also passed all
54 tests before the full gate. No money-safety assertion was relaxed.

```sh
env -u RUST_TEST_THREADS -u NO_COLOR -u COLORTERM -u SQUAD_THEME -u COLORFGBG CARGO_BUILD_JOBS=6 bash -c 'cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --no-fail-fast'
```

`RUST_TEST_THREADS` was unset, so Rust's default test concurrency was used.
Only one Cargo build/gate ran at a time in this session. The complete gate log is
`/tmp/search-fee-gate.log`. All provider verification uses local fixtures;
only public documentation was read. No credentials or `.env` files were read.
Build artifacts are cleaned with `cargo clean` after verification.

## Files changed

- `CHANGELOG.md`
- `crates/squad-store/src/accounting.rs`
- `crates/squad-store/tests/daily_spend.rs`
- `crates/squad-agents/src/openrouter.rs`
- `crates/squad-agents/tests/agents_openrouter.rs`
- `crates/squad-core/src/resolution.rs`
- `crates/squad-core/src/router/expected_cost.rs`
- `crates/squad-core/tests/contest_reservations.rs`
- `crates/squad-core/tests/dispatch_reservations.rs`
- `docs/reports/v0.7.0-search-fee/report.md`
