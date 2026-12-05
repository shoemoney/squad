# Independent release catalog check

Fetch time (UTC): 2026-12-04T07:40:10Z. Live list: 468 entries, fetched keylessly from https://openrouter.ai/api/v1/models. Endpoint checks: 2026-12-04T07:41:07–07:41:09Z. Branch `fix/v1.0.0-catalog-refresh`, head `d7fd5923540eda1d24e10a0219b9a12adadbde65`; reviewed diff `c1d41a628...origin/fix/v1.0.0-catalog-refresh` (56 files).

Read-only source review and public GETs only. No builds, Cargo, model requests, keys, pushes, or repository edits. The `branch/` directory is an extracted source copy at that head; citations below refer to it. No execution-based runtime verification is claimed.

## Result and counts

Every one of 38 distinct shipped ids compared: 20 snapshot rows (9 free, 11 paid), 34 hints, 16 overlapping. All 20 snapshot rows match live prompt/completion prices, complete pricing objects, context length, provider context/max output, and supported parameters. **Zero underpriced rows, zero recorded limit/parameter differences, zero free-to-paid changes in snapshot rows.** The two hint copies (`catalog.json`, `crates/squad-agents/src/catalog/builtin-catalog.json`) are byte-identical. Hints contain no numeric prices, limits, or supported-parameter claims: 18 hint-only ids therefore have no such shipped baseline to compare, rather than an assumed zero price.

Five retained hidden hint ids are absent from the live list; two further hidden ids have the reported endpoint availability issues. Those seven are confirmed known conditions, not newly discovered numeric drift. Three material code/maintenance findings follow.

## Findings

### 1. Hidden is a discovery filter, not a runtime deny rule — certain

Location: `crates/squad-agents/src/catalog/mod.rs:440–458,670–676`; `crates/squad-agents/src/resolver.rs:259–307,345–377`; `crates/squad-cli/src/sessions.rs:124–185`; `crates/squad-cli/src/catalog.rs:301–315`.

Shipped: seven unavailable ids have `hidden:true`; the five vanished ids and router are excluded from snapshot/discovery. Live: `openrouter/free` and `scaledown/toolcall:free` remain present at zero prompt/completion price despite respectively zero endpoints and zero operational endpoints. Runtime resolution normalizes the full provider inventory, without consulting hints, hidden flags, or endpoint status. A concrete configured id present in that inventory pins successfully.

An old `.env`/saved setting with `SQUAD_MODEL_<NICK>` or `SQUAD_JUDGE_MODEL` can therefore still select a listed hidden id. `--env-file <path>` can select such settings (`crates/squad-cli/src/args.rs:52–54`). There is no generic `--model` room-selection flag; the explicit CLI path `squad catalog prove <model-id>` accepts any live inventory id, and `--free` also enumerates the raw inventory, including hidden ids. These paths were read, never invoked. Resuming restores saved model strings before startup (`sessions.rs:124`, `main.rs:630–639`), so it has the same reachability. Current free and paid defaults are concrete, present, and not hidden (`squad-protocol/src/roster.rs:10–39`, `config.rs:417–425`); none defaults to these seven ids.

What the user sees: truly absent concrete ids fail startup with `Unknown OpenRouter model in SQUAD_MODEL_<NICK>: <id>.` (or judge variable), `squad-core/src/room.rs:418–437`, `squad-protocol/src/config.rs:301–303`. Interactive reopening recovery removes that binding and says `Dropped unavailable binding <variable>: <model>. Choose models, retry, or go back.` (`adapter.rs:509–538`). Listed hidden ids instead proceed to ordinary health checks; there is no message that the catalog hid them or why. With `--no-ping`, the report says `check skipped` and marks the seat OK (`squad-core/src/ping.rs:337–365`); a recent successful ping can also be reused (`ping.rs:467–484`). Thus a listed hidden id can reach generation, where ordinary provider failure handling applies. With checks enabled, failed checks block interactive startup; headless startup keeps survivors and reports failed seats (`room.rs:438–461`). Hidden alone guarantees neither rejection nor a clear up-front reason. The router's empty endpoint list does not itself prove the routing service is broken; no service call was made.

Why it matters: the release's conservative hiding does not protect existing users or explicit commands from the exact availability conditions it documents. The claim that users never have to guess is not met for listed hidden ids. Recommend a shared, explicit availability policy/warning at configured-selection and resume/proof boundaries; retain the separate handling of a router whose endpoint API may not describe its routing service.

### 2. Daily drift audit fails permanently on acknowledged hidden history and blocks proposals — certain

Location: `scripts/audit-model-catalog.py:27–59,103–106`; `.github/workflows/model-catalog.yml:23–37`.

Shipped behavior: the audit loops over every hint including hidden ids; `gone`, `no provider endpoints`, or `no operational provider endpoints` always becomes a problem. Live: the same five absent hints, empty router, and degraded Scaledown endpoint remain. Even with all 20 recorded metadata rows matching, this fresh audit must exit 1 for those seven conditions. Setting `hidden:true` again does not resolve its failure. The later proposal step has default success gating, so it is skipped after the audit fails; only evidence upload uses `always()`.

Why it matters: after merging this branch, daily runs remain red for accepted conditions and automatic proposals cannot run. This is not a false-green issue; it is an unresolvable-through-refresh baseline that obscures new drift. Record acknowledged unavailable conditions separately and fail on changes from that baseline (while continuing to flag newly unavailable visible ids), or give the independent proposal stage explicit failure-independent execution.

### 3. Hint-only drift is not compared, and remediation can replay a historic capture — certain

Location: `scripts/audit-model-catalog.py:19–24,36–44,71–72,86–102`; `docs/model-catalog.md:190–198`.

Shipped: numeric metadata comparisons require `before` from the 20-row snapshot. Live: 18 hint-only ids have no `before`; 13 exist and five are absent. For example `x-ai/grok-4.3` currently has prompt/completion $1.25/$2.50 per million and a 1,000,000 context / 900,000 max output, but none is recorded in its hint. A future price, limit, or parameter change to that hint-only model will not be detected. The `:free` price check catches a nonzero prompt/completion for suffix-marked ids, but not all zero-priced non-suffix ids. Current always-red conditions mask this blind spot; once those are accounted for, it can pass with hint-only metadata drift. No recorded numeric mismatch exists today for these models.

The documented regeneration command uses the committed release raw directory without `--fetch`. Moreover, existing `shipped-models.json` and `shipped-hints.json` override current source baselines even if `--fetch` is added; those are the pre-change 22-row/34-hint capture. Reusing the documented directory can replay old prices/metadata and restore old hints. The generated report also hardcodes 22 snapshot rows although this branch ships 20 (`audit-model-catalog.py:72`).

Why it matters: a failure's console output names an id and category, and the artifact table contains both values, but the console gives no repair command, and the docs' concrete command is historical reproduction rather than a safe current refresh. For a current maintenance run, fetch into a fresh empty raw directory, inspect all evidence, regenerate there with `--write`, and review both hint copies and snapshot; do not mistake this for resolving finding 2. Add numeric baselines for hint-only models if their drift is meant to be covered.

## Daily-check failure semantics

Scheduled daily at 09:23 UTC and manually dispatchable; checks out the repository default branch, not the release branch (`model-catalog.yml:3–5,16–18`). The check only protects this release once those changes reach the scheduled/default branch.

Network exceptions/timeouts, non-404 HTTP errors, responses over 8 MiB, malformed JSON, missing required `data`, and unreadable endpoint files propagate as failures; they are not converted into “no drift” (`audit-model-catalog.py:87–102`). A list of `data:[]` causes all 38 ids to be reported gone and exits 1; it is not treated as fine. A 404 model-list error without `data` fails parsing. Endpoint 404s are saved and interpreted as zero endpoints, causing a failure for listed models. Missing endpoint status is not operational. Complete pricing dictionaries are compared for every snapshot row, so price drift is not ignored; context, entire top_provider object, ordered supported_parameters arrays, and any advertised expiry also fail. The parameter comparison is order-sensitive and can flag reordering without a capability change. All 38 cannot disappear silently. An already open proposal does not suppress this audit. An interrupted fetch may leave raw evidence but no completed report. These statements follow directly from code; no workflow was run.

## Live endpoint claim checks

All seven report claims confirmed against the list and public endpoint responses. “Certain” here means observed metadata, not tested model availability.

| Model id | Shipped value | Live value | Impact / confidence |
|---|---|---|---|
| `recursive/flint-v1.0:free` | hidden=true; absent/removed snapshot | absent from list; endpoint HTTP 200, 0 endpoints, statuses `[]` | Historical setting fails current identity lookup; certain |
| `anthropic/claude-opus-latest` | hidden=true; absent/removed snapshot | absent from list; endpoint HTTP 404, 0 endpoints, statuses `[]` | Historical setting fails current identity lookup; certain |
| `anthropic/claude-fable-latest` | hidden=true; absent/removed snapshot | absent from list; endpoint HTTP 404, 0 endpoints, statuses `[]` | Historical setting fails current identity lookup; certain |
| `openai/gpt-sol-latest` | hidden=true; absent/removed snapshot | absent from list; endpoint HTTP 404, 0 endpoints, statuses `[]` | Historical setting fails current identity lookup; certain |
| `x-ai/grok-latest` | hidden=true; absent/removed snapshot | absent from list; endpoint HTTP 404, 0 endpoints, statuses `[]` | Historical setting fails current identity lookup; certain |
| `openrouter/free` | hidden=true; no snapshot row | listed; prompt=0, completion=0; endpoint HTTP 200, 0 endpoints, statuses `[]` | Listed hidden id still pins; endpoint availability not checked by resolver; certain |
| `scaledown/toolcall:free` | hidden=true; no snapshot row | listed; prompt=0, completion=0; endpoint HTTP 200, 1 endpoints, statuses `[-2]` | Listed hidden id still pins; endpoint availability not checked by resolver; certain |

Raw response files are in `endpoints/`; fetch status/time in `endpoint-summary.json`. URLs follow `https://openrouter.ai/api/v1/models/<id>/endpoints`. Flint v1.0 returns HTTP 200 with an empty endpoint list, unlike the four vanished aliases' HTTP 404; the disappearance claim refers to absence from the model list.

## Missing free candidate (no model tests)

`recursive/flint-v1.1:free`: prompt/completion **0/0**, context **262,144**, provider context **262,144**, max output **235,929**; supports tools, max_tokens, reasoning, include_reasoning, response_format, seed, stop, temperature, top_p, logprobs, top_logprobs. One endpoint, status 0. It is absent from both shipped hints and snapshot and from the four-seat free roster. Its live description calls it a 39.8B-total / approximately 2.5B-active MoE for coding agents. **Possible** strong entrant candidate based on that metadata, not measured quality or Squad contract readiness. Qualification is still required before promotion. The live router alias `~recursive/flint-latest:free` is also absent, but is the same family, not a second independent candidate. No other free text/tool family is wholly missing from both shipped catalog sources in this capture.

For clarity, the default roster is narrower than the catalog: Particle, Gemma, Lightning, Liquid and others already ship as catalog rows but are not default entrants. I do not count those as newly missing catalog models. No generations were used to assess strength.

## Complete per-id comparison

Each row gives actual shipped numeric/capability metadata and live metadata. Prices are USD per token; multiply by 1,000,000 for USD per million. `null` max output means the provider publishes no value; it does not mean zero. Free classification here compares prompt and completion exactly; ancillary pricing objects were separately compared for all 20 snapshot rows and match completely. Supported parameter arrays match exactly, including order, for all 20 rows. For hint-only entries, `unrecorded` is absence of a shipped claim, not an invented mismatch. All observed metadata comparisons below are **certain**. Five absent retained ids are the only id-existence differences; their hidden status is intentional. No additional numeric/capability drift was found.

### `baidu/ernie-5.5-flash-preview:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:4`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1024000,"top_provider_context":1024000,"max_output":921600,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","response_format","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1024000,"top_provider_context":1024000,"max_output":921600,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","response_format","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `nvidia/nemotron-3.5-super-vl:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:30`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":131072,"supported_parameters":["include_reasoning","max_tokens","reasoning","response_format","seed","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":131072,"supported_parameters":["include_reasoning","max_tokens","reasoning","response_format","seed","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `nvidia/nemotron-3-ultra-550b-a55b:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:56`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":65536,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":65536,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `nvidia/nemotron-3.5-lightning:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:81`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":65536,"supported_parameters":["include_reasoning","max_tokens","reasoning","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":65536,"supported_parameters":["include_reasoning","max_tokens","reasoning","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `google/gemma-4-31b-it:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:105`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":262144,"top_provider_context":262144,"max_output":32768,"supported_parameters":["include_reasoning","max_tokens","reasoning","response_format","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":262144,"top_provider_context":262144,"max_output":32768,"supported_parameters":["include_reasoning","max_tokens","reasoning","response_format","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `particle-ai/particle-1:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:130`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["frequency_penalty","include_reasoning","logprobs","max_tokens","min_p","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["frequency_penalty","include_reasoning","logprobs","max_tokens","min_p","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `recursive/flint-v1.0:free`

Source: `catalog.json:75`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `absent`

Verdict: absent retained hidden hint; see endpoint and runtime findings.

### `google/lyria-3-pro-preview`

Source: `catalog.json:89`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1048576,"top_provider_context":1048576,"max_output":65536,"supported_parameters":["max_tokens","response_format","seed","temperature","top_p"],"free_prompt_and_completion":true}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `google/lyria-3-clip-preview`

Source: `catalog.json:93`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1048576,"top_provider_context":1048576,"max_output":65536,"supported_parameters":["max_tokens","response_format","seed","temperature","top_p"],"free_prompt_and_completion":true}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `liquid/lfm-3-1.7b:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:165`; hint hidden: `True`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":262144,"top_provider_context":262144,"max_output":8192,"supported_parameters":["frequency_penalty","include_reasoning","logprobs","max_completion_tokens","max_tokens","min_p","presence_penalty","reasoning","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":262144,"top_provider_context":262144,"max_output":8192,"supported_parameters":["frequency_penalty","include_reasoning","logprobs","max_completion_tokens","max_tokens","min_p","presence_penalty","reasoning","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `openrouter/free`

Source: `catalog.json:109`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":200000,"top_provider_context":null,"max_output":null,"supported_parameters":["frequency_penalty","include_reasoning","logprobs","max_completion_tokens","max_tokens","min_p","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":true}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `nvidia/nemotron-3-nano-omni-30b-a3b-reasoning:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:200`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":256000,"top_provider_context":256000,"max_output":65536,"supported_parameters":["include_reasoning","max_tokens","reasoning","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":256000,"top_provider_context":256000,"max_output":65536,"supported_parameters":["include_reasoning","max_tokens","reasoning","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `google/gemma-4-26b-a4b-it:free`

Source: `crates/squad-agents/src/catalog/builtin-models.json:224`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":262144,"top_provider_context":262144,"max_output":32768,"supported_parameters":["include_reasoning","max_tokens","reasoning","response_format","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":262144,"top_provider_context":262144,"max_output":32768,"supported_parameters":["include_reasoning","max_tokens","reasoning","response_format","seed","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":true}`

Verdict: all requested fields match; no spending/limit drift.

### `anthropic/claude-opus-latest`

Source: `catalog.json:146`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `absent`

Verdict: absent retained hidden hint; see endpoint and runtime findings.

### `anthropic/claude-fable-latest`

Source: `catalog.json:151`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `absent`

Verdict: absent retained hidden hint; see endpoint and runtime findings.

### `openai/gpt-sol-latest`

Source: `catalog.json:156`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `absent`

Verdict: absent retained hidden hint; see endpoint and runtime findings.

### `google/gemini-4-neon`

Source: `crates/squad-agents/src/catalog/builtin-models.json:249`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000003","completion_USD_per_token":"0.000015","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000003","completion_USD_per_token":"0.000015","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `x-ai/grok-latest`

Source: `catalog.json:173`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `absent`

Verdict: absent retained hidden hint; see endpoint and runtime findings.

### `meta/muse-wonder`

Source: `crates/squad-agents/src/catalog/builtin-models.json:284`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000004","completion_USD_per_token":"0.00002","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","repetition_penalty","response_format","seed","structured_outputs","temperature","tool_choice","tools","top_k","top_p"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000004","completion_USD_per_token":"0.00002","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["include_reasoning","max_tokens","reasoning","reasoning_effort","repetition_penalty","response_format","seed","structured_outputs","temperature","tool_choice","tools","top_k","top_p"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `perplexity/sonar-pro-search`

Source: `crates/squad-agents/src/catalog/builtin-models.json:314`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000003","completion_USD_per_token":"0.000015","context_length":200000,"top_provider_context":200000,"max_output":8000,"supported_parameters":["frequency_penalty","include_reasoning","max_tokens","presence_penalty","reasoning","structured_outputs","temperature","top_k","top_p","web_search_options"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000003","completion_USD_per_token":"0.000015","context_length":200000,"top_provider_context":200000,"max_output":8000,"supported_parameters":["frequency_penalty","include_reasoning","max_tokens","presence_penalty","reasoning","structured_outputs","temperature","top_k","top_p","web_search_options"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `scaledown/toolcall:free`

Source: `catalog.json:186`; hint hidden: `True`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0","completion_USD_per_token":"0","context_length":1000000,"top_provider_context":1000000,"max_output":900000,"supported_parameters":["tool_choice","tools"],"free_prompt_and_completion":true}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `mistralai/mistral-nemo`

Source: `catalog.json:199`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.000000029","completion_USD_per_token":"0.00000003","context_length":131072,"top_provider_context":131072,"max_output":16384,"supported_parameters":["frequency_penalty","logit_bias","logprobs","max_tokens","min_p","presence_penalty","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `upstage/solar-mini-4-5`

Source: `crates/squad-agents/src/catalog/builtin-models.json:341`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.00000001","completion_USD_per_token":"0.00000004","context_length":524288,"top_provider_context":524288,"max_output":131072,"supported_parameters":["frequency_penalty","include_reasoning","max_tokens","parallel_tool_calls","presence_penalty","reasoning","reasoning_effort","response_format","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.00000001","completion_USD_per_token":"0.00000004","context_length":524288,"top_provider_context":524288,"max_output":131072,"supported_parameters":["frequency_penalty","include_reasoning","max_tokens","parallel_tool_calls","presence_penalty","reasoning","reasoning_effort","response_format","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `inclusionai/ling-3.0-flash`

Source: `catalog.json:221`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.000000021","completion_USD_per_token":"0.000000063","context_length":262144,"top_provider_context":262144,"max_output":32768,"supported_parameters":["frequency_penalty","include_reasoning","logit_bias","logprobs","max_tokens","min_p","presence_penalty","reasoning","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `z-ai/glm-5.3-flash:batch`

Source: `catalog.json:232`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.000000023","completion_USD_per_token":"0.000000068","context_length":1048576,"top_provider_context":1048575,"max_output":943717,"supported_parameters":["frequency_penalty","include_reasoning","logit_bias","logprobs","max_tokens","min_p","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `mistralai/ministral-8b-2512:batch`

Source: `catalog.json:243`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.000000075","completion_USD_per_token":"0.000000075","context_length":262144,"top_provider_context":262144,"max_output":209715,"supported_parameters":["frequency_penalty","max_tokens","presence_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `meta-llama/llama-3.1-8b-instruct`

Source: `catalog.json:254`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.00000005","completion_USD_per_token":"0.00000008","context_length":131072,"top_provider_context":131072,"max_output":117964,"supported_parameters":["frequency_penalty","logit_bias","logprobs","max_tokens","min_p","presence_penalty","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `mistralai/ministral-3b-2512`

Source: `catalog.json:265`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.0000001","completion_USD_per_token":"0.0000001","context_length":131072,"top_provider_context":131072,"max_output":104857,"supported_parameters":["frequency_penalty","max_tokens","presence_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `rekaai/reka-edge`

Source: `catalog.json:276`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.0000001","completion_USD_per_token":"0.0000001","context_length":16384,"top_provider_context":16384,"max_output":14745,"supported_parameters":["frequency_penalty","logprobs","max_tokens","presence_penalty","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `openai/gpt-oss-20b:batch`

Source: `catalog.json:287`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.000000024","completion_USD_per_token":"0.000000112","context_length":131072,"top_provider_context":131072,"max_output":117964,"supported_parameters":["frequency_penalty","include_reasoning","logit_bias","max_tokens","min_p","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `anthropic/claude-haiku-5.5`

Source: `crates/squad-agents/src/catalog/builtin-models.json:371`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.0000001","completion_USD_per_token":"0.0000005","context_length":1000000,"top_provider_context":1000000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","stop","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.0000001","completion_USD_per_token":"0.0000005","context_length":1000000,"top_provider_context":1000000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","stop","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `openai/gpt-6.1-sol`

Source: `crates/squad-agents/src/catalog/builtin-models.json:412`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000002","completion_USD_per_token":"0.00001","context_length":1050000,"top_provider_context":1050000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","seed","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000002","completion_USD_per_token":"0.00001","context_length":1050000,"top_provider_context":1050000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","seed","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `x-ai/grok-4.3`

Source: `catalog.json:320`; hint hidden: `False`.

Shipped: `unrecorded (hint only)`

Live: `{"prompt_USD_per_token":"0.00000125","completion_USD_per_token":"0.0000025","context_length":1000000,"top_provider_context":1000000,"max_output":900000,"supported_parameters":["include_reasoning","logprobs","max_tokens","reasoning","reasoning_effort","response_format","seed","structured_outputs","temperature","tool_choice","tools","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: exists; no shipped numeric/capability baseline, so no numeric difference can be asserted.

### `deepseek/deepseek-v4.1-flash`

Source: `crates/squad-agents/src/catalog/builtin-models.json:451`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.0000000505","completion_USD_per_token":"0.00000048","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["frequency_penalty","include_reasoning","logit_bias","logprobs","max_tokens","min_p","parallel_tool_calls","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_a","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.0000000505","completion_USD_per_token":"0.00000048","context_length":1048576,"top_provider_context":1048576,"max_output":943718,"supported_parameters":["frequency_penalty","include_reasoning","logit_bias","logprobs","max_tokens","min_p","parallel_tool_calls","presence_penalty","reasoning","reasoning_effort","repetition_penalty","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_a","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `anthropic/claude-opus-5.5`

Source: `crates/squad-agents/src/catalog/builtin-models.json:490`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000004","completion_USD_per_token":"0.00002","context_length":1000000,"top_provider_context":1000000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","stop","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000004","completion_USD_per_token":"0.00002","context_length":1000000,"top_provider_context":1000000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","stop","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `anthropic/claude-fable-5.2`

Source: `crates/squad-agents/src/catalog/builtin-models.json:521`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000008","completion_USD_per_token":"0.00004","context_length":1000000,"top_provider_context":1000000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","stop","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000008","completion_USD_per_token":"0.00004","context_length":1000000,"top_provider_context":1000000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","stop","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `openai/gpt-6.2-sol`

Source: `crates/squad-agents/src/catalog/builtin-models.json:552`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000002","completion_USD_per_token":"0.00001","context_length":1050000,"top_provider_context":1050000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","seed","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000002","completion_USD_per_token":"0.00001","context_length":1050000,"top_provider_context":1050000,"max_output":128000,"supported_parameters":["include_reasoning","max_completion_tokens","max_tokens","reasoning","reasoning_effort","response_format","seed","structured_outputs","tool_choice","tools","verbosity"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

### `x-ai/grok-4.7`

Source: `crates/squad-agents/src/catalog/builtin-models.json:591`; hint hidden: `False`.

Shipped: `{"prompt_USD_per_token":"0.000002","completion_USD_per_token":"0.000006","context_length":500000,"top_provider_context":500000,"max_output":450000,"supported_parameters":["include_reasoning","logprobs","max_tokens","reasoning","reasoning_effort","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Live: `{"prompt_USD_per_token":"0.000002","completion_USD_per_token":"0.000006","context_length":500000,"top_provider_context":500000,"max_output":450000,"supported_parameters":["include_reasoning","logprobs","max_tokens","reasoning","reasoning_effort","response_format","seed","stop","structured_outputs","temperature","tool_choice","tools","top_k","top_logprobs","top_p"],"free_prompt_and_completion":false}`

Verdict: all requested fields match; no spending/limit drift.

## Evidence integrity

Live-list SHA-256: `dff9ffdb9c0c0d485db0c45c1e493fc3c7cedc684beeb4cae1caea5d6d01a274`. Source copy: `branch/`. Public list: `live-models.json`. Endpoint captures: `endpoints/`. Independent comparison used parsed JSON and exact pricing strings/arrays; all union ids were visited, with no omitted shipped ids.

verified
